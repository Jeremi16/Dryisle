// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Jeremi16

//! Dryisle: where in each taskbar the pill fits, and word when that changes (plan/02).
//!
//! A thread of its own ("dryisle-taskbar") watches, with no polling: a hidden window hears Explorer start over
//! (TaskbarCreated), the displays and settings change, and the PC wake; WinEvent hooks, scoped to Explorer's process
//! and set again whenever Explorer starts over, see a taskbar move, come or go; and one more sees any app's window
//! shown or hidden (its button comes or goes). Each of those asks for a look 150 ms after the last of them, and one
//! more 700 ms on (a button's own animation). UI Automation is asked on yet another thread (uia.rs) that the watcher
//! never waits on for long. Only when the hooks could not be set is there a look every 30 s; while Explorer is hung,
//! one every 2 s until it answers again.
//!
//! The island hears of each change on its own window (`SLOTS_MESSAGE`, then `latest`) and docks there (dock.rs).
//! DRYISLE_TASKBAR=0 keeps it off (the island at the top of the screen, as Isle has it); DRYISLE_DEBUG_SLOT=1 also
//! frames each slot in red. What it saw is written to %LOCALAPPDATA%\Dryisle\taskbar.log either way.

pub mod dock;
pub mod flyouts;
mod follow;
mod look;
pub mod outside;
mod settings;

pub use flyouts::{FLYOUT_MESSAGE, FLYOUT_TIMER};
pub use follow::RAISE_TIMER;
pub use outside::OUTSIDE_MESSAGE;
mod probe;
mod uia;

use std::cell::{Cell, RefCell};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicIsize, Ordering};

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BLACK_BRUSH, BeginPaint, CreateSolidBrush, DeleteObject, EndPaint, FillRect, FrameRect,
    GetStockObject, HBRUSH, PAINTSTRUCT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, EVENT_OBJECT_CREATE,
    EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE, EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_SHOW,
    EVENT_SYSTEM_MENUPOPUPEND, EVENT_SYSTEM_MENUPOPUPSTART, GA_ROOT, GW_OWNER, GWL_EXSTYLE,
    GetAncestor, GetMessageW, GetWindow, GetWindowLongPtrW, HTTRANSPARENT, HWND_TOPMOST, KillTimer,
    LWA_COLORKEY, MSG, PBT_APMRESUMEAUTOMATIC, RegisterClassExW, RegisterWindowMessageW,
    SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SetLayeredWindowAttributes, SetTimer, SetWindowPos,
    ShowWindow, TranslateMessage, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_DISPLAYCHANGE,
    WM_NCHITTEST, WM_PAINT, WM_POWERBROADCAST, WM_SETTINGCHANGE, WM_TIMER, WNDCLASSEXW,
    WS_EX_APPWINDOW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};
use windows::core::{PCWSTR, w};

use crate::taskbar_math::{Edge, Position, Rect, Slot, Want, slot};
use probe::{PRIMARY_CLASS, SECONDARY_CLASS, Seen};
use uia::Uia;

/// The pill's room in the taskbar, in CSS pixels: the least (the time alone), and the space kept around it. The
/// widest the closed island may get there (it takes what it needs of it, dock.rs) is Settings' `taskbar.max_width`.
const MIN_WIDTH: i32 = 96;
const MARGIN: i32 = 8;

const SOON_MS: u32 = 150;
const AGAIN_MS: u32 = 700;
const FALLBACK_MS: u32 = 30_000;
const HUNG_MS: u32 = 2_000;

const SOON: usize = 1;
const AGAIN: usize = 2;
const FALLBACK: usize = 3;
const HUNG: usize = 4;

/// The log is started over once it is this big.
const LOG_MOST: u64 = 1024 * 1024;

/// The island's window hears that the slots changed (`latest` has them).
pub const SLOTS_MESSAGE: u32 = WM_APP + 0x60;

/// Where the pill goes in one taskbar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placed {
    /// The taskbar's window, as a number.
    pub taskbar: isize,
    pub primary: bool,
    pub dpi: u32,
    /// The taskbar, its edge and its display (screen pixels).
    pub bar: Rect,
    pub edge: Edge,
    pub monitor: Rect,
    /// `None`: no room, the taskbar at the side of its display, or hidden (auto-hide).
    pub slot: Option<Slot>,
    /// Auto-hidden and down now (`bar` and `slot` are where it shows when it comes up).
    pub tucked: bool,
    /// Explorer didn't answer: the slot is a guess, the taskbar may not be drawn.
    pub hung: bool,
}

/// Told the slots, on the watcher's thread (phase 03 posts them on to the island's).
pub type Listener = Box<dyn FnMut(&[Placed]) + Send>;

/// The last slots told, for the island's thread.
static LATEST: Mutex<Vec<Placed>> = Mutex::new(Vec::new());

/// Where the pill goes and the widest it gets (CSS pixels), as Settings has them (`want`).
static WANTED: Mutex<(Position, i32)> = Mutex::new((Position::NearTray, 320));

/// The watcher's window and the island's, as numbers, for the other threads to post to.
static WATCHER: AtomicIsize = AtomicIsize::new(0);
static ISLAND: AtomicIsize = AtomicIsize::new(0);

/// A look asked for from another thread (Settings changed the position or the widest pill).
const LOOK_MESSAGE: u32 = WM_APP + 1;

/// Where in the taskbar the pill goes, as Settings has it (`taskbar.position`).
pub fn position() -> Position {
    WANTED.lock().map(|wanted| wanted.0).unwrap_or_default()
}

/// The widest the closed pill gets in the taskbar, in CSS pixels (`taskbar.max_width`).
fn width() -> i32 {
    WANTED.lock().map(|wanted| wanted.1).unwrap_or(320)
}

/// Settings' position and widest pill (at the start, and each time they change): the watcher looks again with them
/// (within its 150 ms), and the island hears the new slots.
pub fn want(position: Position, max_width: u32) {
    let wanted = (position, max_width.min(i32::MAX as u32) as i32);
    let changed = match WANTED.lock() {
        Ok(mut now) => std::mem::replace(&mut *now, wanted) != wanted,
        Err(_) => false,
    };
    let watcher = WATCHER.load(Ordering::Relaxed);
    if changed && watcher != 0 {
        let _ = unsafe {
            PostMessageW(
                Some(HWND(watcher as *mut _)),
                LOOK_MESSAGE,
                WPARAM(0),
                LPARAM(0),
            )
        };
    }
}

/// Whether the watcher is on (the pill's menu offers positions only then).
pub fn watching() -> bool {
    WATCHER.load(Ordering::Relaxed) != 0
}

/// Starts the watcher for the island's window `island`, unless DRYISLE_TASKBAR=0: it is posted `SLOTS_MESSAGE`
/// each time the slots change. With DRYISLE_DEBUG_SLOT=1, each slot framed in red too.
pub fn start_for(island: HWND) {
    if std::env::var("DRYISLE_TASKBAR").ok().as_deref() == Some("0") {
        return;
    }
    let island = island.0 as isize;
    ISLAND.store(island, Ordering::Relaxed);
    let mut frames =
        (std::env::var("DRYISLE_DEBUG_SLOT").ok().as_deref() == Some("1")).then(Frames::default);
    start(
        position(),
        Box::new(move |placed: &[Placed]| {
            if let Ok(mut latest) = LATEST.lock() {
                *latest = placed.to_vec();
            }
            let _ = unsafe {
                PostMessageW(
                    Some(HWND(island as *mut _)),
                    SLOTS_MESSAGE,
                    WPARAM(0),
                    LPARAM(0),
                )
            };
            if let Some(frames) = frames.as_mut() {
                frames.show(placed);
            }
        }),
    );
}

/// The slots last told (none before the first look, or with the watcher off).
pub fn latest() -> Vec<Placed> {
    LATEST
        .lock()
        .map(|latest| latest.clone())
        .unwrap_or_default()
}

/// Watches every taskbar on a thread of its own, and calls `listener` there with the slots, first once and then
/// each time they change.
pub fn start(position: Position, listener: Listener) {
    let _ = std::thread::Builder::new()
        .name("dryisle-taskbar".into())
        .spawn(move || watch(position, listener));
}

struct Watch {
    window: HWND,
    taskbar_created: u32,
    uia: Uia,
    explorer: u32,
    explorer_hooks: Vec<HWINEVENTHOOK>,
    apps_hook: Option<HWINEVENTHOOK>,
    last: Option<Vec<Placed>>,
    /// The log's last look, to write only what changed.
    logged: String,
    /// Every UIA part to be logged after the next look (the first, and the first after Explorer starts over).
    inventory: bool,
    listener: Listener,
    log: Log,
}

thread_local! {
    static WATCH: RefCell<Option<Watch>> = const { RefCell::new(None) };
    /// The watcher's window, for the hooks' callbacks (which must not wait on `WATCH`).
    static WINDOW: Cell<isize> = const { Cell::new(0) };
    /// Explorer started over since the last look.
    static RESTARTED: Cell<bool> = const { Cell::new(false) };
    /// The taskbars' windows of the last look, for a destroyed one (its class can no longer be read).
    static BARS: RefCell<Vec<isize>> = const { RefCell::new(Vec::new()) };
}

fn watch(position: Position, listener: Listener) {
    let mut log = Log::open();
    let Some(window) = hidden_window() else {
        log.line("taskbar watcher: no window, stopped");
        return;
    };
    WINDOW.with(|cell| cell.set(window.0 as isize));
    WATCHER.store(window.0 as isize, Ordering::Relaxed);
    let taskbar_created = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) };
    log.line(&format!(
        "taskbar watcher started: position={position:?}, pill {}/{MIN_WIDTH}/{MARGIN} css px",
        width()
    ));
    let apps_hook = hook(
        EVENT_OBJECT_SHOW,
        EVENT_OBJECT_HIDE,
        Some(app_event),
        0,
        WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
    );
    // Any app's menu (a tray icon's, beside the pill): the island keeps below it (flyouts.rs).
    let menus_hook = hook(
        EVENT_SYSTEM_MENUPOPUPSTART,
        EVENT_SYSTEM_MENUPOPUPEND,
        Some(flyouts::menu_event),
        0,
        WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
    );
    if menus_hook.is_none() {
        log.line("menus hook not set: the pill may cover a tray icon's menu");
    }
    WATCH.with(|slot| {
        *slot.borrow_mut() = Some(Watch {
            window,
            taskbar_created,
            uia: Uia::new(),
            explorer: 0,
            explorer_hooks: Vec::new(),
            apps_hook,
            last: None,
            logged: String::new(),
            inventory: true,
            listener,
            log,
        })
    });
    with_watch(Watch::look);
    let mut message = MSG::default();
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.as_bool() {
        unsafe {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

fn with_watch(f: impl FnOnce(&mut Watch)) {
    WATCH.with(|slot| match slot.try_borrow_mut() {
        Ok(mut watch) => {
            if let Some(watch) = watch.as_mut() {
                f(watch);
            }
        }
        // Called back while a look is under way (a message pumped by a call into Explorer): look again after it.
        Err(_) => soon(),
    });
}

/// A line in the log from the island's thread (which fill it uses, look.rs).
pub fn note(text: &str) {
    Log::open().line(text);
}

/// A line in the log from a hook's callback, unless a look is under way (it has the log then).
fn log_now(text: &str) {
    WATCH.with(|slot| {
        if let Ok(mut watch) = slot.try_borrow_mut()
            && let Some(watch) = watch.as_mut()
        {
            watch.log.line(text);
        }
    });
}

/// A look 150 ms after the last of whatever asks for one.
fn soon() {
    let window = HWND(WINDOW.with(Cell::get) as *mut _);
    if !window.is_invalid() {
        unsafe { SetTimer(Some(window), SOON, SOON_MS, None) };
    }
}

impl Watch {
    fn look(&mut self) {
        if RESTARTED.with(|cell| cell.replace(false)) {
            self.log
                .line("Explorer started over (TaskbarCreated): UIA and hooks anew");
            self.uia.restart();
            self.explorer = 0;
            self.inventory = true;
        }
        let Some(seen) = probe::look(&mut self.uia) else {
            self.unhook_explorer();
            self.explorer = 0;
            self.log_once("no taskbar (Explorer not running): looking again every 2 s".into());
            self.timer(HUNG, Some(HUNG_MS));
            self.tell(Vec::new());
            return;
        };
        if seen.explorer != self.explorer {
            self.hook_explorer(seen.explorer);
        }
        BARS.with(|bars| *bars.borrow_mut() = seen.bars.iter().map(|bar| bar.hwnd).collect());
        // Hung: a look every 2 s until it answers (TaskbarCreated if it starts over instead).
        self.timer(HUNG, seen.hung.then_some(HUNG_MS));
        let fallback = self.explorer_hooks.is_empty() || self.apps_hook.is_none();
        self.timer(FALLBACK, fallback.then_some(FALLBACK_MS));
        if !seen.hung && seen.uia == "late" && self.last.is_some() {
            // UIA's answer is still coming: the slots kept as they were (not narrowed to a guess and back), and
            // another look a little later.
            self.log_once(format!(
                "look: uia late, slots kept (explorer={})",
                seen.explorer
            ));
            self.timer(AGAIN, Some(AGAIN_MS));
            return;
        }
        let placed = self.place(&seen);
        self.log_seen(&seen, &placed);
        if self.inventory && seen.uia == "ok" {
            self.inventory = false;
            self.log_inventory(&seen);
        }
        self.tell(placed);
    }

    fn place(&self, seen: &Seen) -> Vec<Placed> {
        seen.bars
            .iter()
            .map(|taskbar| Placed {
                taskbar: taskbar.hwnd,
                primary: taskbar.primary,
                dpi: taskbar.dpi,
                bar: taskbar.bar.rect,
                edge: taskbar.bar.edge,
                monitor: taskbar.monitor,
                slot: taskbar
                    .shown
                    .then(|| {
                        let want =
                            Want::at_dpi(width(), MIN_WIDTH, MARGIN, position(), taskbar.dpi);
                        slot(&taskbar.bar, &want)
                    })
                    .flatten(),
                tucked: taskbar.tucked,
                hung: seen.hung,
            })
            .collect()
    }

    fn tell(&mut self, placed: Vec<Placed>) {
        if self.last.as_ref() != Some(&placed) {
            (self.listener)(&placed);
            self.last = Some(placed);
        }
    }

    fn timer(&self, id: usize, every: Option<u32>) {
        unsafe {
            match every {
                Some(ms) => {
                    SetTimer(Some(self.window), id, ms, None);
                }
                None => {
                    let _ = KillTimer(Some(self.window), id);
                }
            }
        }
    }

    /// Hooks on Explorer's own windows: a taskbar moved (auto-hide, size, alignment), or one came or went (a
    /// display plugged in), and nothing from any other process.
    fn hook_explorer(&mut self, explorer: u32) {
        self.unhook_explorer();
        self.explorer = explorer;
        for (first, last) in [
            (EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE),
            (EVENT_OBJECT_CREATE, EVENT_OBJECT_HIDE),
        ] {
            if let Some(hook) = hook(
                first,
                last,
                Some(explorer_event),
                explorer,
                WINEVENT_OUTOFCONTEXT,
            ) {
                self.explorer_hooks.push(hook);
            }
        }
        self.log.line(&format!(
            "hooked Explorer (pid {explorer}): {} of 2 hooks, apps' windows hook {}",
            self.explorer_hooks.len(),
            if self.apps_hook.is_some() {
                "on"
            } else {
                "off"
            }
        ));
    }

    fn unhook_explorer(&mut self) {
        for hook in self.explorer_hooks.drain(..) {
            let _ = unsafe { UnhookWinEvent(hook) };
        }
    }

    fn log_once(&mut self, text: String) {
        if self.logged != text {
            self.log.line(&text);
            self.logged = text;
        }
    }

    fn log_seen(&mut self, seen: &Seen, placed: &[Placed]) {
        let mut text = format!(
            "look: explorer={} hung={} autohide={} alignment={} uia={}",
            seen.explorer,
            seen.hung,
            seen.autohide,
            if seen.alignment == 0 {
                "left"
            } else {
                "center"
            },
            seen.uia
        );
        for (taskbar, placed) in seen.bars.iter().zip(placed) {
            let bar = &taskbar.bar;
            text.push_str(&format!(
                "\n  {} {:#x}: display={} rect={} edge={:?} dpi={} shown={} tucked={} tray={}({}) used={} complete={}\n    slot: {}",
                if taskbar.primary { "primary" } else { "secondary" },
                taskbar.hwnd,
                rect_text(&taskbar.monitor),
                rect_text(&bar.rect),
                bar.edge,
                taskbar.dpi,
                taskbar.shown,
                taskbar.tucked,
                bar.tray.as_ref().map_or("-".into(), rect_text),
                taskbar.tray_from,
                bar.used.len(),
                bar.complete,
                match &placed.slot {
                    Some(slot) => format!(
                        "{} width={} shrunk={} guessed={}",
                        rect_text(&slot.rect),
                        slot.rect.width(),
                        slot.shrunk,
                        slot.guessed
                    ),
                    None => "none".into(),
                }
            ));
        }
        self.log_once(text);
    }

    fn log_inventory(&mut self, seen: &Seen) {
        for taskbar in &seen.bars {
            self.log.line(&format!(
                "UIA parts of {} {:#x} ({}): class | automation id | rect",
                if taskbar.primary {
                    "primary"
                } else {
                    "secondary"
                },
                taskbar.hwnd,
                taskbar.items.len()
            ));
            for item in &taskbar.items {
                self.log.line(&format!(
                    "    {} | {} | {}",
                    item.class,
                    item.id,
                    rect_text(&item.rect)
                ));
            }
        }
    }
}

fn rect_text(rect: &crate::taskbar_math::Rect) -> String {
    format!(
        "({},{})-({},{})",
        rect.left, rect.top, rect.right, rect.bottom
    )
}

fn hook(
    first: u32,
    last: u32,
    callback: windows::Win32::UI::Accessibility::WINEVENTPROC,
    process: u32,
    flags: u32,
) -> Option<HWINEVENTHOOK> {
    let hook = unsafe { SetWinEventHook(first, last, None, callback, process, 0, flags) };
    (!hook.is_invalid()).then_some(hook)
}

/// Something of Explorer's changed: a look, if it is a taskbar (or a window in one).
unsafe extern "system" fn explorer_event(
    _: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    object: i32,
    child: i32,
    _: u32,
    _: u32,
) {
    // OBJID_WINDOW, the window itself (not a caret, a scroll bar or a part of it).
    if object != 0 || child != 0 || hwnd.is_invalid() {
        return;
    }
    if (event == EVENT_OBJECT_SHOW || event == EVENT_OBJECT_HIDE)
        && let Some(class) = flyouts::explorer_window(event == EVENT_OBJECT_SHOW, hwnd)
        && event == EVENT_OBJECT_SHOW
    {
        // Which of Explorer's popups count as flyouts, for builds that name them otherwise.
        log_now(&format!("flyout shown: {class}"));
    }
    let taskbar = if event == EVENT_OBJECT_DESTROY {
        BARS.with(|bars| {
            bars.try_borrow()
                .map(|bars| bars.contains(&(hwnd.0 as isize)))
                .unwrap_or(true)
        })
    } else {
        let root = unsafe { GetAncestor(hwnd, GA_ROOT) };
        let class = probe::class_of(if root.is_invalid() { hwnd } else { root });
        class == PRIMARY_CLASS || class == SECONDARY_CLASS
    };
    if taskbar {
        soon();
    }
}

/// An app's window shown or hidden anywhere: its button may have come or gone. Only windows that get a button
/// (top-level, unowned or asking for one, not tool windows) ask for a look.
unsafe extern "system" fn app_event(
    _: HWINEVENTHOOK,
    _: u32,
    hwnd: HWND,
    object: i32,
    child: i32,
    _: u32,
    _: u32,
) {
    if object != 0 || child != 0 || hwnd.is_invalid() {
        return;
    }
    if unsafe { GetAncestor(hwnd, GA_ROOT) } != hwnd {
        return;
    }
    let style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } as u32;
    if style & WS_EX_TOOLWINDOW.0 != 0 {
        return;
    }
    let owned = unsafe { GetWindow(hwnd, GW_OWNER) }.is_ok_and(|owner| !owner.is_invalid());
    if owned && style & WS_EX_APPWINDOW.0 == 0 {
        return;
    }
    soon();
}

/// A window never shown (top-level: one Explorer's broadcasts reach, which a message-only window would miss).
fn hidden_window() -> Option<HWND> {
    unsafe {
        let instance = GetModuleHandleW(None).ok()?;
        let class = w!("DryisleTaskbarWatch");
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(watch_proc),
            hInstance: instance.into(),
            lpszClassName: class,
            ..Default::default()
        };
        RegisterClassExW(&wc);
        CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class,
            w!("Dryisle taskbar"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance.into()),
            None,
        )
        .ok()
    }
}

unsafe extern "system" fn watch_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_TIMER => {
            let id = wparam.0;
            if id == SOON || id == AGAIN {
                let _ = unsafe { KillTimer(Some(hwnd), id) };
            }
            if id == SOON {
                // Once more a little later: a button that has just come still slides into its place.
                unsafe { SetTimer(Some(hwnd), AGAIN, AGAIN_MS, None) };
            }
            with_watch(Watch::look);
            LRESULT(0)
        }
        LOOK_MESSAGE => {
            soon();
            LRESULT(0)
        }
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE => {
            // A display, its scale, the work area, the taskbar's settings (alignment, auto-hide, its buttons).
            soon();
            LRESULT(0)
        }
        WM_POWERBROADCAST => {
            if wparam.0 == PBT_APMRESUMEAUTOMATIC as usize {
                soon();
            }
            LRESULT(1)
        }
        _ => {
            let created = WATCH.with(|slot| {
                slot.try_borrow()
                    .ok()
                    .and_then(|watch| watch.as_ref().map(|watch| watch.taskbar_created))
            });
            if created.is_some_and(|created| created != 0 && created == message) {
                RESTARTED.with(|cell| cell.set(true));
                soon();
                return LRESULT(0);
            }
            unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
        }
    }
}

/// The debug frames: one red-edged, see-through, click-through window over each slot.
#[derive(Default)]
struct Frames {
    windows: Vec<HWND>,
}

// Its windows are made and used on the watcher's thread alone.
unsafe impl Send for Frames {}

impl Frames {
    fn show(&mut self, placed: &[Placed]) {
        let slots: Vec<Slot> = placed.iter().filter_map(|placed| placed.slot).collect();
        while self.windows.len() > slots.len() {
            if let Some(window) = self.windows.pop() {
                let _ = unsafe { DestroyWindow(window) };
            }
        }
        while self.windows.len() < slots.len() {
            match frame_window() {
                Some(window) => self.windows.push(window),
                None => break,
            }
        }
        for (window, slot) in self.windows.iter().zip(&slots) {
            let rect = slot.rect;
            unsafe {
                let _ = SetWindowPos(
                    *window,
                    Some(HWND_TOPMOST),
                    rect.left,
                    rect.top,
                    rect.width(),
                    rect.height(),
                    SWP_NOACTIVATE,
                );
                let _ = ShowWindow(*window, SW_SHOWNOACTIVATE);
            }
        }
    }
}

fn frame_window() -> Option<HWND> {
    unsafe {
        let instance = GetModuleHandleW(None).ok()?;
        let class: PCWSTR = w!("DryisleTaskbarSlot");
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(frame_proc),
            hInstance: instance.into(),
            lpszClassName: class,
            ..Default::default()
        };
        RegisterClassExW(&wc);
        let window = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
            class,
            w!("Dryisle slot"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance.into()),
            None,
        )
        .ok()?;
        // Black is see-through: only the red edge shows.
        let _ = SetLayeredWindowAttributes(window, COLORREF(0), 255, LWA_COLORKEY);
        Some(window)
    }
}

unsafe extern "system" fn frame_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_PAINT => unsafe {
            let mut paint = PAINTSTRUCT::default();
            let dc = BeginPaint(hwnd, &mut paint);
            let mut rect = RECT::default();
            let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut rect);
            FillRect(dc, &rect, HBRUSH(GetStockObject(BLACK_BRUSH).0));
            let red = CreateSolidBrush(COLORREF(0x0000_00FF));
            FrameRect(dc, &rect, red);
            let inner = RECT {
                left: rect.left + 1,
                top: rect.top + 1,
                right: rect.right - 1,
                bottom: rect.bottom - 1,
            };
            FrameRect(dc, &inner, red);
            let _ = DeleteObject(red.into());
            let _ = EndPaint(hwnd, &paint);
            LRESULT(0)
        },
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
}

/// %LOCALAPPDATA%\Dryisle\taskbar.log, started over past 1 MB.
struct Log {
    file: Option<File>,
    path: PathBuf,
}

impl Log {
    fn open() -> Log {
        let dir = super::paths::local();
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("taskbar.log");
        let mut log = Log { file: None, path };
        log.reopen();
        log
    }

    fn reopen(&mut self) {
        let big = std::fs::metadata(&self.path).is_ok_and(|meta| meta.len() > LOG_MOST);
        self.file = OpenOptions::new()
            .create(true)
            .append(!big)
            .write(true)
            .truncate(big)
            .open(&self.path)
            .ok();
    }

    fn line(&mut self, text: &str) {
        if std::fs::metadata(&self.path).is_ok_and(|meta| meta.len() > LOG_MOST) {
            self.reopen();
        }
        let Some(file) = self.file.as_mut() else {
            return;
        };
        let now = unsafe { GetLocalTime() };
        let _ = writeln!(
            file,
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03} {text}",
            now.wYear, now.wMonth, now.wDay, now.wHour, now.wMinute, now.wSecond, now.wMilliseconds
        );
    }
}
