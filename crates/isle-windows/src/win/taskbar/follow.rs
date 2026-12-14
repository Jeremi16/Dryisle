// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Jeremi16

//! Dryisle: the app following the taskbar watcher's slots: the island docked in its display's taskbar while there
//! is a slot for it, at the top of the screen as Isle has it otherwise (a taskbar at the side, none read, the
//! watcher off with DRYISLE_TASKBAR=0).

use std::time::{Duration, Instant};

use windows::Win32::UI::WindowsAndMessaging::{
    HWND_TOPMOST, KillTimer, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE, SetTimer,
    SetWindowPos,
};

use super::super::App;
use super::dock::Dock;

/// Raised above the taskbar again at most this often (it comes back above the island each time it is clicked).
const RAISE_EVERY: Duration = Duration::from_millis(250);
pub const RAISE_TIMER: usize = 61;

impl App {
    /// The watcher's slots changed: docked anew, moved within the taskbar, or undocked.
    pub(in crate::win) fn follow_taskbar(&mut self) {
        if self.pick_dock() {
            self.replace();
        } else if self.island.dock.is_some() {
            // The same taskbar, its slot moved (an app opened or closed): the pill slides there.
            self.island
                .go(&self.graphics, self.island.state, &self.settings);
            // Drawn now: put in its place even where nothing moves (Explorer started over, the slot the same).
            let _ = self.island.draw(&self.graphics);
        }
        self.raise_docked();
    }

    /// The dock for the island's display, as the watcher last saw its taskbar; whether the island went in or out
    /// of the taskbar (its shape and place to be made again).
    pub(in crate::win) fn pick_dock(&mut self) -> bool {
        let display = self.island.display;
        let position = super::position();
        let wanted = super::latest()
            .iter()
            .filter(|placed| {
                let monitor = placed.monitor;
                (monitor.left, monitor.top, monitor.right, monitor.bottom)
                    == (display.left, display.top, display.right, display.bottom)
            })
            .find_map(|placed| Dock::new(placed, position));
        let was = self.island.dock.is_some();
        match (self.island.dock.as_mut(), wanted) {
            // A guess (the taskbar's parts not read this time: Explorer busy) leaves a dock where it was.
            (Some(dock), Some(wanted)) if dock.taskbar == wanted.taskbar => {
                if !wanted.guessed {
                    dock.retarget(wanted);
                }
            }
            // Never docked on a guess: the taskbar's parts never read (Windows 10's taskbar, or names this build
            // of Windows 11 doesn't use), the island stays at the top.
            (_, wanted) => self.island.dock = wanted.filter(|dock| !dock.guessed),
        }
        // Docked, never tucked away by auto-hide (nothing to tuck it into).
        if self.island.dock.is_some() {
            self.island.tucked = false;
        }
        was != self.island.dock.is_some()
    }

    /// Docked: above the taskbar again (the window in front changed, Explorer started over, back from sleep), at
    /// most every 250 ms, the last ask kept for after.
    pub(in crate::win) fn raise_docked(&mut self) {
        if self.island.dock.is_none() || self.island.hidden {
            return;
        }
        let now = Instant::now();
        if let Some(last) = self.raised_at
            && now.duration_since(last) < RAISE_EVERY
        {
            unsafe {
                SetTimer(
                    Some(self.island.hwnd),
                    RAISE_TIMER,
                    RAISE_EVERY.as_millis() as u32,
                    None,
                );
            }
            return;
        }
        self.raised_at = Some(now);
        unsafe {
            let _ = KillTimer(Some(self.island.hwnd), RAISE_TIMER);
            let _ = SetWindowPos(
                self.island.hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            );
        }
    }

    /// The raise put off by `raise_docked`.
    pub(in crate::win) fn raise_timer(&mut self) {
        unsafe {
            let _ = KillTimer(Some(self.island.hwnd), RAISE_TIMER);
        }
        self.raised_at = None;
        self.raise_docked();
    }
}
