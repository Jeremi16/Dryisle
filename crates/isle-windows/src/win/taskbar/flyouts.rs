// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Jeremi16

//! Dryisle: the shell's flyouts over the taskbar (plan/04). While Start, Search, Quick Settings, the calendar and
//! notifications, a taskbar menu, a jump list, an app's thumbnails or any app's menu (a tray icon's) is up, the
//! docked island closes, its pill stays below them (it is not raised above the taskbar again), and alerts wait.
//!
//! Three ways in: the window in front is one of the shell's (`shell_in_front`, asked as the front changes); one of
//! Explorer's popups shown or hidden (the watcher's Explorer hooks, `explorer_window`); any app's menu opened or closed
//! (`menu_event`). The names are in `taskbar_math` (`SHELL_HOSTS`, `EXPLORER_POPUPS`), the one list to change when a
//! build of Windows renames them. While one is up, a look every 500 ms drops those gone without a word.

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Accessibility::HWINEVENTHOOK;
use windows::Win32::UI::WindowsAndMessaging::{
    EVENT_SYSTEM_MENUPOPUPSTART, GA_ROOT, GetAncestor, GetForegroundWindow,
    GetWindowThreadProcessId, IsWindowVisible, PostMessageW, WM_APP,
};

use crate::taskbar_math::{explorer_popup, shell_flyout};

use super::probe;

/// A flyout shown (wParam 1) or hidden (0), its window in lParam; posted to the island's window.
pub const FLYOUT_MESSAGE: u32 = WM_APP + 0x61;
/// The look for flyouts gone without a word, while one is up.
pub const FLYOUT_TIMER: usize = 62;
pub const FLYOUT_EVERY_MS: u32 = 500;

/// What is up over the taskbar now, as heard.
#[derive(Default)]
pub struct Flyouts {
    /// Explorer's popups and apps' menus shown and not yet hidden.
    popups: Vec<isize>,
    /// One of the shell's windows is in front.
    front: bool,
}

impl Flyouts {
    pub fn open(&self) -> bool {
        self.front || !self.popups.is_empty()
    }

    pub fn told(&mut self, shown: bool, window: isize) {
        if shown {
            if !self.popups.contains(&window) {
                self.popups.push(window);
            }
        } else {
            self.popups.retain(|&popup| popup != window);
        }
    }

    /// Looked at again: the window in front, and the popups still shown.
    pub fn look(&mut self) {
        self.popups
            .retain(|&popup| unsafe { IsWindowVisible(HWND(popup as *mut _)) }.as_bool());
        self.front = shell_in_front();
    }
}

/// Whether the window in front is one of the shell's flyouts.
pub fn shell_in_front() -> bool {
    let front = unsafe { GetForegroundWindow() };
    if front.is_invalid() {
        return false;
    }
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(front, Some(&mut pid)) };
    let Some((path, _)) = super::super::apps::process(pid) else {
        return false;
    };
    shell_flyout(&path, &probe::class_of(front))
}

/// On the watcher's thread: one of Explorer's windows shown or hidden; told on if it is one of its popups (its class
/// given back, for the log).
pub(super) fn explorer_window(shown: bool, window: HWND) -> Option<String> {
    if unsafe { GetAncestor(window, GA_ROOT) } != window {
        return None;
    }
    let class = probe::class_of(window);
    if !explorer_popup(&class) {
        return None;
    }
    tell(shown, window);
    Some(class)
}

/// On the watcher's thread: an app's menu opened or closed (Dryisle's own are left out by the hook).
pub(super) unsafe extern "system" fn menu_event(
    _: HWINEVENTHOOK,
    event: u32,
    window: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    if !window.is_invalid() {
        tell(event == EVENT_SYSTEM_MENUPOPUPSTART, window);
    }
}

fn tell(shown: bool, window: HWND) {
    let island = super::ISLAND.load(std::sync::atomic::Ordering::Relaxed);
    if island == 0 {
        return;
    }
    let _ = unsafe {
        PostMessageW(
            Some(HWND(island as *mut _)),
            FLYOUT_MESSAGE,
            WPARAM(usize::from(shown)),
            LPARAM(window.0 as isize),
        )
    };
}
