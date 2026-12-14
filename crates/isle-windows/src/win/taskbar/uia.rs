// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Jeremi16

//! Dryisle: the taskbar's parts (Start, Search, the apps' buttons, the tray) read with UI Automation, on a thread of
//! their own. UIA asks Explorer itself; a hung Explorer would hang whoever asks, so the island's threads never do:
//! they wait a little for an answer, and a worker stuck too long is left behind and another started.

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::Win32::UI::Accessibility::{
    CUIAutomation, CUIAutomation8, IUIAutomation, IUIAutomation2, TreeScope_Descendants,
    UIA_AutomationIdPropertyId, UIA_BoundingRectanglePropertyId, UIA_ClassNamePropertyId,
};
use windows::core::Interface;

use crate::taskbar_math::Rect;

/// How long UIA itself waits on Explorer before giving up a call (IUIAutomation2's timeouts).
const UIA_TIMEOUT_MS: u32 = 1000;
/// A worker busy longer than this is taken as stuck: left behind, and another started.
const STUCK: Duration = Duration::from_secs(3);
/// Workers left behind at most; after that UIA is not asked again until Explorer starts over.
const MOST_ABANDONED: usize = 3;

/// One part of a taskbar, as UIA names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub class: String,
    pub id: String,
    pub rect: Rect,
}

type Answer = Result<Vec<Vec<Item>>, String>;

struct Ask {
    /// The taskbars' windows (as numbers: a window handle is not `Send`).
    bars: Vec<isize>,
    answer: Sender<Answer>,
}

struct Worker {
    asks: Sender<Ask>,
    /// Since when it has been answering, while it is.
    busy: Arc<Mutex<Option<Instant>>>,
}

impl Worker {
    fn start() -> Option<Worker> {
        let (asks, inbox) = channel();
        let busy = Arc::new(Mutex::new(None));
        let theirs = busy.clone();
        std::thread::Builder::new()
            .name("dryisle-taskbar-uia".into())
            .spawn(move || work(inbox, theirs))
            .ok()?;
        Some(Worker { asks, busy })
    }

    fn busy_for(&self) -> Option<Duration> {
        self.busy
            .lock()
            .ok()
            .and_then(|since| since.map(|at| at.elapsed()))
    }
}

pub struct Uia {
    worker: Option<Worker>,
    abandoned: usize,
}

/// What became of a read.
#[derive(Debug)]
pub enum Read {
    Items(Vec<Vec<Item>>),
    /// UIA answered with an error (no UIA, or the taskbar's element not found).
    Failed(String),
    /// No answer in time, or the worker still busy with an earlier one: nothing known this time.
    Late,
    /// Workers stuck too often: UIA is not asked until `restart`.
    GaveUp,
}

impl Uia {
    pub fn new() -> Uia {
        Uia {
            worker: Worker::start(),
            abandoned: 0,
        }
    }

    /// A fresh worker, and the count of those left behind forgotten (Explorer started over: TaskbarCreated).
    pub fn restart(&mut self) {
        // The old one ends when its channel goes (once its call, if any, returns).
        self.worker = Worker::start();
        self.abandoned = 0;
    }

    pub fn abandoned(&self) -> usize {
        self.abandoned
    }

    /// Every part of each of `bars`, in their order, waiting at most `wait`.
    pub fn read(&mut self, bars: &[HWND], wait: Duration) -> Read {
        if let Some(busy) = self.worker.as_ref().and_then(Worker::busy_for) {
            if busy < STUCK {
                return Read::Late;
            }
            self.abandoned += 1;
            self.worker = None;
            if self.abandoned > MOST_ABANDONED {
                return Read::GaveUp;
            }
            self.worker = Worker::start();
        }
        if self.abandoned > MOST_ABANDONED {
            return Read::GaveUp;
        }
        let Some(worker) = self.worker.as_ref() else {
            return Read::Failed("no UIA thread".into());
        };
        let (answer, reply) = channel();
        let ask = Ask {
            bars: bars.iter().map(|bar| bar.0 as isize).collect(),
            answer,
        };
        if worker.asks.send(ask).is_err() {
            // Its thread ended (COM would not start on it): another next time.
            self.worker = Worker::start();
            return Read::Failed("UIA thread ended".into());
        }
        match reply.recv_timeout(wait) {
            Ok(Ok(items)) => Read::Items(items),
            Ok(Err(error)) => Read::Failed(error),
            Err(RecvTimeoutError::Timeout) => Read::Late,
            Err(RecvTimeoutError::Disconnected) => Read::Failed("UIA thread ended".into()),
        }
    }
}

fn work(asks: Receiver<Ask>, busy: Arc<Mutex<Option<Instant>>>) {
    let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
    let automation = com.then(automation).flatten();
    for ask in asks {
        if let Ok(mut since) = busy.lock() {
            *since = Some(Instant::now());
        }
        let result = match &automation {
            Some(automation) => ask
                .bars
                .iter()
                .map(|&bar| unsafe { items(automation, HWND(bar as *mut _)) })
                .collect::<windows::core::Result<Vec<_>>>()
                .map_err(|error| error.to_string()),
            None => Err("UI Automation could not start".into()),
        };
        if let Ok(mut since) = busy.lock() {
            *since = None;
        }
        // Whoever asked may have stopped waiting: then the answer goes nowhere.
        let _ = ask.answer.send(result);
    }
    drop(automation);
    if com {
        unsafe { CoUninitialize() };
    }
}

fn automation() -> Option<IUIAutomation> {
    let automation: IUIAutomation =
        unsafe { CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER) }
            .or_else(|_| unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER) })
            .ok()?;
    // Windows 10 1809 and later: UIA's own calls give up on a hung Explorer after this, rather than in 20 s or more.
    if let Ok(two) = automation.cast::<IUIAutomation2>() {
        unsafe {
            let _ = two.SetConnectionTimeout(UIA_TIMEOUT_MS);
            let _ = two.SetTransactionTimeout(UIA_TIMEOUT_MS);
        }
    }
    Some(automation)
}

/// Every element under `bar` in UIA's control view, with its class, id and place, read in one round trip.
unsafe fn items(automation: &IUIAutomation, bar: HWND) -> windows::core::Result<Vec<Item>> {
    unsafe {
        let root = automation.ElementFromHandle(bar)?;
        let cache = automation.CreateCacheRequest()?;
        cache.AddProperty(UIA_ClassNamePropertyId)?;
        cache.AddProperty(UIA_AutomationIdPropertyId)?;
        cache.AddProperty(UIA_BoundingRectanglePropertyId)?;
        let condition = automation.ControlViewCondition()?;
        let found = root.FindAllBuildCache(TreeScope_Descendants, &condition, &cache)?;
        let count = found.Length()?;
        let mut items = Vec::with_capacity(count.max(0) as usize);
        for index in 0..count {
            let Ok(element) = found.GetElement(index) else {
                continue;
            };
            let rect = element.CachedBoundingRectangle().unwrap_or_default();
            items.push(Item {
                class: element
                    .CachedClassName()
                    .map(|text| String::from_utf16_lossy(&text))
                    .unwrap_or_default(),
                id: element
                    .CachedAutomationId()
                    .map(|text| String::from_utf16_lossy(&text))
                    .unwrap_or_default(),
                rect: Rect::new(rect.left, rect.top, rect.right, rect.bottom),
            });
        }
        Ok(items)
    }
}
