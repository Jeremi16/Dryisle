// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Jeremi16

//! Dryisle: the taskbar's settings (plan/06) taking hold at once, with no restart: the watcher told the position
//! and the widest pill (it looks again within 150 ms and the island hears the new slots), and the island docked,
//! moved or sent to the top of the screen as Settings now says.

use crate::settings::Settings;

use super::super::App;

impl App {
    /// At the start, before the watcher's first look: it looks with Settings' position and width.
    pub(in crate::win) fn taskbar_start(&self) {
        let taskbar = self.settings.taskbar;
        super::want(taskbar.position, taskbar.max_width);
    }

    /// Settings changed (`adopt`): what changed in the taskbar's settings, or the island's display, followed.
    pub(in crate::win) fn taskbar_adopted(&mut self, before: &Settings) {
        let (now, was) = (self.settings.taskbar, before.taskbar);
        if now == was {
            return;
        }
        super::note(&format!("settings: {now:?}"));
        super::want(now.position, now.max_width);
        // In or out of the taskbar, the pill nudged or kept up: at once, with the slots as they are; a new position
        // or width also comes back from the watcher with the slots it finds.
        self.follow_taskbar();
    }
}
