// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Jeremi16

//! Dryisle: one look at every taskbar: where it is, on which display at what scale, whether it hides itself, and
//! (by UI Automation, on its own thread) where its tray and its buttons are. All in physical pixels: Dryisle is
//! per-monitor aware (PerMonitorV2, build.rs), and so is every thread it starts.

use std::time::Duration;

use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Shell::{
    ABM_GETSTATE, ABM_GETTASKBARPOS, ABS_AUTOHIDE, APPBARDATA, SHAppBarMessage,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, FindWindowExW, FindWindowW, GetClassNameW, GetWindowRect,
    GetWindowThreadProcessId, IsWindowVisible, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_NULL,
};
use windows::core::{BOOL, w};

use super::uia::{Item, Read, Uia};
use crate::taskbar_math::{Bar, Edge, Rect, edge_of};

/// The primary display's taskbar, and each other display's.
pub const PRIMARY_CLASS: &str = "Shell_TrayWnd";
pub const SECONDARY_CLASS: &str = "Shell_SecondaryTrayWnd";

/// How long Explorer has to answer a plain message before it is taken as hung.
const ALIVE_WAIT_MS: u32 = 200;
/// How long a look waits for UIA's answer.
const UIA_WAIT: Duration = Duration::from_millis(500);

// What the taskbar's parts are called in UIA, kept here in one place: Windows 11's names, from Accessibility Insights
// and inspect.exe; the debug log lists every part a taskbar has, so a build that names them otherwise shows here.
/// An app's button (pinned or open).
const APP_CLASSES: &[&str] = &["Taskbar.TaskListButtonAutomationPeer"];
/// Start, Search (icon or box), Task view, Widgets, Copilot: by their automation id.
const BUTTON_IDS: &[&str] = &[
    "StartButton",
    "SearchButton",
    "SearchBoxButton",
    "TaskViewButton",
    "WidgetsButton",
    "CopilotButton",
];
/// The tray's parts (its icons, the chevron, the clock, quick settings, Show desktop) share this start.
const TRAY_PREFIX: &str = "SystemTray.";

/// One taskbar, as seen.
#[derive(Debug, Clone)]
pub struct Taskbar {
    /// Its window, as a number (to compare, and to log).
    pub hwnd: isize,
    pub primary: bool,
    pub monitor: Rect,
    pub dpi: u32,
    /// Shown on its display (an auto-hidden one counts, as where it shows when it comes up).
    pub shown: bool,
    /// Auto-hidden now: `bar.rect` (and its parts) are where it shows when it comes up, `shift` pixels down from
    /// where its window is now.
    pub tucked: bool,
    pub shift: i32,
    pub bar: Bar,
    /// Where the tray came from: "uia", "window" (TrayNotifyWnd) or "none".
    pub tray_from: &'static str,
    /// UIA's parts of it, every one (for the log's inventory).
    pub items: Vec<Item>,
}

/// One look at all of them.
#[derive(Debug, Clone)]
pub struct Seen {
    pub explorer: u32,
    /// Explorer did not answer in time: nothing but the windows' places known, and UIA not asked.
    pub hung: bool,
    pub autohide: bool,
    /// Settings > Personalization > Taskbar > Alignment: 0 left, 1 centre (its default, when not set).
    pub alignment: u32,
    /// What UIA said: "ok", "late", "gave up" or its error.
    pub uia: String,
    pub bars: Vec<Taskbar>,
}

/// The primary taskbar's window, if Explorer has one.
pub fn primary() -> Option<HWND> {
    unsafe { FindWindowW(w!("Shell_TrayWnd"), None) }
        .ok()
        .filter(|hwnd| !hwnd.is_invalid())
}

/// Explorer's process, by its taskbar.
pub fn explorer_of(primary: HWND) -> u32 {
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(primary, Some(&mut pid)) };
    pid
}

/// Whether Explorer answers a message on its taskbar's thread within `ALIVE_WAIT_MS`.
pub fn answers(primary: HWND) -> bool {
    let sent = unsafe {
        SendMessageTimeoutW(
            primary,
            WM_NULL,
            WPARAM(0),
            LPARAM(0),
            SMTO_ABORTIFHUNG,
            ALIVE_WAIT_MS,
            None,
        )
    };
    sent.0 != 0
}

/// A look at every taskbar; `None` when Explorer has none (not running, or starting over).
pub fn look(uia: &mut Uia) -> Option<Seen> {
    let primary = primary()?;
    let explorer = explorer_of(primary);
    let hung = !answers(primary);
    let mut windows = vec![primary];
    windows.extend(secondaries());
    let (autohide, primary_edge) = appbar(primary);
    let mut bars: Vec<Taskbar> = windows
        .iter()
        .map(|&hwnd| {
            let is_primary = hwnd == primary;
            let now = window_rect(hwnd).unwrap_or_default();
            let (monitor, dpi) = display_of(hwnd);
            let edge = match (is_primary, primary_edge) {
                (true, Some(edge)) => edge,
                _ => edge_of(&now, &monitor),
            };
            // Auto-hidden, mostly off its display: taken where it shows when it comes up, so the island stays put.
            let tucked = autohide && edge.across() && !monitor.holds(&now, 2);
            let shift = match (tucked, edge) {
                (false, _) => 0,
                (true, Edge::Top) => monitor.top - now.top,
                (true, _) => monitor.bottom - now.bottom,
            };
            let rect = Rect::new(now.left, now.top + shift, now.right, now.bottom + shift);
            let shown = unsafe { IsWindowVisible(hwnd) }.as_bool()
                && monitor.holds(&rect, 2)
                && !rect.is_empty();
            Taskbar {
                hwnd: hwnd.0 as isize,
                primary: is_primary,
                monitor,
                dpi,
                shown,
                tucked,
                shift,
                bar: Bar {
                    rect,
                    edge,
                    tray: None,
                    used: Vec::new(),
                    complete: false,
                },
                tray_from: "none",
                items: Vec::new(),
            }
        })
        .collect();
    let uia_said = if hung {
        "not asked (Explorer hung)".to_string()
    } else {
        match uia.read(&windows, UIA_WAIT) {
            Read::Items(all) => {
                for (taskbar, items) in bars.iter_mut().zip(all) {
                    sort(taskbar, items);
                }
                "ok".into()
            }
            Read::Failed(error) => format!("failed: {error}"),
            Read::Late => "late".into(),
            Read::GaveUp => format!("gave up after {} stuck", uia.abandoned()),
        }
    };
    // The tray's own window, where UIA did not give it (the primary taskbar only has one).
    for (taskbar, &hwnd) in bars.iter_mut().zip(&windows) {
        if taskbar.bar.tray.is_none()
            && let Some(tray) =
                unsafe { FindWindowExW(Some(hwnd), None, w!("TrayNotifyWnd"), None) }
                    .ok()
                    .and_then(window_rect)
                    .map(|tray| {
                        Rect::new(
                            tray.left,
                            tray.top + taskbar.shift,
                            tray.right,
                            tray.bottom + taskbar.shift,
                        )
                    })
                    .filter(|tray| !tray.is_empty() && taskbar.bar.rect.holds(tray, 2))
        {
            taskbar.bar.tray = Some(tray);
            taskbar.tray_from = "window";
        }
    }
    Some(Seen {
        explorer,
        hung,
        autohide,
        alignment: alignment(),
        uia: uia_said,
        bars,
    })
}

/// UIA's parts of one taskbar, sorted into its tray and what else it holds.
fn sort(taskbar: &mut Taskbar, mut items: Vec<Item>) {
    // An auto-hidden taskbar's parts, where they show when it comes up.
    for item in &mut items {
        item.rect.top += taskbar.shift;
        item.rect.bottom += taskbar.shift;
    }
    let within = |item: &Item| !item.rect.is_empty() && taskbar.bar.rect.holds(&item.rect, 2);
    let mut tray: Option<Rect> = None;
    let mut used = Vec::new();
    let mut known = false;
    for item in items.iter().filter(|item| within(item)) {
        if item.class.starts_with(TRAY_PREFIX) {
            tray = Some(tray.map_or(item.rect, |tray| tray.union(&item.rect)));
        } else if APP_CLASSES.contains(&item.class.as_str())
            || BUTTON_IDS.contains(&item.id.as_str())
        {
            known = true;
            used.push(item.rect);
        }
    }
    if tray.is_some() {
        taskbar.tray_from = "uia";
    }
    taskbar.bar.tray = tray;
    taskbar.bar.used = used;
    // Without Start or any app's button the names above did not match this Windows: what is free is unknown.
    taskbar.bar.complete = known;
    taskbar.items = items;
}

/// Every other display's taskbar.
fn secondaries() -> Vec<HWND> {
    unsafe extern "system" fn each(hwnd: HWND, found: LPARAM) -> BOOL {
        let found = unsafe { &mut *(found.0 as *mut Vec<HWND>) };
        if class_of(hwnd) == SECONDARY_CLASS {
            found.push(hwnd);
        }
        BOOL(1)
    }
    let mut found: Vec<HWND> = Vec::new();
    let _ = unsafe { EnumWindows(Some(each), LPARAM(&mut found as *mut Vec<HWND> as isize)) };
    found
}

pub fn class_of(hwnd: HWND) -> String {
    let mut name = [0u16; 64];
    let length = unsafe { GetClassNameW(hwnd, &mut name) }.max(0) as usize;
    String::from_utf16_lossy(&name[..length])
}

pub fn window_rect(hwnd: HWND) -> Option<Rect> {
    let mut rect = RECT::default();
    unsafe { GetWindowRect(hwnd, &mut rect) }.ok()?;
    Some(Rect::new(rect.left, rect.top, rect.right, rect.bottom))
}

/// The display `hwnd` is on, and its scale (96 at 100%).
fn display_of(hwnd: HWND) -> (Rect, u32) {
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let rect = if unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
        let r = info.rcMonitor;
        Rect::new(r.left, r.top, r.right, r.bottom)
    } else {
        Rect::default()
    };
    let (mut x, mut y) = (96u32, 96u32);
    if unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y) }.is_err() {
        x = 96;
    }
    (rect, x)
}

/// Whether the taskbar hides itself, and the primary one's edge, as the shell says them.
fn appbar(primary: HWND) -> (bool, Option<Edge>) {
    let mut data = APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: primary,
        ..Default::default()
    };
    let state = unsafe { SHAppBarMessage(ABM_GETSTATE, &mut data) } as u32;
    let edge = (unsafe { SHAppBarMessage(ABM_GETTASKBARPOS, &mut data) } != 0)
        .then(|| Edge::from_abe(data.uEdge))
        .flatten();
    (state & ABS_AUTOHIDE != 0, edge)
}

/// The taskbar's alignment setting (Windows 11): 0 left, 1 centre.
fn alignment() -> u32 {
    let mut value = 1u32;
    let mut size = size_of::<u32>() as u32;
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced"),
            w!("TaskbarAl"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut value as *mut u32 as *mut _),
            Some(&mut size),
        )
    };
    if read.is_ok() { value } else { 1 }
}
