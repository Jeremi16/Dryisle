// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Jeremi16

//! Dryisle: the taskbar's own settings (plan/06), kept in settings.json under "taskbar". An older file has none and
//! reads them at their defaults; a value this Dryisle can't read costs only itself (`Settings::read`).
//!
//! The pill's style and its display are Isle's own settings, not repeated here: `look` (Black, or Glass for the
//! plan's "Blend") and `island_monitor`.

use serde::{Deserialize, Serialize};

use crate::taskbar_math::Position;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TaskbarSettings {
    /// Where in the taskbar the pill goes.
    pub position: Position,
    /// Moved by hand, in CSS pixels, right when positive; only within the free room (never over a button).
    pub offset_px: i32,
    /// The widest the closed pill gets in the taskbar, in CSS pixels.
    pub max_width: u32,
    /// The closed pill hidden while the taskbar is auto-hidden and down; off, it stays where the taskbar shows.
    pub hide_with_autohide: bool,
    /// The island at the top of the screen as Isle has it, never in the taskbar (it is there anyway where the
    /// taskbar can't be read: Windows 10, a taskbar at the side).
    pub fallback_notch: bool,
}

/// The offset's and the width's limits, in CSS pixels.
pub const MOST_OFFSET: i32 = 400;
pub const LEAST_WIDTH: u32 = 160;
pub const MOST_WIDTH: u32 = 480;

/// What Settings offers for each, and their names there.
pub const OFFSETS: [i32; 9] = [-64, -32, -16, -8, 0, 8, 16, 32, 64];
pub const OFFSET_NAMES: [&str; 9] = [
    "64 px left",
    "32 px left",
    "16 px left",
    "8 px left",
    "None",
    "8 px right",
    "16 px right",
    "32 px right",
    "64 px right",
];
pub const WIDTHS: [u32; 6] = [200, 240, 280, 320, 360, 400];
pub const WIDTH_NAMES: [&str; 6] = ["200 px", "240 px", "280 px", "320 px", "360 px", "400 px"];
pub const POSITIONS: [Position; 3] = [Position::NearTray, Position::Center, Position::Left];
pub const POSITION_NAMES: [&str; 3] = ["Near the tray", "Center", "Left"];

impl Default for TaskbarSettings {
    fn default() -> Self {
        Self {
            position: Position::NearTray,
            offset_px: 0,
            max_width: 320,
            hide_with_autohide: true,
            fallback_notch: false,
        }
    }
}

impl TaskbarSettings {
    /// Within their limits (a file edited by hand).
    pub fn kept_in_range(self) -> Self {
        Self {
            offset_px: self.offset_px.clamp(-MOST_OFFSET, MOST_OFFSET),
            max_width: self.max_width.clamp(LEAST_WIDTH, MOST_WIDTH),
            ..self
        }
    }

    /// Whether the island goes in the taskbar (Settings shows the taskbar's rows, and hides Isle's top-only ones).
    pub fn in_taskbar(&self) -> bool {
        !self.fallback_notch
    }
}

/// The place of the choice nearest `value` in `choices`.
pub fn nearest_offset(value: i32) -> usize {
    (0..OFFSETS.len())
        .min_by_key(|&i| OFFSETS[i].abs_diff(value))
        .unwrap_or(4)
}

pub fn nearest_width(value: u32) -> usize {
    (0..WIDTHS.len())
        .min_by_key(|&i| WIDTHS[i].abs_diff(value))
        .unwrap_or(3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    #[test]
    fn an_older_file_reads_the_taskbar_at_its_defaults() {
        let settings = Settings::parse(r#"{"look": "glass"}"#);
        assert_eq!(settings.taskbar, TaskbarSettings::default());
        assert_eq!(settings.taskbar.position, Position::NearTray);
        assert_eq!(settings.taskbar.max_width, 320);
        assert!(settings.taskbar.hide_with_autohide);
        assert!(settings.taskbar.in_taskbar());
    }

    #[test]
    fn the_taskbar_is_saved_and_read_back() {
        let settings = Settings {
            taskbar: TaskbarSettings {
                position: Position::Center,
                offset_px: -16,
                max_width: 280,
                hide_with_autohide: false,
                fallback_notch: true,
            },
            ..Settings::default()
        };
        let text = serde_json::to_string(&settings).unwrap();
        assert!(text.contains(r#""position":"center""#));
        assert_eq!(Settings::parse(&text).taskbar, settings.taskbar);
    }

    #[test]
    fn a_bad_value_costs_only_itself() {
        let settings = Settings::parse(
            r#"{"taskbar": {"position": "middle", "offset_px": 24, "max_width": 9000, "fallback_notch": true}}"#,
        );
        assert_eq!(settings.taskbar.position, Position::NearTray);
        assert_eq!(settings.taskbar.offset_px, 24);
        assert_eq!(settings.taskbar.max_width, MOST_WIDTH);
        assert!(settings.taskbar.fallback_notch);
        assert_eq!(
            Settings::parse(r#"{"taskbar": {"offset_px": -9000}}"#)
                .taskbar
                .offset_px,
            -MOST_OFFSET
        );
    }

    #[test]
    fn the_nearest_choices() {
        assert_eq!(OFFSETS[nearest_offset(0)], 0);
        assert_eq!(OFFSETS[nearest_offset(20)], 16);
        assert_eq!(OFFSETS[nearest_offset(-300)], -64);
        assert_eq!(WIDTHS[nearest_width(320)], 320);
        assert_eq!(WIDTHS[nearest_width(9000)], 400);
        assert_eq!(OFFSET_NAMES.len(), OFFSETS.len());
        assert_eq!(WIDTH_NAMES.len(), WIDTHS.len());
    }
}
