//! Blossom's module menu (right shift): a tile per module of the PvP & HUD options with its
//! switch across the bottom, tabs above, and a page with a module's settings. The game owns
//! the options; the menu draws them and says what a click did.
use crate::lang;
use crate::attack_indicator;
use crate::pvp::{self, Colour, Opt, Pvp};
use crate::ui_theme::{Face, Ui};
use horizon_client_render::menu_style::hud_colour;
use std::time::Instant;

/// The icon masks, 64x64 alpha each, in the order of [`ICONS`].
pub(crate) static ICON_MASKS: &[u8] = include_bytes!("module_menu/icons.bin");
pub(crate) const ICON_SIDE: usize = 64;
const ICONS: [&str; 29] = [
    "arrow_left",
    "x",
    "settings",
    "move",
    "crosshair",
    "box",
    "heart",
    "shield",
    "sparkles",
    "layers",
    "globe",
    "map_pin",
    "swords",
    "bar_chart_3",
    "chevrons_right",
    "keyboard",
    "clock",
    "zoom_in",
    "compass",
    "star",
    "petal",
    "lightbulb",
    "eye",
    "user",
    "sun",
    "image",
    "message_square",
    "search",
    "volume_2",
];
fn icon(name: &str) -> usize {
    ICONS.iter().position(|n| *n == name).unwrap_or(0)
}

const PINK: u32 = 0x00FF_4FAB;
const WHITE: u32 = 0x00FF_FFFF;
const GREEN: u32 = 0x001F_C95B;
const RED: u32 = 0x00E5_333F;
const INK: u32 = 0x00F4_F3F5;
const ASH: u32 = 0x00A3_A1A8;

const PAD: f32 = 20.0;
const HEADER: f32 = 104.0;
const TILE_W: f32 = 200.0;
const TILE_H: f32 = 92.0;
const BAR_H: f32 = 26.0;
const GAP: f32 = 10.0;
const ROW_H: f32 = 44.0;
const RADIUS: f32 = 12.0;
/// The colour picker under an open colour's row.
const PICKER_H: f32 = 166.0;
const SQUARE: (f32, f32) = (236.0, 116.0);
const SWATCH: f32 = 26.0;
const PREVIEW: (f32, f32) = (220.0, 210.0);

/// `a` on its way to `b`, channel by channel.
fn mix(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let (a, b) = (a.to_le_bytes(), b.to_le_bytes());
    u32::from_le_bytes(std::array::from_fn(|i| {
        (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t).round() as u8
    }))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    All,
    Hud,
    Fight,
    View,
    Chat,
    Active,
}
impl Tab {
    const ALL: [Tab; 6] = [
        Tab::All,
        Tab::Hud,
        Tab::Fight,
        Tab::View,
        Tab::Chat,
        Tab::Active,
    ];
    fn label(self) -> String {
        match self {
            Tab::All => lang::get_or("blossom.menu.all", "All"),
            Tab::Hud => lang::get_or("blossom.menu.hud", "HUD"),
            Tab::Fight => lang::get_or("blossom.menu.fight", "Combat"),
            Tab::View => lang::get_or("blossom.menu.view", "View"),
            Tab::Chat => lang::get_or("blossom.menu.chat", "Chat"),
            Tab::Active => lang::get_or("blossom.menu.active", "Active"),
        }
    }
    /// The tab a section of the options page belongs to.
    fn of(header: &str) -> Tab {
        match header.rsplit('.').next() {
            Some("hud") => Tab::Hud,
            Some("crosshair" | "attack" | "hit" | "combat") => Tab::Fight,
            Some("chat") => Tab::Chat,
            _ => Tab::View,
        }
    }
}

/// The options every widget shares: a page of their own instead of tiles.
const STYLE: [Opt; 4] = [
    Opt::HudTextColour,
    Opt::HudShadow,
    Opt::HudBackground,
    Opt::HudOpacity,
];
/// The module an option is a setting of.
fn owner(opt: Opt) -> Option<Opt> {
    match opt {
        Opt::CombatIndicator | Opt::CombatSounds => Some(Opt::CombatFeel),
        _ => opt.parent(),
    }
}
/// Every module, with its tab.
fn modules() -> Vec<(Tab, Opt)> {
    let mut tab = Tab::View;
    let mut out = Vec::new();
    for row in pvp::rows() {
        match row {
            Err(header) => tab = Tab::of(header),
            // The key is bound on the options page, which can listen for one.
            Ok(opt) if STYLE.contains(&opt) || opt == Opt::HudEditorKey => {}
            Ok(opt) if owner(opt).is_none() => out.push((tab, opt)),
            Ok(_) => {}
        }
    }
    out
}
fn settings_of(module: Opt) -> Vec<Opt> {
    let all = Opt::ALL.iter().copied();
    all.filter(|o| owner(*o) == Some(module)).collect()
}
/// Whether a module does something: its switch, or a value that isn't the default.
fn active(opt: Opt, p: &Pvp) -> bool {
    opt.switch(p)
        .unwrap_or_else(|| opt.value(p) != opt.value(&Pvp::default()))
}
fn caption(opt: Opt) -> String {
    lang::get_or(opt.caption_key(), opt.caption())
}
fn state(opt: Opt, p: &Pvp) -> String {
    match opt.switch(p) {
        Some(true) => lang::get_or("options.on", "ON"),
        Some(false) => lang::get_or("options.off", "OFF"),
        None => opt.value(p).unwrap_or_default(),
    }
}
fn icon_of(opt: Opt) -> usize {
    icon(match opt {
        Opt::Crosshair => "crosshair",
        Opt::Outline | Opt::HudHeld => "box",
        Opt::Hit | Opt::TotemSize => "heart",
        Opt::HudArmour | Opt::ShieldSize => "shield",
        Opt::HudEffects => "sparkles",
        Opt::HudPing => "globe",
        Opt::HudServer | Opt::ChatCompact | Opt::ChatCopy => "layers",
        Opt::HudCoords => "map_pin",
        Opt::Attack | Opt::HudCombo | Opt::CombatFeel | Opt::CombatRules => "swords",
        Opt::HudFps => "bar_chart_3",
        Opt::HudCps => "chevrons_right",
        Opt::HudKeys => "keyboard",
        Opt::HudClock | Opt::ChatTimestamps => "clock",
        Opt::HudReach => "zoom_in",
        Opt::HudSpeed => "compass",
        Opt::NumericEnchants => "star",
        Opt::GlintColour => "petal",
        Opt::FireLower => "lightbulb",
        Opt::ClearWater | Opt::ClearLava => "eye",
        Opt::SneakSnap => "move",
        Opt::LegacyCrouchPose => "user",
        Opt::ViewTime => "sun",
        Opt::ViewWeather => "image",
        Opt::ChatSearch => "search",
        _ => "settings",
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Page {
    Tiles,
    Module(Opt),
    Style,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hit {
    Tab(Tab),
    /// A switch or value: left forward, right back.
    Change(Opt),
    Tile(Opt),
    Style,
    /// A slider and its track.
    Slide(Opt, Area),
    /// Opens or shuts a colour's picker.
    Pick(Opt),
    /// The picker's saturation and brightness square, and its hue strip.
    Square(Opt, Area),
    Hue(Opt, Area),
    Preset(Opt, Option<Colour>),
    Reset,
    Back,
    MoveHud,
    Close,
}
/// What a click did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Nothing,
    /// Another page or tab.
    Turned,
    /// An option changed.
    Changed,
    /// To the editor that moves the widgets.
    MoveHud,
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Area {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}
impl Area {
    fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    fn has(self, (x, y): (f32, f32)) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
    fn within(self, o: Area) -> Area {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        let right = (self.x + self.w).min(o.x + o.w);
        let bottom = (self.y + self.h).min(o.y + o.h);
        Area::new(x, y, (right - x).max(0.0), (bottom - y).max(0.0))
    }
}

pub struct ModuleMenu {
    tab: Tab,
    page: Page,
    scroll: f32,
    scroll_to: f32,
    /// How far the content reaches past its box.
    overflow: f32,
    /// Each option's hover and switch on their way, 0 to 1.
    anim: Vec<[f32; 2]>,
    /// The selected tab's plate, x and width.
    plate: Option<(f32, f32)>,
    last: Option<Instant>,
    /// Last frame's buttons, the topmost last, and the dp in a GUI pixel then.
    hits: Vec<(Area, Hit)>,
    dp: f32,
    /// The slider or picker the mouse holds.
    held: Option<Hit>,
    /// The colour whose picker is open, and its hue, saturation and brightness: grey has no
    /// hue of its own to read back.
    open: Option<Opt>,
    hsv: [f32; 3],
    /// The setting under the cursor: the page explains it.
    about: Option<Opt>,
    /// Seconds the menu has been open, for the previews.
    clock: f32,
}
impl Default for ModuleMenu {
    fn default() -> Self {
        Self {
            tab: Tab::All,
            page: Page::Tiles,
            scroll: 0.0,
            scroll_to: 0.0,
            overflow: 0.0,
            anim: vec![[0.0; 2]; Opt::ALL.len()],
            plate: None,
            last: None,
            hits: Vec::new(),
            dp: 1.0,
            held: None,
            open: None,
            hsv: [0.0; 3],
            about: None,
            clock: 0.0,
        }
    }
}
impl ModuleMenu {
    fn turn(&mut self, page: Page) {
        self.page = page;
        self.scroll = 0.0;
        self.scroll_to = 0.0;
        self.open = None;
        self.about = None;
        self.held = None;
        self.hits.clear();
    }
    /// From a module's settings to the tiles; false: there already.
    pub fn back(&mut self) -> bool {
        let open = self.page != Page::Tiles;
        if open {
            self.turn(Page::Tiles);
        }
        open
    }
    pub fn scroll(&mut self, amount: f32) {
        self.scroll_to = (self.scroll_to - amount * 60.0).clamp(0.0, self.overflow);
    }
    /// A click at `at` in GUI pixels.
    pub fn press(&mut self, at: (f32, f32), right: bool, p: &mut Pvp) -> Outcome {
        let at = (at.0 * self.dp, at.1 * self.dp);
        let Some(&(_, hit)) = self.hits.iter().rev().find(|(a, _)| a.has(at)) else {
            return Outcome::Nothing;
        };
        match hit {
            Hit::Change(opt) => {
                opt.cycle(p, right);
                return Outcome::Changed;
            }
            // The right button puts a slider or colour back.
            Hit::Slide(opt, _) | Hit::Pick(opt) if right => {
                opt.reset(p);
                self.read(p);
                return Outcome::Changed;
            }
            Hit::Tile(opt) => self.turn(Page::Module(opt)),
            _ if right => return Outcome::Nothing,
            Hit::Tab(tab) => {
                self.tab = tab;
                self.turn(Page::Tiles);
            }
            Hit::Slide(..) | Hit::Square(..) | Hit::Hue(..) => {
                self.held = Some(hit);
                self.pull(at, p);
                return Outcome::Changed;
            }
            Hit::Pick(opt) => {
                self.open = (self.open != Some(opt)).then_some(opt);
                self.read(p);
            }
            Hit::Preset(opt, colour) => {
                opt.set_colour(p, colour);
                self.read(p);
                return Outcome::Changed;
            }
            Hit::Reset => {
                match self.page {
                    Page::Module(module) => {
                        for opt in settings_of(module) {
                            opt.reset(p);
                        }
                    }
                    _ => STYLE.iter().for_each(|opt| opt.reset(p)),
                }
                self.read(p);
                return Outcome::Changed;
            }
            Hit::Style => self.turn(Page::Style),
            Hit::Back => self.turn(Page::Tiles),
            Hit::MoveHud => return Outcome::MoveHud,
            Hit::Close => return Outcome::Close,
        }
        Outcome::Turned
    }

    /// The open picker's hue, saturation and brightness, from the option.
    fn read(&mut self, p: &Pvp) {
        if let Some(colour) = self.open.and_then(|o| o.colour(p)) {
            self.hsv = hsv(colour.argb(), self.hsv[0]);
        }
    }
    /// Takes the held slider or picker to `at` (dp).
    fn pull(&mut self, at: (f32, f32), p: &mut Pvp) {
        let part = |a: Area| {
            let x = ((at.0 - a.x) / a.w).clamp(0.0, 1.0);
            (x, ((at.1 - a.y) / a.h).clamp(0.0, 1.0))
        };
        let opt = match self.held {
            Some(Hit::Slide(opt, a)) => return opt.slide(p, part(a).0),
            Some(Hit::Square(opt, a)) => {
                let (x, y) = part(a);
                (self.hsv[1], self.hsv[2]) = (x, 1.0 - y);
                opt
            }
            Some(Hit::Hue(opt, a)) => {
                // Not quite 1: that is red again, at the strip's other end.
                self.hsv[0] = part(a).0.min(0.999);
                opt
            }
            _ => return,
        };
        opt.set_colour(p, Some(Colour::Rgb(rgb(self.hsv))));
    }
    /// The mouse moved to `at` in GUI pixels.
    pub fn drag(&mut self, at: (f32, f32), p: &mut Pvp) {
        self.pull((at.0 * self.dp, at.1 * self.dp), p);
    }
    /// The button is up; true: a slider or picker was held, so the options need saving.
    pub fn release(&mut self) -> bool {
        self.held.take().is_some()
    }

    pub fn draw(&mut self, ui: &mut Ui, p: &Pvp) {
        let now = Instant::now();
        let dt = self
            .last
            .replace(now)
            .map_or(1.0, |t| (now - t).as_secs_f32().min(0.1));
        self.clock += dt;
        self.scroll_to = self.scroll_to.clamp(0.0, self.overflow);
        self.scroll += (self.scroll_to - self.scroll) * (dt * 16.0).min(1.0);
        self.dp = ui.dp_per_gui();
        self.hits.clear();

        let (w, h) = ((ui.w - 60.0).min(920.0), (ui.h - 50.0).min(600.0));
        let panel = Area::new((ui.w - w) / 2.0, (ui.h - h) / 2.0, w, h);
        ui.glass(panel.x, panel.y, w, h, 18.0, 8.0);
        ui.rounded(panel.x, panel.y, w, h, 18.0, hud_colour(0x0008_0809, 0xC4));
        ui.border(panel.x, panel.y, w, h, 18.0, hud_colour(WHITE, 0x24));

        let close = Area::new(panel.x + w - PAD - 30.0, panel.y + 16.0, 30.0, 30.0);
        self.round_button(ui, close, "x", Hit::Close);
        match self.page {
            Page::Tiles => self.draw_tiles(ui, p, panel, close, dt),
            Page::Module(opt) => {
                self.draw_page(ui, p, panel, close, dt, Some(opt), settings_of(opt))
            }
            Page::Style => self.draw_page(ui, p, panel, close, dt, None, STYLE.to_vec()),
        }
    }

    fn round_button(&mut self, ui: &mut Ui, a: Area, name: &str, hit: Hit) {
        let hover = a.has(ui.cursor);
        let r = a.h / 2.0;
        let fill = hud_colour(WHITE, if hover { 0x24 } else { 0x0D });
        ui.rounded(a.x, a.y, a.w, a.h, r, fill);
        let edge = hud_colour(WHITE, if hover { 0x40 } else { 0x18 });
        ui.border(a.x, a.y, a.w, a.h, r, edge);
        let ink = hud_colour(if hover { INK } else { ASH }, 255);
        let side = a.h * 0.5;
        ui.icon(icon(name), a.x + (a.w - side) / 2.0, a.y + (a.h - side) / 2.0, side, ink);
        self.hits.push((a, hit));
    }
    /// A pill with an icon and a label, its right edge at `right`; returns its left edge.
    fn pill(&mut self, ui: &mut Ui, right: f32, y: f32, name: &str, label: &str, hit: Hit) -> f32 {
        let lead = if name.is_empty() { 14.0 } else { 33.0 };
        let w = ui.measure(Face::Medium, 13.0, label) + lead + 13.0;
        let a = Area::new(right - w, y, w, 30.0);
        let hover = a.has(ui.cursor);
        let fill = hud_colour(PINK, if hover { 0x4D } else { 0x20 });
        ui.rounded(a.x, a.y, a.w, a.h, 15.0, fill);
        let edge = hud_colour(PINK, if hover { 0xFF } else { 0x66 });
        ui.border(a.x, a.y, a.w, a.h, 15.0, edge);
        let ink = hud_colour(INK, 255);
        if !name.is_empty() {
            ui.icon(icon(name), a.x + 13.0, a.y + 8.0, 14.0, ink);
        }
        ui.text_line(Face::Medium, 13.0, 30.0, a.x + lead, a.y, ink, label);
        self.hits.push((a, hit));
        a.x
    }

    fn draw_tiles(&mut self, ui: &mut Ui, p: &Pvp, panel: Area, close: Area, dt: f32) {
        let all = modules();
        let shown = |tab: Tab| -> Vec<Opt> {
            all.iter()
                .filter(|(t, o)| match tab {
                    Tab::All => true,
                    Tab::Active => active(*o, p),
                    _ => *t == tab,
                })
                .map(|(_, o)| *o)
                .collect()
        };
        let (x, y) = (panel.x + PAD, panel.y);
        let ink = hud_colour(INK, 255);
        let title = match self.tab {
            Tab::All => lang::get_or("blossom.menu.title", "All modules"),
            tab => tab.label(),
        };
        ui.text(Face::SemiBold, 21.0, x, y + 15.0, ink, &title);
        let move_hud = lang::get_or("blossom.menu.move", "Move HUD");
        let style = lang::get_or("blossom.menu.style", "HUD style");
        let left = self.pill(ui, close.x - 10.0, close.y, "move", &move_hud, Hit::MoveHud);
        self.pill(ui, left - 8.0, close.y, "settings", &style, Hit::Style);

        // The tabs, each with how many modules it holds; the plate slides to the selected one.
        let labels: Vec<(Tab, String, String)> = Tab::ALL
            .iter()
            .map(|t| (*t, t.label(), shown(*t).len().to_string()))
            .collect();
        let mut places = Vec::new();
        let mut tx = x;
        for (tab, label, count) in &labels {
            let lw = ui.measure(Face::Medium, 13.0, label);
            let cw = ui.measure(Face::Regular, 12.0, count);
            places.push((*tab, Area::new(tx, y + 58.0, lw + cw + 31.0, 30.0), lw));
            tx += lw + cw + 35.0;
        }
        if let Some((_, a, _)) = places.iter().find(|(t, ..)| *t == self.tab) {
            let (px, pw) = self.plate.unwrap_or((a.x - panel.x, a.w));
            let t = (dt * 18.0).min(1.0);
            let plate = (px + (a.x - panel.x - px) * t, pw + (a.w - pw) * t);
            self.plate = Some(plate);
            let px = panel.x + plate.0;
            ui.rounded(px, a.y, plate.1, a.h, 15.0, hud_colour(PINK, 0x4D));
            ui.border(px, a.y, plate.1, a.h, 15.0, hud_colour(PINK, 0xFF));
        }
        for ((tab, a, lw), (_, label, count)) in places.into_iter().zip(&labels) {
            let (on, hover) = (tab == self.tab, a.has(ui.cursor));
            if hover && !on {
                ui.rounded(a.x, a.y, a.w, a.h, 15.0, hud_colour(WHITE, 0x12));
            }
            let c = hud_colour(if on || hover { INK } else { 0x00CF_C6CB }, 255);
            ui.text_line(Face::Medium, 13.0, a.h, a.x + 13.0, a.y, c, label);
            let c = hud_colour(if on { INK } else { ASH }, 0xB0);
            ui.text_line(Face::Regular, 12.0, a.h, a.x + 18.0 + lw, a.y, c, count);
            self.hits.push((a, Hit::Tab(tab)));
        }

        let clip = Area::new(panel.x, y + HEADER, panel.w, panel.h - HEADER - 1.0);
        let start = ui.batch.vertices.len();
        let opts = shown(self.tab);
        if opts.is_empty() {
            let none = lang::get_or("blossom.menu.none", "No module is on yet.");
            let c = hud_colour(ASH, 255);
            ui.text(Face::Regular, 14.0, x, clip.y + 8.0, c, &none);
        }
        let inner = panel.w - 2.0 * PAD;
        let columns = ((inner + GAP) / (TILE_W + GAP)).floor().max(1.0);
        let tw = (inner - (columns - 1.0) * GAP) / columns;
        let columns = columns as usize;
        for (i, opt) in opts.iter().enumerate() {
            let tx = x + (i % columns) as f32 * (tw + GAP);
            let ty = clip.y + (i / columns) as f32 * (TILE_H + GAP) - self.scroll;
            self.tile(ui, p, *opt, Area::new(tx, ty, tw, TILE_H), clip, dt);
        }
        ui.clip(start, clip.x, clip.y, clip.w, clip.h);
        let height = opts.len().div_ceil(columns) as f32 * (TILE_H + GAP) - GAP + PAD;
        self.scrollbar(ui, clip, height);
    }

    fn tile(&mut self, ui: &mut Ui, p: &Pvp, opt: Opt, a: Area, clip: Area, dt: f32) {
        let seen = a.within(clip);
        if seen.h <= 0.0 {
            return;
        }
        let bar = Area::new(a.x, a.y + a.h - BAR_H, a.w, BAR_H);
        let has_settings = !settings_of(opt).is_empty();
        let hovered = seen.has(ui.cursor);
        let [hover, on] = self.ease(opt, hovered, active(opt, p), dt);
        self.hits.push((
            seen,
            if has_settings {
                Hit::Tile(opt)
            } else {
                Hit::Change(opt)
            },
        ));
        self.hits.push((bar.within(clip), Hit::Change(opt)));

        let face = mix(hud_colour(0, 0x59), hud_colour(PINK, 0x30), hover);
        ui.rounded_part(a.x, a.y, a.w, a.h - BAR_H, RADIUS, true, face);
        // A value has no "off": quiet, and pink once it isn't the default.
        let mut fill = if opt.switch(p).is_some() {
            mix(hud_colour(RED, 255), hud_colour(GREEN, 255), on)
        } else {
            mix(hud_colour(0x0033_2F34, 255), hud_colour(0x00B8_2F78, 255), on)
        };
        if hovered && bar.has(ui.cursor) {
            fill = mix(fill, hud_colour(WHITE, 255), 0.14);
        }
        ui.rounded_part(bar.x, bar.y, bar.w, bar.h, RADIUS, false, fill);
        let edge = mix(hud_colour(WHITE, 0x26), hud_colour(PINK, 0x80), on);
        let edge = mix(edge, hud_colour(0x00FF_A7D5, 255), hover);
        ui.border(a.x, a.y, a.w, a.h, RADIUS, edge);

        let plate = mix(hud_colour(0x0029_262A, 255), hud_colour(0x009E_316A, 255), on);
        ui.rounded(a.x + 12.0, a.y + 14.0, 38.0, 38.0, 10.0, plate);
        let ink = mix(
            hud_colour(ASH, 255),
            hud_colour(WHITE, 255),
            on.max(hover * 0.7),
        );
        ui.icon(icon_of(opt), a.x + 21.0, a.y + 23.0, 20.0, ink);

        let name = caption(opt);
        let room = a.w - 62.0 - if has_settings { 32.0 } else { 10.0 };
        let size = ui.fit(Face::Medium, 14.0, &name, room);
        ui.text_line(
            Face::Medium,
            size,
            a.h - BAR_H,
            a.x + 62.0,
            a.y,
            hud_colour(INK, 255),
            &name,
        );
        if has_settings {
            let gear = hud_colour(if hovered { INK } else { ASH }, if hovered { 255 } else { 0x80 });
            ui.icon(icon("settings"), a.x + a.w - 25.0, a.y + 26.0, 14.0, gear);
        }
        let text = state(opt, p);
        let size = ui.fit(Face::SemiBold, 13.0, &text, bar.w - 16.0);
        let tx = bar.x + (bar.w - ui.measure(Face::SemiBold, size, &text)) / 2.0;
        let white = hud_colour(WHITE, 255);
        ui.text_line(Face::SemiBold, size, bar.h, tx, bar.y, white, &text);
    }

    /// A module's settings (or, with no module, what the widgets share), a row each.
    #[allow(clippy::too_many_arguments)]
    fn draw_page(
        &mut self,
        ui: &mut Ui,
        p: &Pvp,
        panel: Area,
        close: Area,
        dt: f32,
        module: Option<Opt>,
        rows: Vec<Opt>,
    ) {
        let back = Area::new(panel.x + PAD, close.y, 30.0, 30.0);
        self.round_button(ui, back, "arrow_left", Hit::Back);
        let title = module.map_or_else(|| lang::get_or("blossom.menu.style", "HUD style"), caption);
        let ink = hud_colour(INK, 255);
        let x = back.x + 44.0;
        ui.text_line(Face::SemiBold, 20.0, 30.0, x, back.y, ink, &title);
        if !rows.is_empty() {
            let reset = lang::get_or("blossom.menu.reset", "Reset");
            self.pill(ui, close.x - 10.0, close.y, "", &reset, Hit::Reset);
        }
        if let Some(opt) = self.about.take().or(module) {
            let text = lang::get_or(opt.description_key(), opt.description());
            let grey = hud_colour(ASH, 255);
            let lines = wrap(ui, &text, 13.0, panel.w - 2.0 * PAD);
            for (i, line) in lines.iter().take(2).enumerate() {
                let y = panel.y + 56.0 + i as f32 * 18.0;
                ui.text(Face::Regular, 13.0, panel.x + PAD, y, grey, line);
            }
        }
        let clip = Area::new(panel.x, panel.y + HEADER, panel.w, panel.h - HEADER - 1.0);
        let start = ui.batch.vertices.len();
        let previewed = [Opt::Crosshair, Opt::Attack, Opt::Outline, Opt::Hit];
        let preview = module.filter(|m| previewed.contains(m) && panel.w >= 700.0);
        let mut w = panel.w - 2.0 * PAD;
        if preview.is_some() {
            w -= PREVIEW.0 + 14.0;
        }
        let mut height = 0.0;
        for opt in module.into_iter().chain(rows) {
            let picker = if self.open == Some(opt) { PICKER_H } else { 0.0 };
            let y = clip.y + height - self.scroll;
            let a = Area::new(panel.x + PAD, y, w, ROW_H + picker);
            self.row(ui, p, opt, a, clip, dt);
            height += a.h + 6.0;
        }
        ui.clip(start, clip.x, clip.y, clip.w, clip.h);
        if let Some(module) = preview {
            let x = panel.x + panel.w - PAD - PREVIEW.0;
            self.preview(ui, p, module, Area::new(x, clip.y, PREVIEW.0, PREVIEW.1));
        }
        self.scrollbar(ui, clip, height - 6.0 + PAD);
    }

    fn row(&mut self, ui: &mut Ui, p: &Pvp, opt: Opt, a: Area, clip: Area, dt: f32) {
        let seen = a.within(clip);
        if seen.h <= 0.0 {
            return;
        }
        let head = Area::new(a.x, a.y, a.w, ROW_H);
        let head_seen = head.within(clip);
        if self.held.is_none() && seen.has(ui.cursor) {
            self.about = Some(opt);
        }
        let [hover, on] = self.ease(opt, seen.has(ui.cursor), active(opt, p), dt);
        let face = mix(hud_colour(0, 0x59), hud_colour(PINK, 0x26), hover);
        ui.rounded(a.x, a.y, a.w, a.h, 10.0, face);
        let edge = mix(hud_colour(WHITE, 0x18), hud_colour(PINK, 0x99), hover);
        ui.border(a.x, a.y, a.w, a.h, 10.0, edge);
        let ink = hud_colour(INK, 255);
        let name = caption(opt);
        ui.text_line(Face::Medium, 14.0, ROW_H, a.x + 16.0, a.y, ink, &name);
        let right = a.x + a.w - 14.0;
        if let Some(at) = opt.slider(p) {
            // The track takes clicks a little past both its ends.
            let track = Area::new(right - 230.0, a.y, 170.0, ROW_H);
            let reach = Area::new(track.x - 10.0, a.y, track.w + 20.0, ROW_H);
            self.hits.push((reach.within(clip), Hit::Slide(opt, track)));
            let (y, kx) = (a.y + ROW_H / 2.0, track.x + track.w * at);
            ui.rounded(track.x, y - 3.0, track.w, 6.0, 3.0, hud_colour(WHITE, 0x22));
            if at > 0.0 {
                let w = (kx - track.x).max(6.0);
                ui.rounded(track.x, y - 3.0, w, 6.0, 3.0, hud_colour(PINK, 255));
            }
            let held = matches!(self.held, Some(Hit::Slide(o, _)) if o == opt);
            let r = if held { 9.0 } else { 7.0 + hover };
            ui.rounded(kx - r, y - r, 2.0 * r, 2.0 * r, r, hud_colour(WHITE, 255));
            let text = opt.value(p).unwrap_or_default();
            let tx = right - ui.measure(Face::Medium, 13.0, &text);
            ui.text_line(Face::Medium, 13.0, ROW_H, tx, a.y, ink, &text);
            return;
        }
        if opt.is_colour().is_some() {
            self.hits.push((head_seen, Hit::Pick(opt)));
            let colour = opt.colour(p);
            let text = colour.map_or_else(
                || lang::get_or("blossom.menu.off", "Off"),
                |c| c.label(),
            );
            let (x, y) = (right - 40.0, a.y + (ROW_H - 24.0) / 2.0);
            chip(ui, Area::new(x, y, 40.0, 24.0), 8.0, colour, self.open == Some(opt));
            let tx = x - 12.0 - ui.measure(Face::Medium, 13.0, &text);
            ui.text_line(Face::Medium, 13.0, ROW_H, tx, a.y, hud_colour(ASH, 255), &text);
            if self.open == Some(opt) {
                let y = a.y + ROW_H + 2.0;
                self.picker(ui, p, opt, Area::new(a.x + 16.0, y, a.w - 32.0, PICKER_H), clip);
            }
            return;
        }
        self.hits.push((head_seen, Hit::Change(opt)));
        if opt.switch(p).is_some() {
            let (w, h) = (38.0, 20.0);
            let (x, y) = (right - w, a.y + (a.h - h) / 2.0);
            let track = mix(hud_colour(0x004A_464C, 255), hud_colour(PINK, 255), on);
            ui.rounded(x, y, w, h, h / 2.0, track);
            let knob = h - 6.0;
            let kx = x + 3.0 + (w - knob - 6.0) * on;
            ui.rounded(kx, y + 3.0, knob, knob, knob / 2.0, hud_colour(WHITE, 255));
        } else {
            let text = opt.value(p).unwrap_or_default();
            let w = ui.measure(Face::Medium, 13.0, &text) + 26.0;
            let y = a.y + (a.h - 28.0) / 2.0;
            ui.rounded(right - w, y, w, 28.0, 14.0, hud_colour(WHITE, 0x12));
            ui.border(right - w, y, w, 28.0, 14.0, hud_colour(PINK, 0x66));
            ui.text_line(Face::Medium, 13.0, 28.0, right - w + 13.0, y, ink, &text);
        }
    }

    /// The saturation and brightness square over the hue strip, ready colours beside them.
    fn picker(&mut self, ui: &mut Ui, p: &Pvp, opt: Opt, a: Area, clip: Area) {
        let [hue, saturation, brightness] = self.hsv;
        let pure = hud_colour(rgb([hue, 1.0, 1.0]), 255);
        let white = hud_colour(WHITE, 255);
        let square = Area::new(a.x, a.y, SQUARE.0, SQUARE.1);
        let at = [square.x, square.y, square.w, square.h];
        ui.fade(at, true, white, pure);
        ui.fade(at, false, hud_colour(0, 0), hud_colour(0, 255));
        let strip = Area::new(a.x, a.y + SQUARE.1 + 12.0, SQUARE.0, 14.0);
        let sixth = strip.w / 6.0;
        for i in 0..6_u8 {
            let end = |n: u8| hud_colour(rgb([f32::from(n) / 6.0, 1.0, 1.0]), 255);
            let x = strip.x + f32::from(i) * sixth;
            ui.fade([x, strip.y, sixth, strip.h], true, end(i), end(i + 1));
        }
        for b in [square, strip] {
            ui.border(b.x, b.y, b.w, b.h, 0.0, hud_colour(WHITE, 0x30));
        }
        // The knobs, while the option has a colour to show.
        if opt.colour(p).is_some() {
            let knob = |ui: &mut Ui, x: f32, y: f32, colour: u32| {
                ui.rounded(x - 8.0, y - 8.0, 16.0, 16.0, 8.0, hud_colour(0, 0x80));
                ui.rounded(x - 7.0, y - 7.0, 14.0, 14.0, 7.0, white);
                ui.rounded(x - 5.0, y - 5.0, 10.0, 10.0, 5.0, colour);
            };
            let x = square.x + square.w * saturation;
            let y = square.y + square.h * (1.0 - brightness);
            knob(ui, x, y, hud_colour(rgb(self.hsv), 255));
            knob(ui, strip.x + strip.w * hue, strip.y + strip.h / 2.0, pure);
        }
        self.hits.push((square.within(clip), Hit::Square(opt, square)));
        self.hits.push((strip.within(clip), Hit::Hue(opt, strip)));

        let left = square.x + square.w + 18.0;
        let columns = (((a.x + a.w - left + 8.0) / (SWATCH + 8.0)).floor() as usize).clamp(1, 6);
        // Only the crosshair can invert what is under it.
        let inverts = matches!(opt, Opt::CrosshairColour | Opt::CrosshairHover);
        let off = opt.is_colour() == Some(true);
        let solid = Colour::ALL[usize::from(!inverts)..].iter().copied().map(Some);
        for (i, colour) in off.then_some(None).into_iter().chain(solid).enumerate() {
            let x = left + (i % columns) as f32 * (SWATCH + 8.0);
            let y = a.y + (i / columns) as f32 * (SWATCH + 8.0);
            let s = Area::new(x, y, SWATCH, SWATCH);
            let seen = s.within(clip);
            let lit = opt.colour(p) == colour || seen.has(ui.cursor);
            chip(ui, s, SWATCH / 2.0, colour, lit);
            self.hits.push((seen, Hit::Preset(opt, colour)));
        }
    }

    /// What a module looks like with its settings, on or off.
    fn preview(&mut self, ui: &mut Ui, p: &Pvp, module: Opt, a: Area) {
        ui.rounded(a.x, a.y, a.w, a.h, RADIUS, hud_colour(0x0023_1E26, 255));
        ui.border(a.x, a.y, a.w, a.h, RADIUS, hud_colour(WHITE, 0x18));
        let label = lang::get_or("blossom.menu.preview", "Preview");
        let grey = hud_colour(ASH, 255);
        ui.text(Face::Medium, 12.0, a.x + 12.0, a.y + 8.0, grey, &label);
        let (cx, cy) = (a.x + a.w / 2.0, a.y + a.h / 2.0 + 6.0);
        match module {
            Opt::Crosshair => crosshair(ui, &p.crosshair, (cx, cy), 3.0),
            Opt::Attack => {
                // A sword's cooldown, then a moment ready.
                let part = (self.clock % 1.6) / 0.9;
                let k = ui.dp_per_gui();
                crosshair(ui, &p.crosshair, (cx, cy), k);
                attack_indicator::draw(ui, &p.attack, part, (cx, cy));
            }
            Opt::Outline => {
                let mut o = p.outline;
                o.custom = true;
                if o.rainbow {
                    o.colour = Colour::rainbow();
                }
                let (x, y, side) = (cx - 50.0, cy - 50.0, 100.0);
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
            _ => {
                // A player, hit every second for as long as the game flashes one.
                let h = p.hit;
                let colour = if h.rainbow { Colour::rainbow() } else { h.colour };
                let hurt = self.clock % 1.2 < 0.5;
                let cover = if hurt { f32::from(h.opacity) / 100.0 } else { 0.0 };
                let mut part = |x: f32, y: f32, w: f32, h: f32, base: u32| {
                    let tint = hud_colour(colour.argb(), 255);
                    let c = mix(hud_colour(base, 255), tint, cover);
                    ui.rounded(cx + x, cy + y, w, h, 3.0, c);
                };
                part(-18.0, -78.0, 36.0, 36.0, 0x00E0_B090);
                part(-18.0, -78.0, 36.0, 11.0, 0x005A_3A28);
                part(-10.0, -61.0, 6.0, 5.0, 0x0035_2A45);
                part(4.0, -61.0, 6.0, 5.0, 0x0035_2A45);
                part(-18.0, -41.0, 36.0, 54.0, 0x00D8_5C9A);
                part(-37.0, -41.0, 18.0, 54.0, 0x00E0_B090);
                part(19.0, -41.0, 18.0, 54.0, 0x00E0_B090);
                part(-18.0, 14.0, 17.5, 54.0, 0x0043_4A78);
                part(0.5, 14.0, 17.5, 54.0, 0x0043_4A78);
            }
        }
    }

    fn scrollbar(&mut self, ui: &mut Ui, clip: Area, height: f32) {
        self.overflow = (height - clip.h).max(0.0);
        if self.overflow <= 0.0 {
            return;
        }
        let track = clip.h - 12.0;
        let thumb = (track * clip.h / height).max(24.0);
        let y = clip.y + (track - thumb) * (self.scroll / self.overflow).clamp(0.0, 1.0);
        let x = clip.x + clip.w - 11.0;
        ui.rounded(x, y, 4.0, thumb, 2.0, hud_colour(WHITE, 0x40));
    }
    /// An option's hover and switch, a step closer to where they are going.
    fn ease(&mut self, opt: Opt, hover: bool, on: bool, dt: f32) -> [f32; 2] {
        let now = &mut self.anim[opt as usize];
        let t = (dt * 14.0).min(1.0);
        for (v, to) in now.iter_mut().zip([hover, on]) {
            *v += (f32::from(u8::from(to)) - *v) * t;
        }
        *now
    }
}
/// The hue, saturation and brightness of a colour; a grey keeps `hue`.
fn hsv(argb: u32, hue: f32) -> [f32; 3] {
    let [b, g, r, _] = argb.to_le_bytes().map(|v| f32::from(v) / 255.0);
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    let span = hi - lo;
    if span <= 0.0 {
        return [hue, 0.0, hi];
    }
    let sixths = if hi == r {
        (g - b) / span
    } else if hi == g {
        (b - r) / span + 2.0
    } else {
        (r - g) / span + 4.0
    };
    [(sixths / 6.0).rem_euclid(1.0), span / hi, hi]
}
fn rgb([hue, saturation, brightness]: [f32; 3]) -> u32 {
    let [r, g, b] = [0.0, 2.0 / 3.0, 1.0 / 3.0].map(|shift: f32| {
        let pure = (((hue + shift).rem_euclid(1.0) * 6.0 - 3.0).abs() - 1.0).clamp(0.0, 1.0);
        ((1.0 - saturation + saturation * pure) * brightness * 255.0).round() as u32
    });
    r << 16 | g << 8 | b
}
/// A colour's swatch; off is struck through, `Inverted` half dark.
fn chip(ui: &mut Ui, a: Area, r: f32, colour: Option<Colour>, lit: bool) {
    let white = hud_colour(WHITE, 255);
    match colour {
        None => {
            ui.rounded(a.x, a.y, a.w, a.h, r, hud_colour(WHITE, 0x12));
            let (x, y) = (a.x + a.w / 2.0 - 6.0, a.y + a.h / 2.0 - 6.0);
            ui.icon(icon("x"), x, y, 12.0, hud_colour(ASH, 255));
        }
        Some(colour) => {
            ui.rounded(a.x, a.y, a.w, a.h, r, hud_colour(colour.argb(), 255));
            if colour == Colour::Inverted {
                let (w, h) = (a.w / 2.0, a.h / 2.0);
                let (x, y) = (a.x + w / 2.0, a.y + h / 2.0);
                ui.rounded(x, y, w, h, r / 2.0, hud_colour(0x0020_1C22, 255));
            }
        }
    }
    let edge = if lit { white } else { hud_colour(WHITE, 0x40) };
    ui.border(a.x, a.y, a.w, a.h, r, edge);
    if lit {
        let around = hud_colour(WHITE, 0x80);
        ui.border(a.x - 2.0, a.y - 2.0, a.w + 4.0, a.h + 4.0, r + 2.0, around);
    }
}
/// The crosshair with `k` dp to its pixel, its middle one on `centre`.
fn crosshair(ui: &mut Ui, c: &pvp::Crosshair, (cx, cy): (f32, f32), k: f32) {
    let mask = c.mask();
    let mut runs = |mask: &pvp::Mask, ink: u32| {
        for (x0, y, x1) in mask.runs() {
            let (x, y) = (cx + (x0 as f32 - 0.5) * k, cy + (y as f32 - 0.5) * k);
            ui.rounded(x, y, (x1 - x0) as f32 * k, k, 0.0, ink);
        }
    };
    if c.outline {
        runs(&mask.rim(), hud_colour(0, 255));
    }
    runs(&mask, hud_colour(c.colour.argb(), 255));
}
/// The HUD editor over the game: a frame around every widget (`true`: the held or hovered
/// one), the lines the dragged one snapped to, and the hint over Reset and Done. Everything
/// is in GUI pixels; returns the two buttons' boxes.
pub fn draw_editor(
    ui: &mut Ui,
    widgets: &[([f32; 4], bool)],
    guides: (Option<f32>, Option<f32>),
) -> [[f32; 4]; 2] {
    let k = ui.dp_per_gui();
    let pink = hud_colour(PINK, 255);
    for &([x, y, w, h], hot) in widgets {
        let a = Area::new(x * k - 3.0, y * k - 3.0, w * k + 6.0, h * k + 6.0);
        let (fill, edge) = if hot {
            (hud_colour(PINK, 0x30), pink)
        } else {
            (hud_colour(WHITE, 0x0C), hud_colour(WHITE, 0x70))
        };
        ui.rounded(a.x, a.y, a.w, a.h, 5.0, fill);
        ui.border(a.x, a.y, a.w, a.h, 5.0, edge);
    }
    if let Some(x) = guides.0 {
        ui.rounded(x * k, 0.0, 1.0, ui.h, 0.0, pink);
    }
    if let Some(y) = guides.1 {
        ui.rounded(0.0, y * k, ui.w, 1.0, 0.0, pink);
    }
    let hint = lang::get_or(
        "horizon.pvp.editor.hint",
        "Drag widgets, wheel to resize, right click to put one back",
    );
    let labels = [
        lang::get_or("blossom.menu.reset", "Reset"),
        lang::get_or("gui.done", "Done"),
    ];
    let hint_w = ui.measure(Face::Regular, 13.0, &hint);
    let widths = labels.each_ref().map(|l| ui.measure(Face::Medium, 13.0, l) + 40.0);
    let buttons = widths[0] + widths[1] + 10.0;
    let (w, h) = (hint_w.max(buttons) + 40.0, 92.0);
    let (x, y) = ((ui.w - w) / 2.0, (ui.h - h) / 2.0);
    ui.glass(x, y, w, h, 16.0, 8.0);
    ui.rounded(x, y, w, h, 16.0, hud_colour(0x0008_0809, 0xC4));
    ui.border(x, y, w, h, 16.0, hud_colour(WHITE, 0x24));
    let mid = ui.w / 2.0;
    ui.text_centered(Face::Regular, 13.0, mid, y + 14.0, hud_colour(0x00CF_C6CB, 255), &hint);
    let mut bx = mid - buttons / 2.0;
    let mut out = [[0.0; 4]; 2];
    for (i, label) in labels.iter().enumerate() {
        let b = Area::new(bx, y + 46.0, widths[i], 32.0);
        let hover = b.has(ui.cursor);
        let fill = match (i, hover) {
            (1, _) => hud_colour(PINK, if hover { 0xFF } else { 0xB0 }),
            _ => hud_colour(WHITE, if hover { 0x2C } else { 0x12 }),
        };
        ui.rounded(b.x, b.y, b.w, b.h, 16.0, fill);
        ui.border(b.x, b.y, b.w, b.h, 16.0, hud_colour(if i == 1 { PINK } else { WHITE }, 0x40));
        let ink = hud_colour(INK, 255);
        ui.text_line(Face::Medium, 13.0, b.h, b.x + 20.0, b.y, ink, label);
        out[i] = [b.x / k, b.y / k, b.w / k, b.h / k];
        bx += widths[i] + 10.0;
    }
    out
}
fn wrap(ui: &Ui, text: &str, size: f32, room: f32) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split_whitespace() {
        let line = lines.last().cloned().unwrap_or_default();
        let longer = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{line} {word}")
        };
        if line.is_empty() || ui.measure(Face::Regular, size, &longer) <= room {
            if let Some(last) = lines.last_mut() {
                *last = longer;
            }
        } else {
            lines.push(word.to_owned());
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_option_is_reachable() {
        let modules = modules();
        for opt in Opt::ALL.iter().copied().filter(|o| *o != Opt::HudEditorKey) {
            let tile = modules.iter().any(|(_, o)| *o == opt);
            let setting = modules.iter().any(|(_, m)| settings_of(*m).contains(&opt));
            assert!(tile || setting || STYLE.contains(&opt), "{opt:?}");
        }
    }
    #[test]
    fn a_colour_survives_the_picker() {
        for c in [0x00FF_4FAB, 0x0012_34F6, 0x0040_FF40, 0x0080_8080, 0, 0x00FF_FFFF] {
            assert_eq!(rgb(hsv(c, 0.3)), c, "{c:06x}");
        }
    }
    #[test]
    fn a_slider_follows_the_mouse_until_it_is_let_go() {
        let mut menu = ModuleMenu::default();
        let track = Area::new(100.0, 0.0, 100.0, 44.0);
        menu.hits.push((track, Hit::Slide(Opt::AttackSize, track)));
        let mut p = Pvp::default();
        menu.press((100.0, 5.0), false, &mut p);
        assert_eq!(p.attack.size, 50);
        menu.drag((900.0, 90.0), &mut p);
        assert_eq!(p.attack.size, 200);
        assert!(menu.release() && !menu.release());
        menu.drag((100.0, 5.0), &mut p);
        assert_eq!(p.attack.size, 200);
    }
    #[test]
    fn every_icon_has_a_mask() {
        assert_eq!(ICON_MASKS.len(), ICONS.len() * ICON_SIDE * ICON_SIDE);
    }
    #[test]
    fn a_click_changes_the_topmost_button() {
        let mut menu = ModuleMenu {
            dp: 2.0,
            ..ModuleMenu::default()
        };
        let tile = Area::new(0.0, 0.0, 100.0, 90.0);
        menu.hits.push((tile, Hit::Tile(Opt::HudFps)));
        menu.hits
            .push((Area::new(0.0, 60.0, 100.0, 30.0), Hit::Change(Opt::HudFps)));
        let mut p = Pvp::default();
        let before = p.hud.fps;
        assert_eq!(menu.press((10.0, 35.0), false, &mut p), Outcome::Changed);
        assert_ne!(p.hud.fps, before);
        assert_eq!(menu.press((10.0, 10.0), false, &mut p), Outcome::Turned);
        assert!(menu.back() && !menu.back());
    }
}
