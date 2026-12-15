// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Jeremi16

//! Dryisle: the island docked in a taskbar (phase 03). Its window stays as Isle made it (as big as the island ever
//! gets, the shape drawn from its top, the rest see-through and given no clicks by its region); what changes is
//! where the window goes. Each frame it is moved for the shape to rest on a line: closed, its pill in the middle of
//! the taskbar's slot; open (an alert, the assistant), its bottom edge 8 px above the taskbar, so it grows up from
//! there and never covers the taskbar's buttons. Both the line and the pill's place across the taskbar move on
//! springs: a slot that moves (an app opened) slides the pill there.

use crate::spring::{GENTLE, ISLAND, Spring};
use crate::taskbar_math::{
    Edge, Position, Rect, keep_on, offset_centre, pill_centre, rest_line, window_at,
};

use super::Placed;

/// How far an open island floats off the taskbar, and keeps from the display's sides, in CSS pixels.
pub const OPEN_GAP: f64 = 8.0;
pub const SIDE_MARGIN: f64 = 8.0;

pub struct Dock {
    /// The taskbar's window, its edge and place, its slot and its display (screen pixels).
    pub taskbar: isize,
    pub edge: Edge,
    pub bar: Rect,
    pub slot: Rect,
    pub monitor: Rect,
    pub position: Position,
    /// The slot was placed without the taskbar's parts read (Windows 10's taskbar, UIA late or Explorer hung).
    pub guessed: bool,
    /// Why the closed pill is put away (phase 04): the taskbar auto-hidden and down, Explorer hung, no room left in
    /// the taskbar (`slot` is the last one), or no taskbar at all (Explorer gone, until it starts over).
    pub tucked: bool,
    pub hung: bool,
    pub full: bool,
    pub gone: bool,
    /// Settings (plan/06): the pill moved by hand across its slot (screen pixels, right when positive), and kept
    /// shown while the taskbar is auto-hidden and down (`taskbar.hide_with_autohide` off).
    pub offset: f64,
    pub keep_up: bool,
    /// The pill's middle across the screen, and the line the island rests on (`rest_line`), in screen pixels.
    centre: Spring,
    line: Spring,
    /// Whether the springs were ever aimed (the first aim puts them there at once).
    aimed: bool,
    /// Where the window was last put.
    pub at: Option<(i32, i32)>,
}

impl Dock {
    pub fn new(placed: &Placed, position: Position) -> Option<Dock> {
        let slot = placed.slot?;
        Some(Dock {
            taskbar: placed.taskbar,
            edge: placed.edge,
            bar: placed.bar,
            slot: slot.rect,
            monitor: placed.monitor,
            position,
            guessed: slot.guessed,
            tucked: placed.tucked,
            hung: placed.hung,
            full: false,
            gone: false,
            offset: 0.0,
            keep_up: false,
            centre: Spring::new(0.0, GENTLE),
            line: Spring::new(0.0, ISLAND),
            aimed: false,
            at: None,
        })
    }

    /// The same taskbar's new slot: the springs go on from where they are.
    pub fn retarget(&mut self, other: Dock) {
        self.taskbar = other.taskbar;
        self.edge = other.edge;
        self.bar = other.bar;
        self.slot = other.slot;
        self.monitor = other.monitor;
        self.position = other.position;
        self.guessed = other.guessed;
        self.tucked = other.tucked;
        self.hung = other.hung;
        self.full = false;
        self.gone = false;
    }

    /// The taskbar as it is now, with no room for the pill (`slot` kept, for where alerts float).
    pub fn no_room(&mut self, placed: &Placed) {
        self.bar = placed.bar;
        self.tucked = placed.tucked;
        self.hung = placed.hung;
        self.full = true;
        self.gone = false;
    }

    /// Whether the closed pill is put away (hidden): it has nowhere to be, or the taskbar isn't there to be in.
    /// Alerts and the open island still show, floating where the taskbar shows.
    pub fn stowed(&self) -> bool {
        (self.tucked && !self.keep_up) || self.hung || self.full || self.gone
    }

    /// Aims the springs: the closed pill `closed` pixels wide and `pill` tall, open or not; at once when `jump`
    /// (animations off, or the first time).
    pub fn aim(&mut self, closed: f64, pill: f64, open: bool, scale: f64, jump: bool) {
        let centre = offset_centre(
            &self.slot,
            pill_centre(&self.slot, self.position, closed),
            closed,
            self.offset,
        );
        let line = rest_line(self.edge, &self.bar, pill, OPEN_GAP * scale, open);
        if jump || !self.aimed {
            self.centre.reset(centre);
            self.line.reset(line);
            self.aimed = true;
        } else {
            self.centre.set_target(centre);
            self.line.set_target(line);
        }
    }

    pub fn step(&mut self, dt: f64) {
        self.centre.step(dt);
        self.line.step(dt);
    }

    pub fn settled(&self) -> bool {
        self.centre.settled() && self.line.settled()
    }

    /// Where the window goes for its shape, `left` to `right` and `top` to `bottom` in its pixels (its middle
    /// `middle`), to rest where the springs are now, kept on the display.
    pub fn window(
        &self,
        scale: f64,
        middle: f64,
        (left, right): (f64, f64),
        (top, bottom): (f64, f64),
    ) -> (i32, i32) {
        let centre = keep_on(
            self.centre.value,
            right - left,
            &self.monitor,
            SIDE_MARGIN * scale,
        );
        let (x, y) = window_at(self.edge, self.line.value, centre, middle, top, bottom);
        // A panel taller than the room left above the taskbar (tall notifications on a short display): its far edge
        // kept on the display, its near one over the taskbar.
        let margin = (SIDE_MARGIN * scale).round() as i32;
        let y = match self.edge {
            Edge::Top => y.min(self.monitor.bottom - margin - bottom.round() as i32),
            _ => y.max(self.monitor.top + margin - top.round() as i32),
        };
        (x, y)
    }
}
