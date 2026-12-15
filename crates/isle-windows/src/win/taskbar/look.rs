// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Jeremi16

//! Dryisle: how the docked pill looks against the taskbar (plan/05). Most of it is Isle's own and stays so:
//! - the island's fill falls back by itself from blurred glass, to smoked glass where this PC can't blur (no
//!   graphics card, Windows 10), to solid with transparency effects or energy saver on (`island::backdrop_on`);
//! - a contrast theme draws it in the theme's colours with a line round it (`look::contrast_paint`);
//! - with Windows' animation effects off nothing springs (`island::animations_on`; the dock jumps, dock.rs).
//!
//! What this adds while docked: the closed pill shows a little lighter under the pointer; under a contrast theme
//! or with transparency effects off, no light along an alert's edges and (contrast) no wash of the cover's colour
//! (island.rs); and which fill is in use is written to taskbar.log once, and again whenever it changes. Windows'
//! own system backdrop (DWMSBT_TRANSIENTWINDOW) is not used: it fills the window's whole region, square-cornered at
//! the pill's ends, where Isle's glass follows the shape.

use crate::layout::State;

use super::super::App;

impl App {
    /// After each message and frame, while docked: the pill lit under the pointer, and the fill in use logged.
    pub(in crate::win) fn follow_look(&mut self) {
        let lit = self.island.dock.is_some() && self.island.state == State::Closed && self.over;
        if self.island.set_hover_lit(lit) && !self.island.moving() {
            let _ = self.island.draw(&self.graphics);
        }
        if self.island.dock.is_none() {
            return;
        }
        let kind = self.island.backdrop_kind();
        if self.look_logged != kind {
            self.look_logged = kind;
            super::note(&format!("island fill: {kind}"));
        }
    }
}
