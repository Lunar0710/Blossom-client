//! The look of Horizon's graphics settings screen, in one place: sizes,
//! colours and the controls it draws with. The screen (`graphics_ui`) only
//! lays out rows and handles input; a menu theme replaces this module.
//!
//! Its colours come from `menu_style`, given at startup (in the official game the design
//! system's Blocks palette, `docs/design-system.md`), in a lighter form: square panels of
//! dark glass with a thin edge, so the world shows through, flat controls, and the face on
//! the one main button, in vanilla's font.
use crate::menu_style::{self, SettingsColours};
use crate::{
    hud::{HudAtlas, HudBatch},
    text::Text,
    ui,
};

/// The settings pages' colours (`menu_style`, given at startup).
fn b() -> &'static SettingsColours {
    &menu_style::get().settings
}
/// The pages drawn on vanilla's own surfaces (`menu_style::Surfaces::Vanilla`).
mod vanilla;
pub fn vanilla_surfaces() -> bool {
    menu_style::surfaces() == menu_style::Surfaces::Vanilla
}
thread_local! {
    /// Whether a world is behind the screen, as its backdrop was last drawn ([`veil_over`]): vanilla's
    /// list background is see-through over a world and solid over the menu's.
    static IN_WORLD: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// What a setting costs in frame time, shown with its description.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cost {
    None,
    Low,
    Medium,
    High,
    /// Turning it on makes frames faster (culling, caching, batching).
    Saves,
}
impl Cost {
    pub fn label(self) -> &'static str {
        match self {
            Cost::None => "No cost",
            Cost::Low => "Low cost",
            Cost::Medium => "Medium cost",
            Cost::High => "High cost",
            Cost::Saves => "Saves time",
        }
    }
    /// `0xRRGGBB`: the palette's success, warn and danger.
    pub fn rgb(self) -> u32 {
        match self {
            Cost::None => b().ink_soft,
            Cost::Low | Cost::Saves => b().success,
            Cost::Medium => b().warn,
            Cost::High => b().danger,
        }
    }
}

use menu_style::hud_colour as hex;
/// The plate and the strip: the page's dark, see-through, so the world shows behind them.
fn glass() -> u32 {
    hex(b().page, 196)
}
/// Their 1 px edge.
pub fn edge() -> u32 {
    hex(b().ink, 26)
}
/// A group's panel, a little lighter than the plate it sits on.
fn group_fill() -> u32 {
    hex(b().ink, 11)
}
/// A hovered or focused row, lit on its group's panel.
pub fn hover() -> u32 {
    hex(b().ink, 18)
}
/// The open page in the page list.
pub fn open() -> u32 {
    hex(b().ink, 26)
}
/// The rule under the plate's heading, and between two rows of a group.
pub fn head_rule() -> u32 {
    hex(b().ink, 31)
}
pub fn row_rule() -> u32 {
    hex(b().ink, 15)
}
/// Fields, boxes and the value stepper: sunk, see-through.
fn well_fill() -> u32 {
    hex(b().outline, 102)
}
/// A button, a slider's track, the scroller's thumb.
fn button_fill() -> u32 {
    hex(b().ink, 20)
}
fn button_hover() -> u32 {
    hex(b().ink, 41)
}
fn track_fill() -> u32 {
    hex(b().ink, 64)
}
fn handle_fill() -> u32 {
    hex(b().ink, 255)
}
/// The one main button.
pub fn face() -> u32 {
    hex(b().face, 255)
}
fn face_hover() -> u32 {
    hex(b().face_hover, 255)
}
/// What reads on [`face`]: dark on a bright one (Blossom Rust's gold), else white.
pub fn on_face() -> u32 {
    let [_, r, g, blue] = b().face.to_be_bytes().map(u32::from);
    if r * 299 + g * 587 + blue * 114 > 130_000 {
        hex(0x1C_1303, 255)
    } else {
        WHITE
    }
}
/// A button of the screens around the game (title, pause): dark glass with an edge of the accent,
/// the accent's face with a light rim under the cursor. Returns its label's colour.
pub(crate) fn menu_button(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    rect: [f32; 4],
    (active, lit): (bool, bool),
) -> u32 {
    if active && lit {
        round(batch, atlas, rect, 5.0, face());
        return on_face();
    }
    round(batch, atlas, rect, 5.0, hex(b().page, if active { 0xD8 } else { 0x90 }));
    round_ring(batch, atlas, rect, 5.0, hex(b().ink, if active { 0x38 } else { 0x18 }));
    if active { hex(b().ink, 255) } else { muted() }
}
pub fn accent() -> u32 {
    hex(b().accent, 255)
}
/// The palette's warning colour: a note about the current choice, not an error.
pub fn warn() -> u32 {
    hex(b().warn, 255)
}
/// Vanilla's white text, and its grey for what can't be used now.
pub const WHITE: u32 = u32::MAX;
pub fn muted() -> u32 {
    hex(b().muted, 255)
}
/// A page that isn't open, a value at rest.
pub fn soft() -> u32 {
    hex(b().ink_soft, 255)
}
/// Vanilla's grey for a tooltip's lines under its first (`ChatFormatting.GRAY`).
pub const GREY: u32 = hex(0xaaaaaa, 255);
/// A light veil over the backdrop, under the panels.
pub fn veil() -> u32 {
    hex(b().page, 77)
}

/// Sizes in GUI pixels.
/// Shorter screens than this (a 720p window at scale 3) keep a narrower margin on top.
pub const TITLED: f32 = 300.0;
pub const ROW: f32 = 20.0;
/// A group's name over its panel, and a page's over its groups while searching.
pub const GROUP_ROW: f32 = 14.0;
pub const PAGE_ROW: f32 = 16.0;
/// Space under a group's panel, and more before the next page's name.
pub const GROUP_GAP: f32 = 10.0;
pub const PAGE_GAP: f32 = 6.0;
/// The control on the right of a row (a button, a box or a slider), and the
/// left column: the search field, the page list and the buttons.
pub const CONTROL_W: f32 = 112.0;
pub const CONTROL_H: f32 = 16.0;
pub const SEARCH_H: f32 = 16.0;
/// Vanilla's scroller: the column `ui::Scroll::press` takes.
pub const SCROLLER_W: f32 = 6.0;
/// The strip under the plate that describes a setting.
pub const DOCK_H: f32 = 50.0;
pub const BUTTON_H: f32 = 20.0;
/// A row's name and control, from its group panel's edges.
pub const INSET: f32 = 10.0;
/// A slider's value beside its track, and the gap between them.
pub const SLIDER_VALUE_W: f32 = 76.0;
pub const SLIDER_VALUE_GAP: f32 = 6.0;
/// The handle's middle stops this far from the track's ends.
pub const SLIDER_END: f32 = 5.0;
/// Round a segment's label.
const SEGMENT_PAD: f32 = 5.0;

pub fn fill(batch: &mut HudBatch, atlas: &HudAtlas, [x, y, w, h]: [f32; 4], color: u32) {
    batch.fill(atlas, x, y, w, h, color);
}
/// The corners of `rect` rounded by `r`, as points of one quarter circle each: `(middle, from)`.
fn corners([x, y, w, h]: [f32; 4], r: f32) -> [([f32; 2], f32); 4] {
    use std::f32::consts::{FRAC_PI_2, PI};
    [
        ([x + r, y + r], PI),
        ([x + w - r, y + r], PI + FRAC_PI_2),
        ([x + w - r, y + h - r], 0.0),
        ([x + r, y + h - r], FRAC_PI_2),
    ]
}
const ARC: u32 = 8;
fn on_arc([x, y]: [f32; 2], from: f32, step: u32, r: f32) -> [f32; 2] {
    let (sin, cos) = (from + std::f32::consts::FRAC_PI_2 * step as f32 / ARC as f32).sin_cos();
    [x + cos * r, y + sin * r]
}
/// `rect` with round corners. No two parts overlap, so a see-through colour stays even.
pub fn round(batch: &mut HudBatch, atlas: &HudAtlas, rect: [f32; 4], r: f32, color: u32) {
    let [x, y, w, h] = rect;
    let r = r.min(w / 2.0).min(h / 2.0);
    fill(batch, atlas, [x + r, y, w - 2.0 * r, h], color);
    fill(batch, atlas, [x, y + r, r, h - 2.0 * r], color);
    fill(batch, atlas, [x + w - r, y + r, r, h - 2.0 * r], color);
    for (middle, from) in corners(rect, r) {
        for i in 0..ARC {
            let (a, b) = (on_arc(middle, from, i, r), on_arc(middle, from, i + 1, r));
            batch.fill_quad(atlas, [middle, a, b, middle], color);
        }
    }
}
/// The 1 px edge of a [`round`] shape.
pub fn round_ring(batch: &mut HudBatch, atlas: &HudAtlas, rect: [f32; 4], r: f32, color: u32) {
    let [x, y, w, h] = rect;
    let r = r.min(w / 2.0).min(h / 2.0).max(1.0);
    fill(batch, atlas, [x + r, y, w - 2.0 * r, 1.0], color);
    fill(batch, atlas, [x + r, y + h - 1.0, w - 2.0 * r, 1.0], color);
    fill(batch, atlas, [x, y + r, 1.0, h - 2.0 * r], color);
    fill(batch, atlas, [x + w - 1.0, y + r, 1.0, h - 2.0 * r], color);
    for (middle, from) in corners(rect, r) {
        for i in 0..ARC {
            let at = |step, r| on_arc(middle, from, step, r);
            let part = [at(i, r), at(i + 1, r), at(i + 1, r - 1.0), at(i, r - 1.0)];
            batch.fill_quad(atlas, part, color);
        }
    }
}
/// A 1 px ring inside `rect`: the keyboard or controller focus, in white as vanilla draws it.
pub fn ring(batch: &mut HudBatch, atlas: &HudAtlas, [x, y, w, h]: [f32; 4], color: u32) {
    batch.fill(atlas, x, y, w, 1.0, color);
    batch.fill(atlas, x, y + h - 1.0, w, 1.0, color);
    batch.fill(atlas, x, y + 1.0, 1.0, h - 2.0, color);
    batch.fill(atlas, x + w - 1.0, y + 1.0, 1.0, h - 2.0, color);
}
/// The screen's plate, and the strip under it: dark glass with a thin edge.
pub fn panel(batch: &mut HudBatch, atlas: &HudAtlas, rect: [f32; 4]) {
    round(batch, atlas, rect, 7.0, glass());
    round_ring(batch, atlas, rect, 7.0, edge());
}
/// A group's panel on the plate, its rows on it. Vanilla's lists have none.
pub fn group(batch: &mut HudBatch, atlas: &HudAtlas, rect: [f32; 4]) {
    if !vanilla_surfaces() {
        round(batch, atlas, rect, 5.0, group_fill());
    }
}
/// The veil over the backdrop, under the panels; none on vanilla's surfaces, whose list
/// backgrounds darken what they cover. `in_world`: a world is behind the screen.
pub fn veil_over(batch: &mut HudBatch, atlas: &HudAtlas, rect: [f32; 4], in_world: bool) {
    IN_WORLD.set(in_world);
    if !vanilla_surfaces() {
        fill(batch, atlas, rect, veil());
    }
}
/// The settings pages' plate and strip: a [`panel`], or vanilla's list background between its
/// separators.
pub fn sheet(batch: &mut HudBatch, atlas: &HudAtlas, rect: [f32; 4]) {
    if vanilla_surfaces() {
        return vanilla::sheet(batch, atlas, rect, IN_WORLD.get());
    }
    panel(batch, atlas, rect);
}
/// The rule under the plate's heading: vanilla's header separator on its surfaces.
pub fn heading_rule(batch: &mut HudBatch, atlas: &HudAtlas, rect: [f32; 4]) {
    if vanilla_surfaces() {
        return vanilla::separator(batch, atlas, rect, IN_WORLD.get());
    }
    fill(batch, atlas, rect, head_rule());
}
/// The rule between two rows of a group; vanilla's lists have none.
pub fn rule(batch: &mut HudBatch, atlas: &HudAtlas, rect: [f32; 4]) {
    if !vanilla_surfaces() {
        fill(batch, atlas, rect, row_rule());
    }
}
/// A row's light while it is pointed at or focused: on vanilla's surfaces, a selection list's
/// grey edge round it, its control lit too.
pub fn lit(batch: &mut HudBatch, atlas: &HudAtlas, rect: [f32; 4]) {
    if vanilla_surfaces() {
        return vanilla::outline(batch, atlas, rect);
    }
    round(batch, atlas, rect, 5.0, hover());
}
/// The open page in the page list: a plate with the accent's bar beside it, or vanilla's
/// selection-list entry (a grey outline round black; the focus ring makes it white).
pub fn open_page(batch: &mut HudBatch, atlas: &HudAtlas, rect: [f32; 4]) {
    if vanilla_surfaces() {
        return vanilla::selected(batch, atlas, rect);
    }
    round(batch, atlas, rect, 4.0, hex(b().accent, 0x30));
    let [x, y, _, h] = rect;
    round(batch, atlas, [x + 2.0, y + 4.0, 2.0, h - 8.0], 1.0, accent());
}
/// The width of a value's control (a cycler, a key) from the row's right edge: the value
/// between its arrows, or a vanilla button at least a control wide.
pub fn value_w(atlas: &HudAtlas, value: &str) -> f32 {
    let w = atlas.font.width(value);
    if vanilla_surfaces() {
        (w + vanilla::LABEL_PAD).max(CONTROL_W)
    } else {
        w + 18.0
    }
}
/// Where a value's control sits in the row at `y`, from `x` to `right`: a well 14 high, or a
/// vanilla button as tall as the row's other controls.
pub fn value_rect(x: f32, right: f32, y: f32) -> [f32; 4] {
    let h = if vanilla_surfaces() { CONTROL_H } else { 14.0 };
    [x, y + ((ROW - h) / 2.0).floor(), right - x, h]
}
/// A sunk well: the search field, the value stepper.
pub fn well(batch: &mut HudBatch, atlas: &HudAtlas, rect: [f32; 4]) {
    if vanilla_surfaces() {
        return vanilla::well(batch, atlas, rect);
    }
    round(batch, atlas, rect, 4.0, well_fill());
    round_ring(batch, atlas, rect, 4.0, edge());
}
/// The scroller: a faint track and its thumb, or vanilla's.
pub fn scroller(batch: &mut HudBatch, atlas: &HudAtlas, track: [f32; 4], thumb: [f32; 4]) {
    if vanilla_surfaces() {
        return vanilla::scroller(batch, atlas, track, thumb);
    }
    round(batch, atlas, track, 3.0, row_rule());
    round(batch, atlas, thumb, 3.0, track_fill());
}
/// `text` cut to `width` with an ellipsis, as a long name gives way to its control: the HUD
/// kit's `fit::ellipsize`.
pub use crate::hud_kit::fit::ellipsize as fit;
/// A switch ending at `right`, centred in the row at `y`: in the accent when on.
/// `lit`: pointed at or held; vanilla's box lights then.
pub fn checkbox(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    right: f32,
    y: f32,
    on: bool,
    (lit, live): (bool, bool),
) {
    if vanilla_surfaces() {
        return vanilla::checkbox(batch, atlas, [right, y], on, (lit, live));
    }
    // A switch: the accent with its knob at the right when on.
    let rect = [right - 20.0, y + 5.0, 20.0, 10.0];
    let track = match (on, live) {
        (true, true) => accent(),
        (true, false) => muted(),
        (false, _) => track_fill(),
    };
    round(batch, atlas, rect, 5.0, track);
    if lit && live {
        round_ring(batch, atlas, rect, 5.0, hex(b().ink, 0xA0));
    }
    let knob = if on { right - 9.0 } else { rect[0] + 1.0 };
    let color = if on && live { on_face() } else { soft() };
    round(batch, atlas, [knob, y + 6.0, 8.0, 8.0], 4.0, color);
}
/// A flat button with its label centred: Undo, Calibrate..., and Done in the
/// violet (`primary`). Pointed at or focused, vanilla's white edge.
pub fn button(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    rect: [f32; 4],
    label: &Text,
    flags: (bool, bool, bool),
) {
    button_with_room(batch, atlas, rect, label, flags, 0.0);
}
/// A button whose label leaves `room` at its left, for a controller's glyph drawn there
/// (`widgets::action_glyph_room`).
pub fn button_with_room(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    rect: [f32; 4],
    label: &Text,
    (hover, live, primary): (bool, bool, bool),
    room: f32,
) {
    if vanilla_surfaces() {
        return vanilla::button(batch, atlas, rect, label, (hover, live), room);
    }
    let [x, y, w, h] = rect;
    let face = match (live, primary, hover) {
        (false, _, _) => well_fill(),
        (true, true, false) => face(),
        (true, true, true) => face_hover(),
        (true, false, false) => button_fill(),
        (true, false, true) => button_hover(),
    };
    round(batch, atlas, rect, 4.0, face);
    if !primary || !live {
        let line = if hover && live { accent() } else { edge() };
        round_ring(batch, atlas, rect, 4.0, line);
    }
    let color = match (live, primary) {
        (false, _) => muted(),
        (true, true) => on_face(),
        (true, false) => WHITE,
    };
    let ty = y + ((h - 8.0) / 2.0).floor();
    let left = x + 2.0 + room;
    scrolling_label(
        batch,
        atlas,
        label,
        [left, ty, w - 4.0 - room],
        (y, h),
        color,
    );
}
/// A widget label of `[left, y, width]` inside the widget's `(top, height)`: centred when it fits,
/// else slid (vanilla `AbstractWidget.extractScrollingStringOverContents`) and clipped to the box.
fn scrolling_label(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    text: &Text,
    [left, y, width]: [f32; 3],
    (top, height): (f32, f32),
    color: u32,
) {
    ui::scrolling_text(
        batch,
        atlas,
        text,
        left,
        left + width,
        top,
        top + height,
        y,
        color,
    );
}
/// A slider: a thin track filled in the accent up to the handle at `position`, its value at the
/// right end of `rect`; or vanilla's, the value on the track.
pub fn slider(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    rect: [f32; 4],
    value: &Text,
    position: f32,
    (hover, live): (bool, bool),
) {
    if vanilla_surfaces() {
        return vanilla::slider(batch, atlas, rect, value, position, (hover, live));
    }
    let [x, y, w, h] = rect;
    let ty = y + ((h - 8.0) / 2.0).floor();
    let color = match (live, hover) {
        (false, _) => muted(),
        (true, true) => WHITE,
        (true, false) => soft(),
    };
    // The value ends where every row's control does; a long one slides in its own room.
    let room = SLIDER_VALUE_W.min(w);
    let shown = atlas.font.width_text(&value.resolved());
    if shown <= room {
        batch.text_styled(atlas, value, x + w - shown, ty, color, true);
    } else {
        scrolling_label(batch, atlas, value, [x + w - room, ty, room], (y, h), color);
    }
    let track = w - room - SLIDER_VALUE_GAP;
    let line = y + (h / 2.0).floor() - 1.0;
    // The handle's middle follows the pointer (`Columns::slider_at`).
    let at = (x + SLIDER_END + position.clamp(0.0, 1.0) * (track - 2.0 * SLIDER_END)).round();
    let start = x + SLIDER_END - 2.0;
    let end = x + track - SLIDER_END + 2.0;
    round(batch, atlas, [start, line - 0.5, end - start, 3.0], 1.5, track_fill());
    let filled = if live { accent() } else { muted() };
    round(batch, atlas, [start, line - 0.5, at - start, 3.0], 1.5, filled);
    let handle = if live { handle_fill() } else { muted() };
    if hover && live {
        round(batch, atlas, [at - 6.0, line - 5.0, 12.0, 12.0], 6.0, hex(b().accent, 0x50));
    }
    round(batch, atlas, [at - 4.0, line - 3.0, 8.0, 8.0], 4.0, handle);
}
/// How wide a choice of a row's segments is with `label` in it.
pub fn segment_w(atlas: &HudAtlas, label: &str) -> f32 {
    atlas.font.width(label) + 2.0 * SEGMENT_PAD
}
/// One choice of a row that shows them all side by side: the picked one on the face, or on
/// vanilla's surfaces the selection's box.
pub fn segment(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    rect: [f32; 4],
    label: &str,
    (picked, hover, live): (bool, bool, bool),
) {
    let [x, y, _, h] = rect;
    match (picked, vanilla_surfaces()) {
        (true, true) => vanilla::selected(batch, atlas, rect),
        (true, false) if live => round(batch, atlas, rect, 4.0, face()),
        (_, true) => {}
        _ => round(batch, atlas, rect, 4.0, well_fill()),
    }
    if hover && live && !picked {
        round(batch, atlas, rect, 4.0, button_hover());
    }
    let color = match (live, picked || hover) {
        (false, _) => muted(),
        (true, _) if picked && !vanilla_surfaces() => on_face(),
        (true, true) => WHITE,
        (true, false) => soft(),
    };
    let ty = y + ((h - 8.0) / 2.0).floor();
    let label = Text::literal(label.to_owned());
    batch.text_styled(atlas, &label, x + SEGMENT_PAD, ty, color, true);
}
/// An arrow head with its tip at `[x, y]`, opening to the right (`way` 1) or the left (-1).
fn chevron(batch: &mut HudBatch, atlas: &HudAtlas, [x, y]: [f32; 2], way: f32, color: u32) {
    for side in [-1.0, 1.0] {
        let (tip, end) = ([x, y], [x + 2.5 * way, y + 3.0 * side]);
        let thick = 1.2 * way;
        let part = [tip, end, [end[0] + thick, end[1]], [tip[0] + thick, tip[1]]];
        batch.fill_quad(atlas, part, color);
    }
}
/// A value that a press steps through: in a well, between the arrows that say so.
pub fn cycler(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    rect: [f32; 4],
    value: &Text,
    (hover, live): (bool, bool),
) {
    if vanilla_surfaces() {
        return vanilla::cycler(batch, atlas, rect, value, (hover, live));
    }
    let [x, y, w, h] = rect;
    well(batch, atlas, rect);
    if hover && live {
        round_ring(batch, atlas, rect, 4.0, accent());
    }
    let ty = y + ((h - 8.0) / 2.0).floor();
    let arrows = if hover && live { accent() } else { muted() };
    chevron(batch, atlas, [x + 4.0, y + h / 2.0], 1.0, arrows);
    chevron(batch, atlas, [x + w - 4.0, y + h / 2.0], -1.0, arrows);
    let color = match (live, hover) {
        (false, _) => muted(),
        (true, true) => WHITE,
        (true, false) => soft(),
    };
    scrolling_label(batch, atlas, value, [x + 9.0, ty, w - 18.0], (y, h), color);
}
/// A tab as vanilla's Create World screen draws it (`MenuTabBar.MenuTabButton`), in any look:
/// the tab sprite, and on the open tab the menu background inside it and an underline under the
/// label. `(selected, lit, live)`: open; pointed at or focused; usable.
pub fn vanilla_tab(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    rect: [f32; 4],
    label: &Text,
    flags: (bool, bool, bool),
) {
    vanilla::tab(batch, atlas, rect, label, flags);
}
/// The top of a [`vanilla_tab`]'s label, for marks drawn on its line (a controller's glyphs).
pub fn vanilla_tab_label_y(y: f32, h: f32, open: bool) -> f32 {
    vanilla::tab_label_y(y, h, open)
}
/// A screen's title, centred at the top (split-screen profiles).
pub fn title(batch: &mut HudBatch, atlas: &HudAtlas, text: &Text) {
    let w = batch.width;
    ui::centered_text(batch, atlas, text, 0.0, 12.0, w, u32::MAX);
}
/// The cost's colour in the HUD's encoding: the square beside its name.
pub fn cost_color(cost: Cost) -> u32 {
    hex(cost.rgb(), 255)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn atlas() -> HudAtlas {
        HudAtlas::build(&horizon_assets::resource_source::ResourceSource::directory(
            (std::path::Path::new("/nonexistent/horizon-test-assets")).to_owned(),
        ))
        .unwrap()
    }

    fn x_span(batch: &HudBatch, plain: &HudBatch) -> (f32, f32) {
        let label = |v: &&crate::hud::HudVertex| !plain.vertices.iter().any(|p| p.pos == v.pos);
        batch
            .vertices
            .iter()
            .filter(label)
            .map(|v| v.pos[0])
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), x| {
                (lo.min(x), hi.max(x))
            })
    }

    /// A label wider than its widget slides inside the widget's box instead of being cut by
    /// characters; a short one stays centred.
    #[test]
    fn long_labels_stay_in_the_widget_and_short_ones_centred() {
        let atlas = atlas();
        let rect = [10.0, 20.0, 100.0, 20.0];
        let long = Text::literal("Graphics API: Prefer Vulkan (Experimental)");
        assert!(atlas.font.width_text(&long.resolved()) > rect[2]);
        let short = Text::literal("Done");
        let short_w = atlas.font.width_text(&short.resolved());
        let draws: [(&str, fn(&mut HudBatch, &HudAtlas, [f32; 4], &Text)); 5] = [
            ("button", |b, a, r, t| {
                button(b, a, r, t, (false, true, false))
            }),
            ("slider", |b, a, r, t| {
                slider(b, a, r, t, 0.5, (false, true))
            }),
            ("cycler", |b, a, r, t| cycler(b, a, r, t, (false, true))),
            ("open tab", |b, a, r, t| {
                vanilla_tab(b, a, r, t, (true, false, true))
            }),
            ("tab", |b, a, r, t| {
                vanilla_tab(b, a, r, t, (false, true, true))
            }),
        ];
        let looks = [menu_style::Surfaces::Flat, menu_style::Surfaces::Vanilla];
        for (surfaces, (name, draw)) in looks.into_iter().flat_map(|l| draws.map(|d| (l, d))) {
            let name = format!("{name} on {surfaces:?}");
            let draw = |batch: &mut HudBatch, text: &Text| {
                menu_style::with_surfaces(surfaces, || draw(batch, &atlas, rect, text))
            };
            let mut plain = HudBatch::scratch([640, 480]);
            draw(&mut plain, &Text::empty());
            let base = plain.vertices.len();
            let mut batch = HudBatch::scratch([640, 480]);
            draw(&mut batch, &long);
            assert!(batch.vertices.len() > base, "{name}: long label drawn");
            // The widget's own fill, track and handle also draw: only the label's vertices count.
            let label = batch
                .vertices
                .iter()
                .filter(|v| !plain.vertices.iter().any(|p| p.pos == v.pos));
            for v in label {
                assert!(
                    (rect[0]..=rect[0] + rect[2]).contains(&v.pos[0])
                        && (rect[1]..=rect[1] + rect[3]).contains(&v.pos[1]),
                    "{name}: {:?} outside the widget",
                    v.pos
                );
            }
            // The flat slider's value sits at its right end.
            if name == "slider on Flat" {
                continue;
            }
            // The label's own glyphs (past the widget's fill) start centred.
            let mut batch = HudBatch::scratch([640, 480]);
            draw(&mut batch, &short);
            let (lo, hi) = x_span(&batch, &plain);
            let middle = (lo + hi) / 2.0;
            let want = rect[0] + rect[2] / 2.0;
            assert!(
                (middle - want).abs() <= short_w / 2.0 + 2.0 && (middle - want).abs() < 3.0,
                "{name}: centre {middle}, want {want}"
            );
        }
    }

    /// A tab's label sits where vanilla's `MenuTabButton` puts it: for a 24 px tab, 8 px down
    /// while open and 10 px while not (`(top + bottom - 9) / 2 + 1`, its top 3 px lower).
    #[test]
    fn a_tab_label_sits_on_vanillas_line() {
        assert_eq!(vanilla_tab_label_y(0.0, 24.0, true), 8.0);
        assert_eq!(vanilla_tab_label_y(0.0, 24.0, false), 10.0);
        assert_eq!(vanilla_tab_label_y(40.0, 24.0, false), 50.0);
    }
}
