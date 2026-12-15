// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Jeremi16

//! Dryisle: the app following the taskbar watcher's slots: the island docked in its display's taskbar while there
//! is a slot for it, at the top of the screen as Isle has it otherwise (a taskbar at the side, none read, the
//! watcher off with DRYISLE_TASKBAR=0). Phase 04: the closed pill put away while it has nowhere to be, kept below
//! the shell's flyouts, and the open island closed when clicked away from.

use std::time::{Duration, Instant};

use windows::Win32::Foundation::POINT;
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::UI::WindowsAndMessaging::{
    HWND_TOPMOST, IsWindowVisible, KillTimer, SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE, SetTimer, SetWindowPos, ShowWindow,
};

use crate::layout::State;

use super::super::{App, island};
use super::dock::Dock;
use super::flyouts::{FLYOUT_EVERY_MS, FLYOUT_TIMER};
use super::outside::Outside;

/// Raised above the taskbar again at most this often (it comes back above the island each time it is clicked).
const RAISE_EVERY: Duration = Duration::from_millis(250);
pub const RAISE_TIMER: usize = 61;
/// The window in front changed: raised a little later, once a menu or a flyout it brings has been heard of.
const RAISE_SOON_MS: u32 = 120;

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
        // Settings' "Top of the screen" (plan/06): never docked, the island as Isle has it.
        if self.settings.taskbar.fallback_notch {
            return self.island.dock.take().is_some();
        }
        let display = self.island.display;
        let position = super::position();
        let all = super::latest();
        let here: Vec<&super::Placed> = all
            .iter()
            .filter(|placed| {
                let monitor = placed.monitor;
                (monitor.left, monitor.top, monitor.right, monitor.bottom)
                    == (display.left, display.top, display.right, display.bottom)
            })
            .collect();
        let wanted = here.iter().find_map(|placed| Dock::new(placed, position));
        let was = self.island.dock.is_some();
        match (self.island.dock.as_mut(), wanted) {
            // A guess (the taskbar's parts not read this time: Explorer busy) leaves a dock where it was, put away
            // while Explorer is hung.
            (Some(dock), Some(wanted)) if dock.taskbar == wanted.taskbar => {
                if wanted.guessed {
                    dock.hung = wanted.hung;
                    dock.tucked = wanted.tucked;
                    dock.full = false;
                    dock.gone = false;
                } else {
                    dock.retarget(wanted);
                }
            }
            // No taskbar at all (Explorer gone): the pill put away where it was until Explorer starts over.
            (Some(dock), None) if all.is_empty() => dock.gone = true,
            // The same taskbar with no room left: the pill put away, alerts still floating above it.
            (Some(dock), None)
                if here
                    .iter()
                    .any(|placed| placed.taskbar == dock.taskbar && placed.edge.across()) =>
            {
                if let Some(placed) = here.iter().find(|placed| placed.taskbar == dock.taskbar) {
                    dock.no_room(placed);
                }
            }
            // Never docked on a guess: the taskbar's parts never read (Windows 10's taskbar, or names this build
            // of Windows 11 doesn't use), the island stays at the top.
            (_, wanted) => self.island.dock = wanted.filter(|dock| !dock.guessed),
        }
        // Docked, never tucked away by auto-hide (nothing to tuck it into); moved and kept up as Settings says.
        let scale = self.island.scale();
        if let Some(dock) = self.island.dock.as_mut() {
            self.island.tucked = false;
            dock.offset = f64::from(self.settings.taskbar.offset_px) * scale;
            dock.keep_up = !self.settings.taskbar.hide_with_autohide;
        }
        // A taskbar too low for the pill (a small-buttons taskbar): put away as with no room (plan/05).
        let pill = (crate::layout::PILL_HEIGHT * self.island.scale()).ceil() as i32;
        if let Some(dock) = self.island.dock.as_mut()
            && !dock.gone
            && dock.slot.height() < pill
        {
            dock.full = true;
        }
        was != self.island.dock.is_some()
    }

    /// Docked: above the taskbar again (the window in front changed, Explorer started over, back from sleep), at
    /// most every 250 ms, the last ask kept for after.
    pub(in crate::win) fn raise_docked(&mut self) {
        // Not while a flyout is up (it stays above the pill), nor while the pill is put away.
        if self.island.dock.is_none() || self.island.hidden || self.flyout_open() || self.stowed {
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

    /// The window in front changed: raised after a moment, once a menu or flyout it opened has been heard of.
    pub(in crate::win) fn raise_soon(&mut self) {
        if self.island.dock.is_some() {
            unsafe {
                SetTimer(Some(self.island.hwnd), RAISE_TIMER, RAISE_SOON_MS, None);
            }
        }
    }

    /// Whether one of the shell's flyouts is up over the docked island's taskbar.
    pub(in crate::win) fn flyout_open(&self) -> bool {
        self.island.dock.is_some() && self.flyouts.open()
    }

    /// The watcher heard a flyout shown or hidden (`FLYOUT_MESSAGE`).
    pub(in crate::win) fn flyout_told(&mut self, shown: bool, window: isize) {
        let was = self.flyout_open();
        self.flyouts.told(shown, window);
        self.flyouts_changed(was);
    }

    /// The window in front changed, or the look while a flyout is up: what is up over the taskbar now.
    pub(in crate::win) fn follow_flyouts(&mut self) {
        if self.island.dock.is_none() {
            return;
        }
        let was = self.flyout_open();
        self.flyouts.look();
        self.flyouts_changed(was);
    }

    fn flyouts_changed(&mut self, was: bool) {
        unsafe {
            if self.flyouts.open() {
                SetTimer(Some(self.island.hwnd), FLYOUT_TIMER, FLYOUT_EVERY_MS, None);
            } else {
                let _ = KillTimer(Some(self.island.hwnd), FLYOUT_TIMER);
            }
        }
        let now = self.flyout_open();
        if now == was {
            return;
        }
        island::frames::event(&format!("flyout up {now}"));
        if !now {
            // Gone: above the taskbar again; the alerts that waited show (`agents_resume`).
            self.raise_docked();
            return;
        }
        match self.island.state {
            State::Open => {
                self.stop_typing(false);
                self.island
                    .go(&self.graphics, State::Closed, &self.settings);
                self.follow_ticks();
            }
            State::Voice => self.assistant_close(),
            State::Alert => {
                // The alert on show waits for the flyout to go (unless it only passed, the volume say).
                unsafe {
                    let _ = KillTimer(Some(self.island.hwnd), super::super::ALERT_TIMER);
                }
                self.island
                    .alerts
                    .shelve_unless(super::super::alert::Alert::passing);
                self.island
                    .go(&self.graphics, State::Closed, &self.settings);
                self.follow_ticks();
            }
            State::Closed => {}
        }
    }

    /// After each message and frame: the closed pill put away or shown again, and the mouse hook set while the
    /// docked island is open.
    pub(in crate::win) fn follow_docked(&mut self) {
        let stow = self.island.dock.as_ref().is_some_and(|dock| dock.stowed())
            && self.island.state == State::Closed
            && !self.island.moving();
        let was = std::mem::replace(&mut self.stowed, stow);
        if stow != was {
            island::frames::event(&format!("pill put away {stow}"));
        }
        // Only a window this hid (or hides) is shown again: hidden by a full-screen app, that has its say.
        if (stow || was) && !self.island.hidden {
            let shown = unsafe { IsWindowVisible(self.island.hwnd) }.as_bool();
            if shown == stow {
                unsafe {
                    let _ = ShowWindow(
                        self.island.hwnd,
                        if stow { SW_HIDE } else { SW_SHOWNOACTIVATE },
                    );
                }
                if !stow {
                    self.raise_docked();
                }
            }
        }
        self.follow_look();
        let hook =
            self.island.dock.is_some() && self.island.state == State::Open && !self.island.hidden;
        if hook != self.outside.is_some() {
            self.outside = if hook {
                Outside::start(self.island.hwnd)
            } else {
                None
            };
        }
    }

    /// A press somewhere while the docked island is open (`OUTSIDE_MESSAGE`, at `x`, `y` on the screen): off the
    /// island, it closes, as Esc closes it; not while the lyrics are pinned open or a file is dragged off the Shelf.
    pub(in crate::win) fn clicked_outside(&mut self, x: i32, y: i32) {
        if self.island.dock.is_none() || self.island.state != State::Open {
            return;
        }
        let mut at = POINT { x, y };
        unsafe {
            let _ = ScreenToClient(self.island.hwnd, &mut at);
        }
        if self.island.contains(at.x, at.y) || self.island.held() || self.shelf_holds_open() {
            return;
        }
        island::frames::event("clicked away from");
        self.stop_typing(false);
        self.island
            .go(&self.graphics, State::Closed, &self.settings);
        self.follow_ticks();
    }
}
