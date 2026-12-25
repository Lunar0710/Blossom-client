//! What a module looks like with its settings, beside them: the HUD's widgets as the game draws
//! them, the crosshair and the attack indicator on a piece of world, a figure being hit.
use super::{Area, GOLD, INK, ModuleMenu, RADIUS, WHITE, active, crosshair, icon, icon_of, mix};
use crate::attack_indicator;
use crate::lang;
use crate::pvp::{Colour, Opt, Pvp, ViewTime, ViewWeather};
use crate::pvp_hud::{self, Key};
use crate::text::Text;
use crate::ui_theme::{Face, Ui};
use horizon_client_render::menu_style::hud_colour;

/// The colours of the piece of world behind a preview: the sky from its top to the horizon, and
/// how bright the ground is.
#[derive(Clone, Copy)]
pub(super) struct Sky {
    top: u32,
    low: u32,
    light: f32,
}
impl Sky {
    pub const DAY: Sky = Sky {
        top: 0x0078_A7FF,
        low: 0x00C0_D8FF,
        light: 1.0,
    };
    fn of(time: Option<ViewTime>) -> Sky {
        let sky = |top, low, light| Sky { top, low, light };
        match time {
            Some(ViewTime::Morning) => sky(0x0068_8FD8, 0x00FF_C98A, 0.8),
            Some(ViewTime::Sunset) => sky(0x0045_4A86, 0x00FF_8A48, 0.6),
            Some(ViewTime::Midnight) => sky(0x0005_0714, 0x0014_1A34, 0.22),
            _ => Self::DAY,
        }
    }
    fn dark(self, by: f32) -> Sky {
        Sky {
            top: mix(self.top, 0x001C_2028, by),
            low: mix(self.low, 0x003C_424C, by),
            light: self.light * (1.0 - by * 0.5),
        }
    }
}
/// A sky over grass.
pub(super) fn scene(ui: &mut Ui, a: Area, sky: Sky) {
    let horizon = (a.h * 0.6).round();
    let lit = |c: u32| hud_colour(mix(0, c, sky.light), 255);
    ui.fade([a.x, a.y, a.w, horizon], false, hud_colour(sky.top, 255), hud_colour(sky.low, 255));
    let (y, h) = (a.y + horizon, a.h - horizon);
    ui.fade([a.x, y, a.w, h], false, lit(0x006F_A84A), lit(0x003F_6B2B));
    ui.border(a.x, a.y, a.w, a.h, 0.0, hud_colour(GOLD, 0x50));
}

/// One line of a widget: its text, its colour (`None`: the widgets'), a grey line under it and
/// the icon before it.
struct Sample {
    text: String,
    colour: Option<u32>,
    detail: Option<String>,
    icon: Option<(&'static str, u32)>,
}
impl Sample {
    fn plain(text: String) -> Self {
        Self {
            text,
            colour: None,
            detail: None,
            icon: None,
        }
    }
}
/// What a HUD module shows, with sample values; `None` for anything else.
fn samples(module: Opt, p: &Pvp, clock: f32) -> Option<Vec<Sample>> {
    let hud = &p.hud;
    let one = |key: &str, args: &[&dyn std::fmt::Display]| Some(vec![Sample::plain(lang::tr(key, args))]);
    match module {
        Opt::HudFps => one("horizon.pvp.hud.fps", &[&(720 + (clock * 2.0) as u32 % 7)]),
        Opt::HudCps if hud.cps_right => one("horizon.pvp.hud.cps", &[&11, &4]),
        Opt::HudCps => one("horizon.pvp.hud.cps_left", &[&11]),
        Opt::HudPing => one("horizon.pvp.hud.ping", &[&24]),
        Opt::HudCombo => one("horizon.pvp.hud.combo", &[&(1 + (clock / 0.7) as u32 % 6)]),
        Opt::HudReach => one("horizon.pvp.hud.reach", &[&"2.94"]),
        Opt::HudSpeed => one("horizon.pvp.hud.speed", &[&"5.6"]),
        Opt::HudServer => Some(vec![Sample::plain("play.example.net".to_owned())]),
        Opt::HudCoords => {
            let north = lang::get_or("horizon.pvp.hud.direction.north", "North");
            Some(vec![
                Sample::plain(lang::tr("horizon.pvp.hud.coords", &[&128, &64, &-32])),
                Sample::plain(lang::tr("horizon.pvp.hud.facing", &[&north])),
            ])
        }
        Opt::HudClock => {
            use chrono::Timelike;
            let t = chrono::Local::now();
            let seconds = hud.clock_seconds.then(|| t.second() as u8);
            let text = pvp_hud::clock(t.hour() as u8, t.minute() as u8, seconds, hud.clock_half);
            Some(vec![Sample::plain(text)])
        }
        Opt::HudHeld => {
            let mut line = Sample::plain("192".to_owned());
            line.icon = Some(("box", 0x00C8_9A5A));
            Some(vec![line])
        }
        Opt::HudArmour => {
            let mode = if hud.armour_percent {
                pvp_hud::Durability::Percent
            } else {
                pvp_hud::Durability::Number
            };
            let pieces = [(40, 363), (90, 528), (300, 495), (400, 429)];
            let line = |(damage, max)| {
                let text = pvp_hud::durability(damage, max, mode).unwrap_or_default();
                Sample {
                    text,
                    colour: Some(pvp_hud::durability_colour(damage, max)),
                    detail: None,
                    icon: Some(("shield", 0x0066_E0D8)),
                }
            };
            Some(pieces.into_iter().map(line).collect())
        }
        Opt::HudEffects => {
            let left = 90 - clock as u32 % 90;
            let line = |id: &str, english: &str, level: &str, colour| Sample {
                text: format!("{}{level}", lang::get_or(&format!("effect.minecraft.{id}"), english)),
                colour: None,
                detail: Some(format!("{}:{:02}", left / 60, left % 60)),
                icon: Some(("sparkles", colour)),
            };
            Some(vec![
                line("speed", "Speed", " II", 0x0033_EBFF),
                line("strength", "Strength", "", 0x00FF_C700),
            ])
        }
        _ => None,
    }
}

/// The widget centred on `(cx, cy)`, in the game's own size and font.
fn widget(ui: &mut Ui, p: &Pvp, lines: &[Sample], (cx, cy): (f32, f32)) {
    let (atlas, k) = (ui.atlas, ui.dp_per_gui());
    let hud = &p.hud;
    let icons = lines.iter().any(|l| l.icon.is_some());
    let text_x = pvp_hud::PAD + if icons { 18.0 } else { 0.0 };
    let line_h = |l: &Sample| match (l.detail.is_some(), icons) {
        (true, _) => 20.0,
        (_, true) => 18.0,
        _ => 10.0,
    };
    let wide = |s: &str| crate::hud::HudBatch::text_width(atlas, s);
    let w = lines
        .iter()
        .map(|l| wide(&l.text).max(l.detail.as_deref().map_or(0.0, wide)))
        .fold(0.0, f32::max)
        + text_x
        + pvp_hud::PAD;
    let h = lines.iter().map(line_h).sum::<f32>() + 2.0 * pvp_hud::PAD - 2.0;
    let (x, y) = ((cx / k - w / 2.0).round(), (cy / k - h / 2.0).round());
    let argb = |c: u32| hud_colour(c, (c >> 24) as u8);
    if hud.background {
        ui.batch.fill(atlas, x, y, w, h, argb(hud.background_argb()));
    }
    let mut top = y + pvp_hud::PAD;
    for l in lines {
        let inner = line_h(l) - 2.0;
        if let Some((name, colour)) = l.icon {
            let at = (x + pvp_hud::PAD, top + (inner - 14.0) / 2.0);
            ui.icon(icon(name), at.0 * k, at.1 * k, 14.0 * k, hud_colour(colour, 255));
        }
        let text_h = if l.detail.is_some() { 18.0 } else { 8.0 };
        let ty = top + (inner - text_h) / 2.0;
        let colour = argb(l.colour.unwrap_or_else(|| hud.text_argb()));
        let text = Text::literal(l.text.clone());
        ui.batch.text_styled(atlas, &text, x + text_x, ty, colour, hud.shadow);
        if let Some(detail) = &l.detail {
            let grey = argb(0xFF7F_7F7F);
            let detail = Text::literal(detail.clone());
            ui.batch.text_styled(atlas, &detail, x + text_x, ty + 10.0, grey, hud.shadow);
        }
        top += line_h(l);
    }
}
/// The keystrokes, pressed one after the other.
fn keys(ui: &mut Ui, p: &Pvp, (cx, cy): (f32, f32), clock: f32) {
    let (atlas, k) = (ui.atlas, ui.dp_per_gui());
    let hud = &p.hud;
    let (w, h) = pvp_hud::keys_size();
    let (x, y) = ((cx / k - w / 2.0).round(), (cy / k - h / 2.0).round());
    let argb = |c: u32| hud_colour(c, (c >> 24) as u8);
    let now = (clock * 2.5) as usize % Key::ALL.len();
    for (i, key) in Key::ALL.into_iter().enumerate() {
        let (kx, ky, kw, kh) = pvp_hud::key_rect(key);
        let (kx, ky) = (x + kx, y + ky);
        let held = i == now;
        if held {
            let colour = argb(hud.keys_colour.with_opacity(70));
            ui.batch.fill(atlas, kx, ky, kw, kh, colour);
        } else if hud.background {
            ui.batch.fill(atlas, kx, ky, kw, kh, argb(hud.background_argb()));
        }
        let colour = argb(if held { hud.keys_colour.ink() } else { hud.text_argb() });
        let (label, clicks) = match key {
            Key::Forward => ("W", None),
            Key::Left => ("A", None),
            Key::Back => ("S", None),
            Key::Right => ("D", None),
            Key::Attack => ("LMB", Some(11)),
            Key::Use => ("RMB", Some(4)),
            Key::Jump => ("", None),
        };
        if label.is_empty() {
            ui.batch.fill(atlas, kx + kw / 2.0 - 10.0, ky + kh / 2.0, 20.0, 1.0, colour);
            continue;
        }
        let clicks = clicks.filter(|_| hud.keys_clicks);
        let centre = |s: &str| kx + (kw - crate::hud::HudBatch::text_width(atlas, s)) / 2.0;
        let top = if clicks.is_some() { ky + 2.0 } else { ky + (kh - 8.0) / 2.0 };
        let text = Text::literal(label.to_owned());
        ui.batch.text_styled(atlas, &text, centre(label), top, colour, hud.shadow && !held);
        if let Some(n) = clicks {
            let line = lang::tr("horizon.pvp.hud.keys.cps", &[&n]);
            let from = ui.batch.vertices.len();
            let at = centre(&line);
            ui.batch.text_styled(atlas, &Text::literal(line), at, ky + kh - 6.0, colour, false);
            ui.batch.scale_since(from, kx + kw / 2.0, ky + kh - 6.0, 0.5, 0.5);
        }
    }
}
/// A figure that is hit every second, for as long as the game flashes one.
fn figure(ui: &mut Ui, p: &Pvp, (cx, cy): (f32, f32), clock: f32) {
    let h = p.hit;
    let colour = if h.rainbow { Colour::rainbow() } else { h.colour };
    let hurt = clock % 1.2 < 0.5;
    let cover = if hurt { f32::from(h.opacity) / 100.0 } else { 0.0 };
    let mut part = |x: f32, y: f32, w: f32, h: f32, base: u32| {
        let tint = hud_colour(colour.argb(), 255);
        let c = mix(hud_colour(base, 255), tint, cover);
        ui.rounded(cx + x, cy + y, w, h, 0.0, c);
    };
    part(-18.0, -78.0, 36.0, 36.0, 0x00E0_B090);
    part(-18.0, -78.0, 36.0, 11.0, 0x005A_3A28);
    part(-12.0, -61.0, 8.0, 4.0, 0x00F4_F4F4);
    part(4.0, -61.0, 8.0, 4.0, 0x00F4_F4F4);
    part(-8.0, -61.0, 4.0, 4.0, 0x0035_2A45);
    part(4.0, -61.0, 4.0, 4.0, 0x0035_2A45);
    part(-18.0, -42.0, 36.0, 55.0, 0x00D9_9A28);
    part(-36.0, -42.0, 18.0, 18.0, 0x00D9_9A28);
    part(18.0, -42.0, 18.0, 18.0, 0x00D9_9A28);
    part(-36.0, -24.0, 18.0, 37.0, 0x00E0_B090);
    part(18.0, -24.0, 18.0, 37.0, 0x00E0_B090);
    part(-18.0, 13.0, 18.0, 55.0, 0x003C_3A48);
    part(0.0, 13.0, 18.0, 55.0, 0x0034_3240);
}
fn outline(ui: &mut Ui, p: &Pvp, (cx, cy): (f32, f32)) {
    let mut o = p.outline;
    o.custom = true;
    if o.rainbow {
        o.colour = Colour::rainbow();
    }
    let (x, y, side) = (cx - 45.0, cy - 45.0, 90.0);
    let (light, dark) = (hud_colour(0x008F_8A93, 255), hud_colour(0x0066_616B, 255));
    ui.fade([x, y, side, side], false, light, dark);
    if let Some(fill) = o.fill() {
        ui.rounded(x, y, side, side, 0.0, hud_colour(fill, (fill >> 24) as u8));
    }
    if let Some((line, thick)) = o.stroke() {
        let ink = hud_colour(line, (line >> 24) as u8);
        let t = thick.max(1.0);
        ui.rounded(x - t / 2.0, y - t / 2.0, side + t, t, 0.0, ink);
        ui.rounded(x - t / 2.0, y + side - t / 2.0, side + t, t, 0.0, ink);
        ui.rounded(x - t / 2.0, y + t / 2.0, t, side - t, 0.0, ink);
        ui.rounded(x + side - t / 2.0, y + t / 2.0, t, side - t, 0.0, ink);
    }
}
/// The view while burning, with a shield and an enchanted sword: what the Overlays module changes.
fn overlays(ui: &mut Ui, p: &Pvp, a: Area, clock: f32) {
    let t = p.tweaks;
    let part = |on: u8, off: u8| if t.overlays { f32::from(on) / 100.0 } else { f32::from(off) / 100.0 };
    let from = ui.batch.vertices.len();
    // The enchanted sword's shimmer passes over it.
    let glint = t.glint.filter(|_| t.overlays).map_or(0x0080_40CC, Colour::argb);
    let shine = 0.35 + 0.35 * (clock * 2.0).sin();
    let steel = mix(hud_colour(0x00D8_E4E8, 255), hud_colour(glint, 255), shine);
    ui.icon(icon("swords"), a.x + a.w - 78.0, a.y + a.h - 92.0, 64.0, steel);
    let shield = 78.0 * part(t.shield_size, 100);
    let wood = hud_colour(0x007A_5630, 255);
    ui.icon(icon("shield"), a.x + 8.0, a.y + a.h - shield, shield, wood);
    // Two flames, as tall as vanilla's less what the setting takes.
    let down = part(t.fire_lower, 0);
    let h = a.h * 0.55;
    for (i, x) in [a.x, a.x + a.w / 2.0].into_iter().enumerate() {
        for s in 0..6_u8 {
            let s = f32::from(s);
            let flicker = 0.75 + 0.25 * (clock * 9.0 + s * 1.9 + i as f32 * 2.1).sin();
            let tall = h * flicker * (0.65 + 0.35 * (s * 2.4).cos().abs());
            let w = a.w / 12.0;
            let y = a.y + a.h - tall + h * down;
            let (hot, tip) = (hud_colour(0x00FF_D24A, 0xD0), hud_colour(0x00F0_6A14, 0x50));
            ui.fade([x + s * w, y, w, tall], false, tip, hot);
        }
    }
    // The pumpkin's or the portal's edge, whichever shows more.
    let edge = part(t.pumpkin, 100).max(part(t.portal, 100)).max(part(t.powder_snow, 100));
    let (clear, dark) = (hud_colour(0, 0), hud_colour(0, (0x90 as f32 * edge) as u8));
    ui.fade([a.x, a.y, a.w, 26.0], false, dark, clear);
    ui.fade([a.x, a.y, 26.0, a.h], true, dark, clear);
    ui.fade([a.x + a.w - 26.0, a.y, 26.0, a.h], true, clear, dark);
    ui.clip(from, a.x, a.y, a.w, a.h);
}

impl ModuleMenu {
    /// The module as it will look, on or off, in `a`.
    pub(super) fn preview(&mut self, ui: &mut Ui, p: &Pvp, module: Opt, a: Area) {
        ui.rounded(a.x, a.y, a.w, a.h, RADIUS, hud_colour(0x0017_140E, 255));
        ui.border(a.x, a.y, a.w, a.h, RADIUS, hud_colour(GOLD, 0x50));
        let label = lang::get_or("blossom.menu.preview", "Preview");
        ui.text(Face::Medium, 12.0, a.x + 12.0, a.y + 8.0, hud_colour(GOLD, 255), &label);
        let view = Area::new(a.x + 8.0, a.y + 30.0, a.w - 16.0, a.h - 38.0);
        let c = (view.x + view.w / 2.0, view.y + view.h / 2.0);
        let clock = self.clock;
        let rains = |w: Option<ViewWeather>| matches!(w, Some(ViewWeather::Rain | ViewWeather::Thunder));
        let mut sky = match module {
            Opt::ViewTime => Sky::of(p.tweaks.time),
            // At night, where it makes the difference.
            Opt::Fullbright | Opt::DynamicLights => Sky::of(Some(ViewTime::Midnight)),
            _ => Sky::DAY,
        };
        if module == Opt::ViewWeather && rains(p.tweaks.weather) {
            sky = sky.dark(if p.tweaks.weather == Some(ViewWeather::Thunder) { 0.95 } else { 0.7 });
        }
        if module == Opt::Fullbright && p.play.fullbright {
            sky.light = 1.0;
        }
        scene(ui, view, sky);
        match module {
            Opt::Crosshair => {
                let mut c1 = p.crosshair;
                if c1.rainbow {
                    c1.colour = Colour::rainbow();
                }
                // The game's size, and the same twice as big.
                let k = ui.dp_per_gui();
                crosshair(ui, &c1, (view.x + view.w * 0.27, c.1), k);
                crosshair(ui, &c1, (view.x + view.w * 0.7, c.1), k * 2.0);
            }
            Opt::Attack => {
                // A sword's cooldown, then a moment ready.
                let k = ui.dp_per_gui();
                crosshair(ui, &p.crosshair, c, k);
                attack_indicator::draw(ui, &p.attack, (clock % 1.6) / 0.9, c);
            }
            Opt::Outline => outline(ui, p, c),
            Opt::Hit => figure(ui, p, (c.0, c.1 + 6.0), clock),
            Opt::HudKeys => keys(ui, p, c, clock),
            Opt::Overlays => overlays(ui, p, view, clock),
            Opt::ViewWeather if rains(p.tweaks.weather) => {
                let from = ui.batch.vertices.len();
                for i in 0..34_u32 {
                    let x = view.x + (i * 61 % 200) as f32 / 200.0 * view.w;
                    let fall = (clock * 1.6 + (i * 37 % 100) as f32 / 100.0).fract();
                    let drop = hud_colour(0x008A_A8E8, 0xB0);
                    ui.rounded(x, view.y + fall * view.h - 14.0, 1.0, 14.0, 0.0, drop);
                }
                ui.clip(from, view.x, view.y, view.w, view.h);
            }
            Opt::ViewTime | Opt::ViewWeather | Opt::Fullbright => {}
            module => {
                if let Some(lines) = samples(module, p, clock) {
                    widget(ui, p, &lines, c);
                } else {
                    let on = active(module, p);
                    let side = 44.0;
                    let r = Area::new(c.0 - 38.0, c.1 - 50.0, 76.0, 76.0);
                    ui.rounded(r.x, r.y, r.w, r.h, 18.0, hud_colour(0x0012_100B, 0xD0));
                    ui.border(r.x, r.y, r.w, r.h, 18.0, hud_colour(GOLD, if on { 0xFF } else { 0x40 }));
                    let ink = hud_colour(if on { GOLD } else { super::ASH }, 255);
                    let at = (c.0 - side / 2.0, r.y + (r.h - side) / 2.0);
                    ui.icon(icon_of(module), at.0, at.1, side, ink);
                    let (key, english) = if on {
                        ("blossom.menu.on", "Active")
                    } else {
                        ("blossom.menu.off", "Off")
                    };
                    let text = lang::get_or(key, english);
                    let w = ui.measure(Face::SemiBold, 13.0, &text) + 22.0;
                    ui.rounded(c.0 - w / 2.0, r.y + r.h + 8.0, w, 24.0, 12.0, hud_colour(0x0012_100B, 0xD0));
                    let white = hud_colour(if on { INK } else { WHITE }, 255);
                    ui.text_centered(Face::SemiBold, 13.0, c.0, r.y + r.h + 11.0, white, &text);
                }
            }
        }
    }
}
