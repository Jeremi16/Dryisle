// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Jeremi16

//! Dryisle: where the pill fits in a taskbar, as plain sums (no Windows calls), so it is tested on any system.
//! Everything is in physical pixels; `Want::at_dpi` turns the pill's sizes in CSS pixels into them.

/// A rectangle as Windows has one: right and bottom just outside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    pub fn width(&self) -> i32 {
        self.right - self.left
    }

    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }

    pub fn is_empty(&self) -> bool {
        self.width() <= 0 || self.height() <= 0
    }

    /// Whether `other` lies within this one, give or take `slack` pixels on each side.
    pub fn holds(&self, other: &Rect, slack: i32) -> bool {
        other.left >= self.left - slack
            && other.right <= self.right + slack
            && other.top >= self.top - slack
            && other.bottom <= self.bottom + slack
    }

    /// The smallest rectangle around both.
    pub fn union(&self, other: &Rect) -> Rect {
        Rect::new(
            self.left.min(other.left),
            self.top.min(other.top),
            self.right.max(other.right),
            self.bottom.max(other.bottom),
        )
    }
}

/// The side of its display a taskbar is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Bottom,
    Top,
    Left,
    Right,
}

impl Edge {
    /// The edge as `SHAppBarMessage` says it (ABE_LEFT 0, ABE_TOP 1, ABE_RIGHT 2, ABE_BOTTOM 3).
    pub fn from_abe(abe: u32) -> Option<Edge> {
        match abe {
            0 => Some(Edge::Left),
            1 => Some(Edge::Top),
            2 => Some(Edge::Right),
            3 => Some(Edge::Bottom),
            _ => None,
        }
    }

    /// Whether the pill can lie along it: only a taskbar across the display, at its top or bottom.
    pub fn across(self) -> bool {
        matches!(self, Edge::Bottom | Edge::Top)
    }
}

/// The edge a taskbar at `bar` is on, on a display at `monitor`: the side it touches, by its shape (a second
/// display's taskbar has no `SHAppBarMessage` of its own).
pub fn edge_of(bar: &Rect, monitor: &Rect) -> Edge {
    if bar.width() >= bar.height() {
        let to_top = (bar.top - monitor.top).abs();
        let to_bottom = (monitor.bottom - bar.bottom).abs();
        if to_top < to_bottom {
            Edge::Top
        } else {
            Edge::Bottom
        }
    } else {
        let to_left = (bar.left - monitor.left).abs();
        let to_right = (monitor.right - bar.right).abs();
        if to_left < to_right {
            Edge::Left
        } else {
            Edge::Right
        }
    }
}

/// Where in the taskbar the pill goes (Settings' `taskbar.position`: "near_tray", "center", "left").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Position {
    /// In the free space right beside the tray (the clock), on its left.
    #[default]
    #[serde(alias = "neartray", alias = "tray")]
    NearTray,
    /// In the free space nearest the taskbar's middle.
    #[serde(alias = "centre")]
    Center,
    /// In the first free space from the left.
    Left,
}

/// The pill's size, as it would like it, in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Want {
    /// Its width when there is room.
    pub width: i32,
    /// The least it may shrink to (the time alone); narrower than this it is not shown.
    pub min_width: i32,
    /// Space kept between it and anything else in the taskbar, and the taskbar's ends.
    pub margin: i32,
    pub position: Position,
}

impl Want {
    /// Sizes in CSS pixels, at a display's `dpi` (96 is 100%).
    pub fn at_dpi(width: i32, min_width: i32, margin: i32, position: Position, dpi: u32) -> Want {
        Want {
            width: scale(width, dpi),
            min_width: scale(min_width, dpi),
            margin: scale(margin, dpi),
            position,
        }
    }
}

/// `css` pixels at `dpi`, rounded.
pub fn scale(css: i32, dpi: u32) -> i32 {
    let dpi = if dpi == 0 { 96 } else { dpi as i64 };
    ((css as i64 * dpi + 48) / 96) as i32
}

/// What is known of one taskbar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bar {
    pub rect: Rect,
    pub edge: Edge,
    /// The tray (icons, the clock), if it was found.
    pub tray: Option<Rect>,
    /// Everything else in it that the pill must not cover: Start, Search, Task view, Widgets, the apps' buttons.
    pub used: Vec<Rect>,
    /// Whether `used` is all of it: the taskbar's parts were read. Not, and the free space is unknown, so the pill
    /// keeps to a narrow, safe place beside the tray.
    pub complete: bool,
}

/// Where the pill goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    /// Physical pixels: the free space's span, the taskbar's height (phase 03 pads it).
    pub rect: Rect,
    pub edge: Edge,
    /// Narrower than it wanted: the free space was short.
    pub shrunk: bool,
    /// Placed without knowing the taskbar's parts (`Bar::complete` false).
    pub guessed: bool,
}

/// The free spans across `bar`, left to right: what nothing in it covers, `margin` away from each part and the
/// taskbar's ends.
pub fn free(bar: &Bar, margin: i32) -> Vec<(i32, i32)> {
    let start = bar.rect.left + margin;
    let end = bar.rect.right - margin;
    let mut taken: Vec<(i32, i32)> = bar
        .used
        .iter()
        .chain(bar.tray.iter())
        .filter(|r| !r.is_empty() && r.right > bar.rect.left && r.left < bar.rect.right)
        .map(|r| (r.left - margin, r.right + margin))
        .collect();
    taken.sort_unstable();
    let mut spans = Vec::new();
    let mut at = start;
    for (left, right) in taken {
        if left > at {
            spans.push((at, left.min(end)));
        }
        at = at.max(right);
        if at >= end {
            break;
        }
    }
    if at < end {
        spans.push((at, end));
    }
    spans.retain(|(left, right)| right > left);
    spans
}

/// Where the pill goes in `bar`, as `want` asks; `None` when it is not across the display or no free span is wide
/// enough for even its narrowest.
pub fn slot(bar: &Bar, want: &Want) -> Option<Slot> {
    if !bar.edge.across() || bar.rect.is_empty() || want.min_width <= 0 {
        return None;
    }
    let width = want.width.max(want.min_width);
    let place = |left: i32, right: i32, shrunk: bool, guessed: bool| Slot {
        rect: Rect::new(left, bar.rect.top, right, bar.rect.bottom),
        edge: bar.edge,
        shrunk,
        guessed,
    };
    if !bar.complete {
        // Nothing known of the apps: the narrowest pill, just left of the tray (or of the last quarter, where a tray
        // usually is, when even the tray is unknown).
        let right = match bar.tray {
            Some(tray) => tray.left - want.margin,
            None => bar.rect.right - bar.rect.width() / 4,
        };
        let left = right - want.min_width;
        return (left >= bar.rect.left + want.margin)
            .then(|| place(left, right, width > want.min_width, true));
    }
    let spans: Vec<(i32, i32)> = free(bar, want.margin)
        .into_iter()
        .filter(|(left, right)| right - left >= want.min_width)
        .collect();
    let fit = |(left, right): (i32, i32)| (right - left).min(width);
    match want.position {
        Position::NearTray => {
            // The span ending where the tray begins; without a tray, the last one.
            let chosen = match bar.tray {
                Some(tray) => free(bar, want.margin)
                    .into_iter()
                    .rfind(|(_, right)| *right <= tray.left)
                    .filter(|(left, right)| right - left >= want.min_width),
                None => spans.last().copied(),
            }?;
            let w = fit(chosen);
            Some(place(chosen.1 - w, chosen.1, w < width, false))
        }
        Position::Left => {
            let chosen = *spans.first()?;
            let w = fit(chosen);
            Some(place(chosen.0, chosen.0 + w, w < width, false))
        }
        Position::Center => {
            let middle = bar.rect.left + bar.rect.width() / 2;
            // Each span's place nearest the middle; the nearest of them, the rightmost on a tie.
            spans
                .iter()
                .map(|&(left, right)| {
                    let w = fit((left, right));
                    let at = (middle - w / 2).clamp(left, right - w);
                    ((at + w / 2 - middle).abs(), at, w)
                })
                .fold(None, |best: Option<(i32, i32, i32)>, here| match best {
                    Some(best) if best.0 < here.0 => Some(best),
                    _ => Some(here),
                })
                .map(|(_, at, w)| place(at, at + w, w < width, false))
        }
    }
}

/// Where the closed pill's middle is across its slot, `width` pixels wide (no wider than the slot): against the slot's
/// right end beside the tray, in its middle, or at its left end.
pub fn pill_centre(slot: &Rect, position: Position, width: f64) -> f64 {
    let width = width.clamp(0.0, f64::from(slot.width().max(0)));
    match position {
        Position::NearTray => f64::from(slot.right) - width / 2.0,
        Position::Center => f64::from(slot.left + slot.right) / 2.0,
        Position::Left => f64::from(slot.left) + width / 2.0,
    }
}

/// The pill's middle `centre` moved `offset` pixels (Settings' `taskbar.offset_px`, right when positive), only as far
/// as the pill, `width` wide, stays inside its slot: an offset never puts it over a taskbar button or the tray.
pub fn offset_centre(slot: &Rect, centre: f64, width: f64, offset: f64) -> f64 {
    let width = width.clamp(0.0, f64::from(slot.width().max(0)));
    let low = f64::from(slot.left) + width / 2.0;
    let high = f64::from(slot.right) - width / 2.0;
    (centre + offset).clamp(low, high.max(low))
}

/// `centre` moved as little as needed for a shape `width` wide around it to stay on `display`, `margin` from its
/// sides (an open panel wider than the pill, its pill near the display's end).
pub fn keep_on(centre: f64, width: f64, display: &Rect, margin: f64) -> f64 {
    let low = f64::from(display.left) + margin + width / 2.0;
    let high = f64::from(display.right) - margin - width / 2.0;
    if low > high {
        f64::from(display.left + display.right) / 2.0
    } else {
        centre.clamp(low, high)
    }
}

/// The line the island rests on, in screen pixels, for a taskbar along `edge` at `bar`: closed, its pill (`pill`
/// pixels tall) in the middle of the taskbar; open, `gap` pixels off the taskbar, on the display's side. Along the
/// bottom this is the island's bottom edge (it grows up from it); along the top, its top edge (it grows down).
pub fn rest_line(edge: Edge, bar: &Rect, pill: f64, gap: f64, open: bool) -> f64 {
    let middle = f64::from(bar.top + bar.bottom) / 2.0;
    match (edge, open) {
        (Edge::Top, false) => middle - pill / 2.0,
        (Edge::Top, true) => f64::from(bar.bottom) + gap,
        (_, false) => middle + pill / 2.0,
        (_, true) => f64::from(bar.top) - gap,
    }
}

/// Where the window goes for the island's shape (`top` to `bottom`, and its middle `middle`, in the window's pixels)
/// to rest on `line` (`rest_line`) with its middle at `centre`.
pub fn window_at(
    edge: Edge,
    line: f64,
    centre: f64,
    middle: f64,
    top: f64,
    bottom: f64,
) -> (i32, i32) {
    let y = match edge {
        Edge::Top => line - top,
        _ => line - bottom,
    };
    ((centre - middle).round() as i32, y.round() as i32)
}

/// The programs that show the shell's own flyouts over the taskbar: Start, Search (Windows 10's `SearchApp.exe`),
/// Quick Settings, the calendar and notifications (`ShellHost.exe` on the newest Windows 11 builds). Any window of
/// theirs in front counts. Kept in this one list (and `EXPLORER_POPUPS`): the names change between builds.
pub const SHELL_HOSTS: &[&str] = &[
    "StartMenuExperienceHost.exe",
    "SearchHost.exe",
    "SearchApp.exe",
    "ShellExperienceHost.exe",
    "ShellHost.exe",
];

/// Explorer's own popups, by their window's class: the taskbar's right-click menu and jump lists (XAML), an app's
/// thumbnails, the tray's overflow (Windows 11, then 10), Alt+Tab and Task view, a classic menu.
pub const EXPLORER_POPUPS: &[&str] = &[
    "Xaml_WindowedPopupClass",
    "TaskListThumbnailWnd",
    "TopLevelWindowForOverflowXamlIsland",
    "NotifyIconOverflowWindow",
    "XamlExplorerHostIslandWindow",
    "#32768",
];

/// A program's file name, from its full path.
pub fn file_name(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

/// Whether a window of Explorer's, of `class`, is one of its popups.
pub fn explorer_popup(class: &str) -> bool {
    EXPLORER_POPUPS.contains(&class)
}

/// Whether the window in front, of `class` and shown by the program at `path`, is one of the shell's flyouts: the
/// pill stays below it, and the island closes for it.
pub fn shell_flyout(path: &str, class: &str) -> bool {
    let name = file_name(path);
    SHELL_HOSTS
        .iter()
        .any(|host| host.eq_ignore_ascii_case(name))
        || (name.eq_ignore_ascii_case("explorer.exe") && explorer_popup(class))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 1920×1080 display's taskbar at 100%: 48 pixels high at the bottom.
    const BAR: Rect = Rect::new(0, 1032, 1920, 1080);
    const TRAY: Rect = Rect::new(1700, 1032, 1920, 1080);

    fn button(left: i32, width: i32) -> Rect {
        Rect::new(left, 1036, left + width, 1076)
    }

    /// Start, Search, Task view and `apps` buttons, centred as Windows 11 centres them by default.
    fn centred(apps: i32) -> Vec<Rect> {
        let count = 3 + apps;
        let width = 44;
        let first = 960 - count * width / 2;
        (0..count)
            .map(|i| button(first + i * width, width))
            .collect()
    }

    fn bar(used: Vec<Rect>) -> Bar {
        Bar {
            rect: BAR,
            edge: Edge::Bottom,
            tray: Some(TRAY),
            used,
            complete: true,
        }
    }

    fn want(position: Position) -> Want {
        Want::at_dpi(240, 96, 8, position, 96)
    }

    #[test]
    fn near_the_tray_it_sits_right_against_it() {
        let slot = slot(&bar(centred(2)), &want(Position::NearTray)).unwrap();
        assert_eq!(slot.rect, Rect::new(1700 - 8 - 240, 1032, 1700 - 8, 1080));
        assert_eq!(slot.edge, Edge::Bottom);
        assert!(!slot.shrunk && !slot.guessed);
    }

    #[test]
    fn centred_it_takes_the_free_space_nearest_the_middle_on_the_right() {
        let used = centred(2);
        let apps_end = used.last().unwrap().right;
        let slot = slot(&bar(used), &want(Position::Center)).unwrap();
        // The apps hold the middle: the nearest free place starts just after them (the right side wins the tie).
        assert_eq!(slot.rect.left, apps_end + 8);
        assert_eq!(slot.rect.width(), 240);
    }

    #[test]
    fn with_the_taskbar_on_the_left_the_free_space_is_after_the_apps() {
        // Windows 11's left alignment: Start, Search, Task view and five apps from the left edge.
        let used: Vec<Rect> = (0..8).map(|i| button(12 + i * 44, 44)).collect();
        let end = used.last().unwrap().right;
        let left = slot(&bar(used.clone()), &want(Position::Left)).unwrap();
        assert_eq!(left.rect.left, end + 8);
        let near = slot(&bar(used), &want(Position::NearTray)).unwrap();
        assert_eq!(near.rect.right, 1700 - 8);
    }

    #[test]
    fn a_narrow_gap_shrinks_it_and_none_hides_it() {
        // So many apps that 150 pixels are left before the tray: narrower than it wants, wider than its least.
        let tight: Vec<Rect> = vec![Rect::new(0, 1032, 1700 - 8 - 150 - 8, 1080)];
        let slot_ = slot(&bar(tight), &want(Position::NearTray)).unwrap();
        assert_eq!(slot_.rect.width(), 150);
        assert!(slot_.shrunk);
        // 60 pixels: not even the time fits.
        let full: Vec<Rect> = vec![Rect::new(0, 1032, 1700 - 8 - 60 - 8, 1080)];
        assert_eq!(slot(&bar(full.clone()), &want(Position::NearTray)), None);
        assert_eq!(slot(&bar(full.clone()), &want(Position::Center)), None);
        assert_eq!(slot(&bar(full), &want(Position::Left)), None);
    }

    #[test]
    fn sizes_follow_the_display_scale() {
        let at150 = Want::at_dpi(240, 96, 8, Position::NearTray, 144);
        assert_eq!((at150.width, at150.min_width, at150.margin), (360, 144, 12));
        assert_eq!(Want::at_dpi(240, 96, 8, Position::NearTray, 0).width, 240);
        assert_eq!(scale(15, 120), 19);
        // A 4K display at 150%: the taskbar 72 pixels high, the pill 360 wide beside the tray.
        let big = Bar {
            rect: Rect::new(0, 2088, 3840, 2160),
            edge: Edge::Bottom,
            tray: Some(Rect::new(3400, 2088, 3840, 2160)),
            used: vec![Rect::new(1700, 2092, 2140, 2156)],
            complete: true,
        };
        let slot = slot(&big, &at150).unwrap();
        assert_eq!(slot.rect, Rect::new(3400 - 12 - 360, 2088, 3400 - 12, 2160));
    }

    #[test]
    fn a_taskbar_at_the_top_works_the_same_and_one_at_the_side_not_at_all() {
        let top = Bar {
            rect: Rect::new(0, 0, 1920, 48),
            edge: Edge::Top,
            tray: Some(Rect::new(1700, 0, 1920, 48)),
            used: vec![Rect::new(800, 4, 1100, 44)],
            complete: true,
        };
        let slot_ = slot(&top, &want(Position::NearTray)).unwrap();
        assert_eq!(slot_.rect, Rect::new(1452, 0, 1692, 48));
        assert_eq!(slot_.edge, Edge::Top);
        let side = Bar {
            rect: Rect::new(0, 0, 62, 1080),
            edge: Edge::Left,
            tray: None,
            used: vec![],
            complete: true,
        };
        assert_eq!(slot(&side, &want(Position::NearTray)), None);
    }

    #[test]
    fn a_second_display_left_of_the_first_has_its_own_slot() {
        // Its coordinates are negative; nothing in the sums assumes they start at 0.
        let monitor = Rect::new(-1920, 0, 0, 1080);
        let rect = Rect::new(-1920, 1032, 0, 1080);
        assert_eq!(edge_of(&rect, &monitor), Edge::Bottom);
        let second = Bar {
            rect,
            edge: edge_of(&rect, &monitor),
            tray: Some(Rect::new(-150, 1032, 0, 1080)),
            used: vec![Rect::new(-1100, 1036, -820, 1076)],
            complete: true,
        };
        let slot_ = slot(&second, &want(Position::NearTray)).unwrap();
        assert_eq!(slot_.rect, Rect::new(-150 - 8 - 240, 1032, -158, 1080));
        assert_eq!(edge_of(&Rect::new(-1920, 0, 0, 48), &monitor), Edge::Top);
        assert_eq!(edge_of(&Rect::new(-62, 0, 0, 1080), &monitor), Edge::Right);
    }

    #[test]
    fn unread_parts_give_the_narrowest_pill_beside_the_tray() {
        let unknown = Bar {
            complete: false,
            ..bar(vec![])
        };
        let slot_ = slot(&unknown, &want(Position::Center)).unwrap();
        assert_eq!(slot_.rect, Rect::new(1700 - 8 - 96, 1032, 1692, 1080));
        assert!(slot_.guessed && slot_.shrunk);
        // Not even the tray: left of the taskbar's last quarter.
        let blind = Bar {
            tray: None,
            ..unknown
        };
        assert_eq!(
            slot(&blind, &want(Position::NearTray)).unwrap().rect.right,
            1920 - 480
        );
    }

    #[test]
    fn free_spans_skip_overlapping_parts_and_keep_the_margins() {
        let parts = bar(vec![
            Rect::new(100, 1032, 200, 1080),
            Rect::new(150, 1032, 300, 1080),
            Rect::new(1000, 1032, 1100, 1080),
        ]);
        assert_eq!(free(&parts, 8), vec![(8, 92), (308, 992), (1108, 1692)]);
        // Something outside the taskbar (a tray icon in its overflow) is ignored.
        let outside = bar(vec![Rect::new(1800, 900, 1840, 940)]);
        assert_eq!(free(&outside, 0).len(), 1);
    }

    #[test]
    fn an_offset_moves_the_pill_only_within_its_slot() {
        let slot = Rect::new(1000, 1040, 1400, 1080);
        let centre = pill_centre(&slot, Position::Center, 100.0);
        assert_eq!(offset_centre(&slot, centre, 100.0, 0.0), 1200.0);
        assert_eq!(offset_centre(&slot, centre, 100.0, 40.0), 1240.0);
        assert_eq!(offset_centre(&slot, centre, 100.0, -40.0), 1160.0);
        // Never past the slot's ends: near the tray, further right stays where it is.
        let near = pill_centre(&slot, Position::NearTray, 100.0);
        assert_eq!(offset_centre(&slot, near, 100.0, 60.0), 1350.0);
        assert_eq!(offset_centre(&slot, near, 100.0, -1000.0), 1050.0);
        // A pill as wide as the slot doesn't move.
        assert_eq!(offset_centre(&slot, centre, 400.0, 30.0), 1200.0);
    }

    #[test]
    fn positions_read_from_their_names() {
        let read = |text: &str| serde_json::from_str::<Position>(text).ok();
        assert_eq!(read(r#""center""#), Some(Position::Center));
        assert_eq!(read(r#""centre""#), Some(Position::Center));
        assert_eq!(read(r#""near_tray""#), Some(Position::NearTray));
        assert_eq!(read(r#""neartray""#), Some(Position::NearTray));
        assert_eq!(read(r#""left""#), Some(Position::Left));
        assert_eq!(read(r#""middle""#), None);
        assert_eq!(Edge::from_abe(3), Some(Edge::Bottom));
        assert_eq!(Edge::from_abe(9), None);
    }
    #[test]
    fn the_pill_sits_in_its_slot_as_the_position_asks() {
        let slot = Rect::new(1000, 1032, 1400, 1080);
        assert_eq!(pill_centre(&slot, Position::NearTray, 200.0), 1300.0);
        assert_eq!(pill_centre(&slot, Position::Center, 200.0), 1200.0);
        assert_eq!(pill_centre(&slot, Position::Left, 200.0), 1100.0);
        // Wider than the slot: no wider than it.
        assert_eq!(pill_centre(&slot, Position::NearTray, 900.0), 1200.0);
    }

    #[test]
    fn an_open_panel_stays_on_its_display() {
        let display = Rect::new(0, 0, 1920, 1080);
        // Its pill beside the tray: a 600 px panel moved left to stay 8 px from the right edge.
        assert_eq!(keep_on(1800.0, 600.0, &display, 8.0), 1912.0 - 300.0);
        // Room enough: where it was.
        assert_eq!(keep_on(960.0, 600.0, &display, 8.0), 960.0);
        // On a display left of the main one, at its left end.
        let left = Rect::new(-1920, 0, 0, 1080);
        assert_eq!(keep_on(-1900.0, 400.0, &left, 8.0), -1912.0 + 200.0);
        // Wider than the display: its middle.
        assert_eq!(keep_on(100.0, 3000.0, &display, 8.0), 960.0);
    }

    #[test]
    fn closed_it_is_in_the_taskbar_and_open_it_floats_off_it() {
        let bar = Rect::new(0, 1032, 1920, 1080);
        // A 28 px pill in a 48 px taskbar: 10 px above and below.
        assert_eq!(rest_line(Edge::Bottom, &bar, 28.0, 8.0, false), 1070.0);
        assert_eq!(rest_line(Edge::Bottom, &bar, 28.0, 8.0, true), 1024.0);
        let top = Rect::new(0, 0, 1920, 48);
        assert_eq!(rest_line(Edge::Top, &top, 28.0, 8.0, false), 10.0);
        assert_eq!(rest_line(Edge::Top, &top, 28.0, 8.0, true), 56.0);
    }

    #[test]
    fn the_window_is_placed_for_its_shape_to_rest_on_the_line() {
        // A window 800 px wide (middle 400): the shape 3..31 in it, its bottom on 1070, its middle at 1300.
        assert_eq!(
            window_at(Edge::Bottom, 1070.0, 1300.0, 400.0, 3.0, 31.0),
            (900, 1039)
        );
        // Along the top: its top on the line.
        assert_eq!(
            window_at(Edge::Top, 10.0, 1300.0, 400.0, 3.0, 31.0),
            (900, 7)
        );
    }

    #[test]
    fn the_shells_flyouts_are_known_by_program_and_class() {
        let start = r"C:\Windows\SystemApps\Microsoft.Windows.StartMenuExperienceHost_cw5n1h2txyewy\StartMenuExperienceHost.exe";
        assert!(shell_flyout(start, "Windows.UI.Core.CoreWindow"));
        assert!(shell_flyout(
            r"C:\WINDOWS\SystemApps\X\searchhost.EXE",
            "Anything"
        ));
        let explorer = r"C:\Windows\explorer.exe";
        assert!(shell_flyout(explorer, "Xaml_WindowedPopupClass"));
        assert!(shell_flyout(explorer, "TaskListThumbnailWnd"));
        // File Explorer's own window, the taskbar itself, and any other app are not.
        assert!(!shell_flyout(explorer, "CabinetWClass"));
        assert!(!shell_flyout(explorer, "Shell_TrayWnd"));
        assert!(!shell_flyout(
            r"C:\Apps\Code.exe",
            "Xaml_WindowedPopupClass"
        ));
        assert_eq!(file_name("ShellHost.exe"), "ShellHost.exe");
        assert_eq!(file_name("C:/a/b.exe"), "b.exe");
    }
}
