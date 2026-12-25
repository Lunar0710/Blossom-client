//! The attack indicator module: the attack cooldown at the crosshair as a bar, a ring or a
//! percentage, drawn the same in the game and in the module menu's preview.
use crate::pvp::{Attack, AttackStyle, Colour};
use crate::ui_theme::{Face, Ui};
use horizon_client_render::menu_style::hud_colour;

/// `percent` as an alpha byte.
fn alpha(percent: u8) -> u8 {
    (u32::from(percent.min(100)) * 255 / 100) as u8
}

/// Draws the indicator around the crosshair at `centre` (dp), `part` of the way charged.
pub fn draw(ui: &mut Ui, a: &Attack, part: f32, centre: (f32, f32)) {
    let part = part.clamp(0.0, 1.0);
    let ready = part >= 1.0;
    if ready && !a.always {
        return;
    }
    let colour = match a.ready {
        _ if a.rainbow => Colour::rainbow(),
        Some(colour) if ready => colour,
        _ => a.colour,
    };
    let ink = hud_colour(colour.argb(), alpha(a.opacity));
    let dark = if colour == Colour::Black { 0xFFFFFF } else { 0 };
    let track = hud_colour(dark, alpha(a.opacity) / 2);
    let k = f32::from(a.size) / 100.0;
    let (cx, cy) = centre;
    let away = f32::from(a.distance);
    match a.style {
        AttackStyle::Bar => {
            let (w, h) = (36.0 * k, 5.0 * k);
            let (x, y) = (cx - w / 2.0, cy + away);
            if a.track {
                ui.rounded(x - 1.0, y - 1.0, w + 2.0, h + 2.0, h / 2.0 + 1.0, track);
            }
            if part > 0.0 {
                ui.rounded(x, y, (w * part).max(h), h, h / 2.0, ink);
            }
        }
        AttackStyle::Ring => {
            let (r, thick) = (away.max(4.0) * k, 3.0 * k);
            if a.track {
                ui.ring(cx, cy, r, thick, 1.0, track);
            }
            ui.ring(cx, cy, r, thick, part, ink);
        }
        AttackStyle::Percent => {
            let text = format!("{}%", (part * 100.0) as u32);
            let (size, y) = (13.0 * k, cy + away);
            if a.track {
                ui.text_centered(Face::SemiBold, size, cx + 1.0, y + 1.0, track, &text);
            }
            ui.text_centered(Face::SemiBold, size, cx, y, ink, &text);
        }
    }
}
