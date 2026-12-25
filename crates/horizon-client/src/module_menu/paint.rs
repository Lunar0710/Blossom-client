//! The crosshair's pixels: a grid to paint on, templates, and the crosshair as the game draws it.
use super::{Area, GOLD, HEADER, Hit, INK, INK_DARK, ModuleMenu, PAD, WHITE, crosshair, preview};
use crate::lang;
use crate::pvp::{Crosshair, GRID, Pixels, Shape, paint};
use crate::ui_theme::{Face, Ui};
use horizon_client_render::menu_style::hud_colour;

pub(super) const TEMPLATES: usize = 4;
fn template(index: usize) -> Pixels {
    match index {
        0 => paint(|x, y| {
            let far = x.abs().max(y.abs());
            x * y == 0 && (far == 0 || (2..=5).contains(&far))
        }),
        1 => paint(|x, y| x.abs() <= 1 && y.abs() <= 1 && x.abs() + y.abs() < 2),
        2 => paint(|x, y| {
            let d = ((x * x + y * y) as f32).sqrt();
            (d - 4.5).abs() < 0.6 || (x, y) == (0, 0)
        }),
        _ => paint(|x, y| x.abs() == y.abs() && (2..=5).contains(&x.abs())),
    }
}

/// The crosshair being painted; the module's changes only when it is saved.
pub(super) struct Paint {
    pub pixels: Pixels,
    /// Every stroke goes to all four quarters.
    pub mirror: bool,
    /// What the held button does: paint or erase.
    stroke: bool,
}
impl Default for Paint {
    fn default() -> Self {
        Self {
            pixels: [0; GRID],
            mirror: true,
            stroke: true,
        }
    }
}
impl Paint {
    /// The button went down on the grid.
    pub fn start(&mut self, erase: bool) {
        self.stroke = !erase;
    }
    /// Paints the cell at `part` of the grid (0 to 1 both ways).
    pub fn put(&mut self, part: (f32, f32)) {
        let cell = |v: f32| ((v * GRID as f32) as usize).min(GRID - 1);
        let (x, y) = (cell(part.0), cell(part.1));
        let (fx, fy) = (GRID - 1 - x, GRID - 1 - y);
        let all = [(x, y), (fx, y), (x, fy), (fx, fy)];
        for &(x, y) in &all[..if self.mirror { 4 } else { 1 }] {
            if self.stroke {
                self.pixels[y] |= 1 << x;
            } else {
                self.pixels[y] &= !(1 << x);
            }
        }
    }
    pub fn stamp(&mut self, index: usize) {
        self.pixels = template(index);
    }
    pub fn clear(&mut self) {
        self.pixels = [0; GRID];
    }
    pub fn invert(&mut self) {
        for row in &mut self.pixels {
            *row = !*row & ((1 << GRID) - 1);
        }
    }
}

impl ModuleMenu {
    pub(super) fn draw_paint(&mut self, ui: &mut Ui, c: &Crosshair, panel: Area, close: Area) {
        let back = Area::new(panel.x + PAD, close.y, 30.0, 30.0);
        self.round_button(ui, back, "arrow_left", Hit::Back);
        let (ink, ash) = (hud_colour(INK, 255), hud_colour(super::ASH, 255));
        let title = lang::get_or("blossom.paint.title", "Your crosshair");
        ui.text_line(Face::SemiBold, 20.0, 30.0, back.x + 44.0, back.y, ink, &title);
        let hint = lang::get_or(
            "blossom.paint.hint",
            "Left paints, right erases. Nothing changes until you save.",
        );
        ui.text(Face::Regular, 13.0, panel.x + PAD, panel.y + 58.0, ash, &hint);
        let save = lang::get_or("gui.done", "Done");
        self.solid(ui, close.x - 10.0, close.y, &save, Hit::PaintSave);

        let room = panel.h - HEADER - PAD;
        let cell = (room / GRID as f32).min(28.0).floor();
        let side = cell * GRID as f32;
        let grid = Area::new(panel.x + PAD, panel.y + HEADER - 8.0, side, side);
        ui.rounded(grid.x - 4.0, grid.y - 4.0, side + 8.0, side + 8.0, 8.0, hud_colour(0, 0x80));
        ui.border(
            grid.x - 4.0,
            grid.y - 4.0,
            side + 8.0,
            side + 8.0,
            8.0,
            hud_colour(GOLD, 0x50),
        );
        let middle = GRID / 2;
        for y in 0..GRID {
            for x in 0..GRID {
                let a = Area::new(
                    grid.x + x as f32 * cell,
                    grid.y + y as f32 * cell,
                    cell,
                    cell,
                );
                let on = self.paint.pixels[y] >> x & 1 == 1;
                let axis = x == middle || y == middle;
                let colour = match (on, a.has(ui.cursor)) {
                    (true, false) => hud_colour(GOLD, 255),
                    (true, true) => hud_colour(0x00FF_E08A, 255),
                    (false, true) => hud_colour(GOLD, 0x50),
                    (false, false) => hud_colour(WHITE, if axis { 0x1C } else { 0x0C }),
                };
                ui.rounded(a.x + 1.0, a.y + 1.0, cell - 2.0, cell - 2.0, 2.0, colour);
            }
        }
        self.hits.push((grid, Hit::Grid(grid)));

        let left = grid.x + side + 24.0;
        let width = panel.x + panel.w - PAD - left;
        let label = |ui: &mut Ui, y: f32, key: &str, english: &str| {
            let text = lang::get_or(key, english);
            ui.text(Face::Medium, 12.0, left, y, ash, &text);
        };
        // The game's size over a bright and a dark ground, with the module's colour and rim.
        label(ui, grid.y - 4.0, "blossom.paint.size", "In the game");
        let view = Area::new(left, grid.y + 16.0, width, 110.0);
        preview::scene(ui, view, preview::Sky::DAY);
        let mut c = *c;
        c.shape = Shape::Custom;
        c.pixels = self.paint.pixels;
        let k = ui.dp_per_gui();
        let y = view.y + view.h / 2.0;
        crosshair(ui, &c, (view.x + view.w * 0.28, y), k);
        crosshair(ui, &c, (view.x + view.w * 0.7, y), k * 2.0);

        let y = view.y + view.h + 16.0;
        label(ui, y, "blossom.paint.templates", "Templates");
        let names = [
            ("blossom.paint.cross", "Cross"),
            ("blossom.paint.dot", "Dot"),
            ("blossom.paint.circle", "Circle"),
            ("blossom.paint.x", "X"),
        ];
        let b = ((width - 3.0 * 8.0) / TEMPLATES as f32).min(64.0);
        for (i, (key, english)) in names.into_iter().enumerate() {
            let a = Area::new(left + i as f32 * (b + 8.0), y + 20.0, b, b + 18.0);
            let hover = a.has(ui.cursor);
            ui.rounded(a.x, a.y, a.w, a.h, 8.0, hud_colour(if hover { GOLD } else { 0 }, 0x40));
            let edge = if hover { hud_colour(GOLD, 0xC0) } else { hud_colour(WHITE, 0x20) };
            ui.border(a.x, a.y, a.w, a.h, 8.0, edge);
            let dot = (b - 16.0) / GRID as f32;
            for (r, row) in template(i).into_iter().enumerate() {
                for x in (0..GRID).filter(|x| row >> x & 1 == 1) {
                    let (px, py) = (a.x + 8.0 + x as f32 * dot, a.y + 8.0 + r as f32 * dot);
                    ui.rounded(px, py, dot, dot, 0.0, ink);
                }
            }
            let name = lang::get_or(key, english);
            let size = ui.fit(Face::Regular, 11.0, &name, b - 4.0);
            ui.text_centered(Face::Regular, size, a.x + b / 2.0, a.y + b - 2.0, ash, &name);
            self.hits.push((a, Hit::Stamp(i)));
        }
        let mut y = y + b + 54.0;
        let mut x = left;
        for (key, english, hit, on) in [
            ("blossom.paint.mirror", "Mirror", Hit::PaintMirror, self.paint.mirror),
            ("blossom.paint.invert", "Invert", Hit::PaintInvert, false),
            ("blossom.paint.clear", "Clear", Hit::PaintClear, false),
        ] {
            let text = lang::get_or(key, english);
            let w = ui.measure(Face::Medium, 13.0, &text) + 28.0;
            if x + w > left + width && x > left {
                (x, y) = (left, y + 38.0);
            }
            let a = Area::new(x, y, w, 30.0);
            let hover = a.has(ui.cursor);
            let fill = match (on, hover) {
                (true, _) => hud_colour(GOLD, 255),
                (_, true) => hud_colour(GOLD, 0x4D),
                _ => hud_colour(GOLD, 0x1C),
            };
            ui.rounded(a.x, a.y, a.w, a.h, 15.0, fill);
            ui.border(a.x, a.y, a.w, a.h, 15.0, hud_colour(GOLD, 0x70));
            let c = hud_colour(if on { INK_DARK } else { INK }, 255);
            ui.text_line(Face::Medium, 13.0, 30.0, a.x + 14.0, a.y, c, &text);
            self.hits.push((a, hit));
            x += w + 8.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strokes_reach_every_quarter_only_while_mirrored() {
        let on = |p: &Pixels| p.iter().map(|r| r.count_ones()).sum::<u32>();
        let mut p = Paint::default();
        p.start(false);
        p.put((0.0, 0.0));
        assert_eq!(on(&p.pixels), 4);
        p.mirror = false;
        p.start(true);
        p.put((0.999, 1.0));
        assert_eq!(on(&p.pixels), 3);
        p.invert();
        assert_eq!(on(&p.pixels), 225 - 3);
        p.clear();
        assert_eq!(on(&p.pixels), 0);
        for i in 0..TEMPLATES {
            p.stamp(i);
            assert!(on(&p.pixels) > 0);
        }
    }
}
