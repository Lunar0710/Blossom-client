//! PvP and HUD options (`docs/pvp.md`): a custom crosshair, block outline, hit colour and HUD
//! widgets (`pvp_hud`). Kept in
//! `horizon-extras.txt` with the other extras ([`crate::extras::Extras::pvp`]) and shown on
//! Horizon Settings > PvP & HUD. Every option is off by default, so the game looks like
//! vanilla until the player changes one, and none of them shows anything vanilla doesn't
//! already tell the player.
/// What the renderer reads of these options each frame (`gfx::Frame::look`), through the look.
pub use horizon_hooks::look::Frame;
use horizon_hooks::look::Look;

/// Colours the PvP options pick from. `Inverted` is vanilla's crosshair blend: the colour
/// under it, inverted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Colour {
    Inverted,
    White,
    Red,
    Orange,
    /// Blossom Rust's own.
    Gold,
    Yellow,
    Green,
    Cyan,
    Blue,
    Magenta,
    Black,
    /// Any other, picked in the module menu (`0xRRGGBB`).
    Rgb(u32),
}
impl Colour {
    pub const ALL: [Colour; 11] = [
        Colour::Inverted,
        Colour::White,
        Colour::Red,
        Colour::Orange,
        Colour::Gold,
        Colour::Yellow,
        Colour::Green,
        Colour::Cyan,
        Colour::Blue,
        Colour::Magenta,
        Colour::Black,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Colour::Inverted => "inverted",
            Colour::White => "white",
            Colour::Red => "red",
            Colour::Orange => "orange",
            Colour::Gold => "gold",
            Colour::Yellow => "yellow",
            Colour::Green => "green",
            Colour::Cyan => "cyan",
            Colour::Blue => "blue",
            Colour::Magenta => "magenta",
            Colour::Black => "black",
            Colour::Rgb(_) => "custom",
        }
    }
    fn english(self) -> &'static str {
        match self {
            Colour::Inverted => "Inverted",
            Colour::White => "White",
            Colour::Red => "Red",
            Colour::Orange => "Orange",
            Colour::Gold => "Gold",
            Colour::Yellow => "Yellow",
            Colour::Green => "Green",
            Colour::Cyan => "Cyan",
            Colour::Blue => "Blue",
            Colour::Magenta => "Pink",
            Colour::Black => "Black",
            Colour::Rgb(_) => "Custom",
        }
    }
    /// The name in the current language.
    pub fn label(self) -> String {
        if let Colour::Rgb(rgb) = self {
            return format!("#{rgb:06X}");
        }
        crate::lang::get_or(
            &format!("horizon.pvp.colour.{}", self.name()),
            self.english(),
        )
    }
    /// Opaque ARGB; white for `Inverted` (the blend makes it the inverse).
    pub fn argb(self) -> u32 {
        match self {
            Colour::Inverted | Colour::White => 0xFFFF_FFFF,
            Colour::Red => 0xFFFF_0000,
            Colour::Orange => 0xFFFF_A020,
            Colour::Gold => 0xFFF5_C04A,
            Colour::Yellow => 0xFFFF_FF40,
            Colour::Green => 0xFF40_FF40,
            Colour::Cyan => 0xFF40_FFFF,
            Colour::Blue => 0xFF40_80FF,
            Colour::Magenta => 0xFFFF_4FAB,
            Colour::Black => 0xFF00_0000,
            Colour::Rgb(rgb) => 0xFF00_0000 | rgb,
        }
    }
    fn parse(s: &str) -> Option<Colour> {
        if let Some(hex) = s.strip_prefix('#') {
            let rgb = u32::from_str_radix(hex, 16).ok()?;
            return (rgb <= 0x00FF_FFFF).then_some(Colour::Rgb(rgb));
        }
        Self::ALL.into_iter().find(|c| c.name() == s)
    }
    /// What the options file holds: its name, or `#rrggbb`.
    fn saved(self) -> String {
        match self {
            Colour::Rgb(rgb) => format!("#{rgb:06x}"),
            c => c.name().into(),
        }
    }
    /// Red to red through every hue, `hue` from 0 to 1.
    pub fn of_hue(hue: f32) -> Colour {
        let part = |shift: f32| {
            let h = (hue + shift).rem_euclid(1.0) * 6.0;
            (((h - 3.0).abs() - 1.0).clamp(0.0, 1.0) * 255.0).round() as u32
        };
        Colour::Rgb(part(0.0) << 16 | part(2.0 / 3.0) << 8 | part(1.0 / 3.0))
    }
    /// Where the rainbow is now: once around in four seconds.
    pub fn rainbow() -> Colour {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        Colour::of_hue(now.map_or(0.0, |t| (t.as_millis() % 4000) as f32 / 4000.0))
    }
    fn step(self, back: bool) -> Colour {
        step(&Self::ALL, self, back)
    }
    /// The next solid colour (`Inverted` left out).
    fn step_solid(self, back: bool) -> Colour {
        step(&Self::ALL[1..], self, back)
    }
    /// Black or white, whichever reads better on the colour.
    pub fn ink(self) -> u32 {
        let [_, r, g, b] = self.argb().to_be_bytes().map(u32::from);
        if r * 299 + g * 587 + b * 114 > 110_000 {
            0xFF00_0000
        } else {
            0xFFFF_FFFF
        }
    }
    /// The colour at `percent` opacity, as ARGB.
    pub fn with_opacity(self, percent: u8) -> u32 {
        self.argb() & 0x00FF_FFFF | alpha(percent) << 24
    }
}
/// `percent` of 255, rounded.
fn alpha(percent: u8) -> u32 {
    (u32::from(percent.min(100)) * 255 + 50) / 100
}

/// The next (or previous) value of `all` after `v`, wrapping.
fn step<T: Copy + PartialEq>(all: &[T], v: T, back: bool) -> T {
    let i = all.iter().position(|&x| x == v).unwrap_or(0);
    let n = all.len();
    all[if back { (i + n - 1) % n } else { (i + 1) % n }]
}
/// `v` one step up or down within `lo..=hi`, wrapping.
fn step_num(v: u8, lo: u8, hi: u8, back: bool) -> u8 {
    step_by(v, (lo, hi), 1, back)
}
/// `v` `by` up or down within `lo..=hi`, wrapping.
fn step_by(v: u8, (lo, hi): (u8, u8), by: u8, back: bool) -> u8 {
    match (back, v) {
        (false, v) if v >= hi => lo,
        (false, v) => (v + by).min(hi),
        (true, v) if v <= lo => hi,
        (true, v) => v.saturating_sub(by).max(lo),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// Four arms, as vanilla's.
    Cross,
    /// No arm above.
    T,
    /// Four diagonal arms.
    X,
    Circle,
    /// `[` and `]` around a dot.
    Brackets,
    /// Only the dot.
    Dot,
    /// The player's own pixels ([`Crosshair::pixels`]).
    Custom,
}
impl Shape {
    pub const ALL: [Shape; 7] = [
        Shape::Cross,
        Shape::T,
        Shape::X,
        Shape::Circle,
        Shape::Brackets,
        Shape::Dot,
        Shape::Custom,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Shape::Cross => "cross",
            Shape::T => "t",
            Shape::X => "x",
            Shape::Circle => "circle",
            Shape::Brackets => "brackets",
            Shape::Dot => "dot",
            Shape::Custom => "custom",
        }
    }
    fn english(self) -> &'static str {
        match self {
            Shape::Cross => "Cross",
            Shape::T => "T",
            Shape::X => "X",
            Shape::Circle => "Circle",
            Shape::Brackets => "Brackets",
            Shape::Dot => "Dot",
            Shape::Custom => "Painted",
        }
    }
    pub fn label(self) -> String {
        crate::lang::get_or(
            &format!("horizon.pvp.shape.{}", self.name()),
            self.english(),
        )
    }
    fn parse(s: &str) -> Option<Shape> {
        Self::ALL.into_iter().find(|c| c.name() == s)
    }
}

/// A time of day this player's view can stay at (`ViewTime::day_time` in vanilla's ticks).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewTime {
    Morning,
    Noon,
    Sunset,
    Midnight,
}
impl ViewTime {
    pub const ALL: [ViewTime; 4] = [
        ViewTime::Morning,
        ViewTime::Noon,
        ViewTime::Sunset,
        ViewTime::Midnight,
    ];
    pub fn name(self) -> &'static str {
        match self {
            ViewTime::Morning => "morning",
            ViewTime::Noon => "noon",
            ViewTime::Sunset => "sunset",
            ViewTime::Midnight => "midnight",
        }
    }
    fn english(self) -> &'static str {
        match self {
            ViewTime::Morning => "Morning",
            ViewTime::Noon => "Noon",
            ViewTime::Sunset => "Sunset",
            ViewTime::Midnight => "Midnight",
        }
    }
    /// The time of day it shows, as `/time set` takes it.
    pub fn day_time(self) -> i64 {
        match self {
            ViewTime::Morning => 1000,
            ViewTime::Noon => 6000,
            ViewTime::Sunset => 12500,
            ViewTime::Midnight => 18000,
        }
    }
    pub fn label(self) -> String {
        crate::lang::get_or(&format!("horizon.pvp.time.{}", self.name()), self.english())
    }
    fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.name() == s)
    }
}
/// The weather this player's view can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewWeather {
    Clear,
    Rain,
    Thunder,
}
impl ViewWeather {
    pub const ALL: [ViewWeather; 3] = [ViewWeather::Clear, ViewWeather::Rain, ViewWeather::Thunder];
    pub fn name(self) -> &'static str {
        match self {
            ViewWeather::Clear => "clear",
            ViewWeather::Rain => "rain",
            ViewWeather::Thunder => "thunder",
        }
    }
    fn english(self) -> &'static str {
        match self {
            ViewWeather::Clear => "Clear",
            ViewWeather::Rain => "Rain",
            ViewWeather::Thunder => "Thunder",
        }
    }
    /// `Level.getRainLevel` and `getThunderLevel` as `/weather` leaves them.
    pub fn levels(self) -> (f32, f32) {
        match self {
            ViewWeather::Clear => (0.0, 0.0),
            ViewWeather::Rain => (1.0, 0.0),
            ViewWeather::Thunder => (1.0, 1.0),
        }
    }
    pub fn label(self) -> String {
        crate::lang::get_or(
            &format!("horizon.pvp.weather.{}", self.name()),
            self.english(),
        )
    }
    fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.name() == s)
    }
}
/// The crosshair's look. Its defaults draw vanilla's: a 15-pixel cross, one pixel thick,
/// inverting what is under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Crosshair {
    /// Off: vanilla's crosshair sprite (a resource pack's included).
    pub custom: bool,
    pub shape: Shape,
    /// Arm length in GUI pixels (the circle's and square's radius past the gap).
    pub size: u8,
    pub gap: u8,
    pub thickness: u8,
    pub colour: Colour,
    /// A one-pixel black rim around every part.
    pub outline: bool,
    /// A dot in the middle.
    pub dot: bool,
    /// The colour while the crosshair is over a living entity; `None` keeps `colour`.
    pub hover: Option<Colour>,
    /// How solid it is, in percent (`Inverted` always inverts fully).
    pub opacity: u8,
    /// The colour goes through every hue.
    pub rainbow: bool,
    /// [`Shape::Custom`]'s pixels: bit `x` of row `y`, the middle one at 7, 7. Each is drawn
    /// `thickness` pixels wide.
    pub pixels: Pixels,
}
/// The painted crosshair's side, as the Java client's.
pub const GRID: usize = 15;
pub type Pixels = [u16; GRID];
/// The pixels for which `on` holds, asked with their offsets from the middle one.
pub fn paint(on: impl Fn(i32, i32) -> bool) -> Pixels {
    let half = (GRID / 2) as i32;
    std::array::from_fn(|y| {
        (0..GRID).fold(0, |row, x| {
            let set = on(x as i32 - half, y as i32 - half);
            row | u16::from(set) << x
        })
    })
}
/// A plus with a gap and a dot, `far` pixels long.
fn plus(far: i32) -> Pixels {
    paint(|x, y| {
        let along = x.abs().max(y.abs());
        x * y == 0 && (along == 0 || (2..=far).contains(&along))
    })
}
pub const SIZES: (u8, u8) = (1, 12);
pub const GAPS: (u8, u8) = (0, 8);
pub const THICKNESSES: (u8, u8) = (1, 4);
impl Default for Crosshair {
    fn default() -> Self {
        Self {
            custom: false,
            shape: Shape::Cross,
            size: 7,
            gap: 0,
            thickness: 1,
            colour: Colour::Inverted,
            outline: false,
            dot: false,
            hover: None,
            opacity: 100,
            rainbow: false,
            pixels: plus(4),
        }
    }
}

/// The crosshair's pixels on a 64x64 grid centred on bit 32 of row 32 (the middle pixel of
/// vanilla's 15x15 sprite): bit `x` of row `y` is the pixel `x - 32`, `y - 32` from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mask(pub [u64; 64]);
pub const MASK_CENTRE: i32 = 32;
impl Mask {
    fn set(&mut self, x: i32, y: i32) {
        let (gx, gy) = (x + MASK_CENTRE, y + MASK_CENTRE);
        if (0..64).contains(&gx) && (0..64).contains(&gy) {
            self.0[gy as usize] |= 1 << gx;
        }
    }
    fn rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.set(x, y);
            }
        }
    }
    pub fn get(&self, x: i32, y: i32) -> bool {
        let (gx, gy) = (x + MASK_CENTRE, y + MASK_CENTRE);
        (0..64).contains(&gx) && (0..64).contains(&gy) && self.0[gy as usize] >> gx & 1 == 1
    }
    /// The pixels around this mask's (eight neighbours) that are not in it.
    pub fn rim(&self) -> Mask {
        let mut grown = [0u64; 64];
        for (y, &row) in self.0.iter().enumerate() {
            let spread = row | row << 1 | row >> 1;
            for dy in [y.wrapping_sub(1), y, y + 1] {
                if let Some(g) = grown.get_mut(dy) {
                    *g |= spread;
                }
            }
        }
        for (g, &row) in grown.iter_mut().zip(&self.0) {
            *g &= !row;
        }
        Mask(grown)
    }
    /// Each row's runs of set pixels as (x0, y, x1) offsets from the centre, `x1` exclusive.
    pub fn runs(&self) -> impl Iterator<Item = (i32, i32, i32)> + '_ {
        self.0.iter().enumerate().flat_map(|(y, &row)| {
            let mut bits = row;
            std::iter::from_fn(move || {
                if bits == 0 {
                    return None;
                }
                let start = bits.trailing_zeros();
                let len = (bits >> start).trailing_ones();
                bits &= !((((1u128 << len) - 1) as u64) << start);
                let y = y as i32 - MASK_CENTRE;
                let x0 = start as i32 - MASK_CENTRE;
                Some((x0, y, x0 + len as i32))
            })
        })
    }
}
impl Crosshair {
    /// Its opacity as an alpha byte.
    pub fn alpha(&self) -> u8 {
        alpha(self.opacity) as u8
    }
    /// The pixels of the shape and its dot.
    pub fn mask(&self) -> Mask {
        let mut m = Mask([0; 64]);
        let t = i32::from(self.thickness.clamp(THICKNESSES.0, THICKNESSES.1));
        // A thickness band centred on the middle pixel (the extra pixel of an even one
        // below and right).
        let (lo, hi) = (-(t - 1) / 2, -(t - 1) / 2 + t - 1);
        let size = i32::from(self.size.clamp(SIZES.0, SIZES.1));
        let gap = i32::from(self.gap.min(GAPS.1));
        let (near, far) = (hi + 1 + gap, hi + gap + size);
        let (near_neg, far_neg) = (lo - 1 - gap, lo - gap - size);
        match self.shape {
            Shape::Cross | Shape::T => {
                m.rect(near, lo, far, hi);
                m.rect(far_neg, lo, near_neg, hi);
                m.rect(lo, near, hi, far);
                if self.shape == Shape::Cross {
                    m.rect(lo, far_neg, hi, near_neg);
                }
                if gap == 0 {
                    m.rect(lo, lo, hi, hi);
                }
            }
            Shape::X => {
                for d in gap + 1..=gap + size {
                    for (sx, sy) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
                        let (x, y) = (sx * d, sy * d);
                        m.rect(x + lo, y + lo, x + hi, y + hi);
                    }
                }
                if gap == 0 {
                    m.rect(lo, lo, hi, hi);
                }
            }
            Shape::Circle => {
                let outer = gap + size;
                let inner = outer - t;
                for y in -outer..=outer {
                    for x in -outer..=outer {
                        let inside = |r: i32| ((x * x + y * y) as f32).sqrt() <= r as f32 + 0.5;
                        if inside(outer) && !inside(inner) {
                            m.set(x, y);
                        }
                    }
                }
            }
            Shape::Brackets => {
                let outer = gap + size;
                let (half, arm) = ((size / 2 + 1).max(2), (size / 2).max(2));
                for side in [-1, 1] {
                    let mut across = |from: i32, to: i32, y0: i32, y1: i32| {
                        let (a, b) = (side * from, side * to);
                        m.rect(a.min(b), y0, a.max(b), y1);
                    };
                    across(outer, outer + t - 1, -half, half);
                    across(outer - arm, outer, -half, -half + t - 1);
                    across(outer - arm, outer, half - t + 1, half);
                }
                m.set(0, 0);
            }
            Shape::Custom => {
                let half = (GRID / 2) as i32;
                for (y, row) in (-half..).zip(self.pixels) {
                    for x in (-half..=half).filter(|x| row >> (x + half) & 1 == 1) {
                        m.rect(x * t + lo, y * t + lo, x * t + hi, y * t + hi);
                    }
                }
            }
            Shape::Dot => {}
        }
        if self.dot || self.shape == Shape::Dot {
            m.rect(lo, lo, hi, hi);
        }
        m
    }
}

/// The crosshair's draw list, cached: rebuilt only when its settings change.
#[derive(Default)]
pub struct CrosshairCache {
    key: Option<Crosshair>,
    shape: Vec<(i32, i32, i32)>,
    rim: Vec<(i32, i32, i32)>,
}
impl CrosshairCache {
    /// The shape's runs and its outline's (empty without one), as [`Mask::runs`].
    pub fn runs(&mut self, c: &Crosshair) -> (&[(i32, i32, i32)], &[(i32, i32, i32)]) {
        // Only what changes the pixels: a rainbow or a colour on entities builds nothing.
        let key = Crosshair {
            colour: Colour::White,
            hover: None,
            opacity: 100,
            rainbow: false,
            ..*c
        };
        if self.key != Some(key) {
            let mask = c.mask();
            self.shape.clear();
            self.shape.extend(mask.runs());
            self.rim.clear();
            if c.outline {
                self.rim.extend(mask.rim().runs());
            }
            self.key = Some(key);
        }
        (&self.shape, &self.rim)
    }
}

/// The block outline (`LevelRenderer.submitBlockOutline`). Off, vanilla's: black at 40%, or the
/// accessibility option's high contrast one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outline {
    pub custom: bool,
    /// A solid colour, at `opacity` percent.
    pub colour: Colour,
    pub opacity: u8,
    /// Times vanilla's width (`Window.getAppropriateLineWidth`).
    pub thickness: u8,
    /// The block's faces tinted with this colour, lightly.
    pub fill: Option<Colour>,
    /// The colour goes through every hue.
    pub rainbow: bool,
}
pub const OPACITIES: (u8, u8) = (10, 100);
pub const OUTLINE_THICKNESSES: (u8, u8) = (1, 4);
/// How much the fill covers the block's faces, in percent.
pub const FILL_OPACITY: u8 = 25;
impl Default for Outline {
    fn default() -> Self {
        Self {
            custom: false,
            colour: Colour::Black,
            opacity: 40,
            thickness: 1,
            fill: None,
            rainbow: false,
        }
    }
}
impl Outline {
    /// The stroke's ARGB and its width as a multiple of vanilla's; none for vanilla's.
    pub fn stroke(&self) -> Option<(u32, f32)> {
        self.custom.then(|| {
            (
                self.colour.with_opacity(self.opacity),
                f32::from(self.thickness),
            )
        })
    }
    /// The fill's ARGB, when there is one.
    pub fn fill(&self) -> Option<u32> {
        self.fill
            .filter(|_| self.custom)
            .map(|c| c.with_opacity(FILL_OPACITY))
    }
}
/// The tint a hurt entity flashes (`OverlayTexture`'s red rows). Off, vanilla's: red over 30%.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    pub custom: bool,
    pub colour: Colour,
    /// How much of the colour covers the entity, in percent.
    pub opacity: u8,
    /// The colour goes through every hue.
    pub rainbow: bool,
}
pub const HIT_OPACITIES: (u8, u8) = (0, 100);
impl Default for Hit {
    fn default() -> Self {
        Self {
            custom: false,
            colour: Colour::Red,
            opacity: 30,
            rainbow: false,
        }
    }
}
impl Hit {
    /// The overlay texel as RGBA bytes in a little-endian u32 (WGSL's `unpack4x8unorm`), its alpha
    /// what of the entity's own colour stays (`entity.fsh` mixes by it); 0 for vanilla's texel.
    pub fn texel(&self) -> u32 {
        if !self.custom {
            return 0;
        }
        let [_, r, g, b] = self.colour.argb().to_be_bytes();
        u32::from_le_bytes([r, g, b, (255 - alpha(self.opacity)) as u8])
    }
}

impl Pvp {
    /// What the engine reads of these options (`horizon_hooks::look`): all it draws differently.
    /// Sets PvP & HUD's fields of `look`, the others' stay.
    pub fn apply(&self, look: &mut Look) {
        let c = self.combat;
        let mut t = self.tweaks;
        if !t.overlays {
            t.no_overlays();
        }
        look.legacy_pose = c.legacy;
        look.hide_attack_indicator = c.legacy && !c.indicator;
        look.mute_attack_sounds = c.legacy && c.sounds;
        look.hide_attack_particles = c.legacy;
        look.frame.outline = self.outline.stroke();
        look.frame.hurt_texel = self.hit.texel();
        look.frame.glint = t.glint_texel();
        look.shield_size = t.shield_size;
        look.totem_scale = f32::from(t.totem_size) / 100.0;
        look.fire_lower = f32::from(t.fire_lower) / 100.0;
        look.pumpkin = f32::from(t.pumpkin) / 100.0;
        look.powder_snow = f32::from(t.powder_snow) / 100.0;
        look.portal = f32::from(t.portal) / 100.0;
        look.clear_lava = t.clear_lava;
        look.clear_water = t.clear_water;
        look.chat.timestamps = self.chat.timestamps;
        look.chat.compact = self.chat.compact;
        look.chat.copy = self.chat.copy;
        look.chat.search = self.chat.search;
        look.hide_effect_icons = self.hud.effects;
        look.time_of_day = t.time.map(ViewTime::day_time);
        look.weather = t.weather.map(ViewWeather::levels);
    }
    /// [`Pvp::apply`] on vanilla's look.
    pub fn look(&self) -> Look {
        let mut look = Look::default();
        self.apply(&mut look);
        look
    }
}

/// The HUD widgets (`pvp_hud`), each in a corner of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hud {
    /// The armour worn, head first, with each piece's durability.
    pub armour: bool,
    pub armour_corner: Corner,
    pub armour_percent: bool,
    /// The active effects: icon, name and level, time left. They replace vanilla's icons.
    pub effects: bool,
    pub effects_corner: Corner,
    /// How many of the held item the inventory holds (arrows with a bow or crossbow).
    pub held: bool,
    pub held_corner: Corner,
    /// The latency the server reports for this player (the tab list's bars), in multiplayer.
    pub ping: bool,
    pub ping_corner: Corner,
    /// The block position and the direction faced, as F3 shows them; hidden when F3 is
    /// reduced (`reducedDebugInfo`).
    pub coords: bool,
    pub coords_corner: Corner,
    /// The server's address, in multiplayer.
    pub server: bool,
    pub server_corner: Corner,
    /// Hits in a row the server confirmed, until this player is hurt or 3 seconds pass.
    pub combo: bool,
    pub combo_corner: Corner,
    /// Frames drawn in the last second.
    pub fps: bool,
    pub fps_corner: Corner,
    /// Left and right clicks in the last second.
    pub cps: bool,
    pub cps_corner: Corner,
    /// The movement keys, mouse buttons and jump, lit while held, with clicks per second.
    pub keys: bool,
    pub keys_corner: Corner,
    /// The computer's local time.
    pub clock: bool,
    pub clock_corner: Corner,
    /// How far the last hit landed from the eyes, for 3 seconds; it only measures.
    pub reach: bool,
    pub reach_corner: Corner,
    /// Horizontal speed in blocks per second.
    pub speed: bool,
    pub speed_corner: Corner,
    /// A dark box behind each widget.
    pub background: bool,
    /// The boxes' opacity, in percent.
    pub opacity: u8,
    /// The widgets' text colour (durability keeps its own).
    pub text: Colour,
    /// A shadow under the widgets' text, as vanilla's HUD text has.
    pub shadow: bool,
    /// The widgets' text goes through every hue.
    pub rainbow: bool,
    /// The clock shows seconds, and counts to 12 instead of 24.
    pub clock_seconds: bool,
    pub clock_half: bool,
    /// The clicks per second widget shows the right button's too.
    pub cps_right: bool,
    /// The keystrokes widget shows the clicks per second.
    pub keys_clicks: bool,
    /// A held key's box in the keystrokes widget.
    pub keys_colour: Colour,
}
impl Hud {
    /// Whether any widget is on: with none, the HUD draws nothing and reads nothing.
    pub fn any(&self) -> bool {
        [
            self.armour,
            self.effects,
            self.held,
            self.ping,
            self.coords,
            self.server,
            self.combo,
            self.fps,
            self.cps,
            self.keys,
            self.clock,
            self.reach,
            self.speed,
        ]
        .contains(&true)
    }
}
impl Default for Hud {
    fn default() -> Self {
        Self {
            armour: false,
            armour_corner: Corner::BottomRight,
            armour_percent: false,
            effects: false,
            effects_corner: Corner::TopRight,
            held: false,
            held_corner: Corner::BottomRight,
            ping: false,
            ping_corner: Corner::TopLeft,
            coords: false,
            coords_corner: Corner::TopLeft,
            server: false,
            server_corner: Corner::TopLeft,
            combo: false,
            combo_corner: Corner::TopLeft,
            fps: false,
            fps_corner: Corner::TopLeft,
            cps: false,
            cps_corner: Corner::TopLeft,
            keys: false,
            keys_corner: Corner::BottomLeft,
            clock: false,
            clock_corner: Corner::TopRight,
            reach: false,
            reach_corner: Corner::TopLeft,
            speed: false,
            speed_corner: Corner::TopLeft,
            background: true,
            opacity: HUD_OPACITY,
            text: Colour::White,
            shadow: true,
            rainbow: false,
            clock_seconds: false,
            clock_half: false,
            cps_right: true,
            keys_clicks: true,
            keys_colour: Colour::White,
        }
    }
}
pub use crate::extras::Corner;
/// The widgets' boxes at first: the extras' 0x78 alpha, 47%.
pub const HUD_OPACITY: u8 = 47;
pub const HUD_OPACITIES: (u8, u8) = (0, 100);
impl Hud {
    /// The boxes' colour, ARGB.
    pub fn background_argb(&self) -> u32 {
        alpha(self.opacity) << 24
    }
    /// The widgets' text colour now.
    pub fn text_argb(&self) -> u32 {
        if self.rainbow {
            Colour::rainbow().argb()
        } else {
            self.text.argb()
        }
    }
}
/// The value of the view options while they follow the world.
fn world_label() -> String {
    crate::lang::get_or("horizon.pvp.view.world", "World's")
}
fn corner_label(c: Corner) -> String {
    crate::lang::get_or(&format!("horizon.pvp.corner.{}", c.name()), c.label())
}

/// Smaller changes to what vanilla shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tweaks {
    /// Enchantment levels as numbers in tooltips ("Sharpness 5").
    pub numeric_enchants: bool,
    /// The Overlays module: off, the fire, shield, totem, glint, fog and overlay options below
    /// are vanilla's ([`Tweaks::no_overlays`]).
    pub overlays: bool,
    /// How much of the carved pumpkin's, powder snow's and portal's overlay shows, in percent.
    pub pumpkin: u8,
    pub powder_snow: u8,
    pub portal: u8,
    /// How far down the first-person fire overlay moves, in percent of its height (0: vanilla).
    pub fire_lower: u8,
    /// The first-person shield's size, in percent (100: vanilla).
    pub shield_size: u8,
    /// The totem animation's size, in percent (100: vanilla).
    pub totem_size: u8,
    /// The enchantment glint's colour; `None` is vanilla's purple.
    pub glint: Option<Colour>,
    /// Water fog as after 30 seconds under water (vanilla's clearest), from the first moment.
    pub clear_water: bool,
    /// Lava fog as with Fire Resistance (vanilla's clearest), without the effect.
    pub clear_lava: bool,
    /// 1.8.9's sneak camera: the eye height jumps instead of easing halfway.
    pub sneak_snap: bool,
    /// 1.8.9's crouch pose: the legs rise and the head drops only a little
    /// instead of the body and arms sinking (see `mobs::anim::crouch_offsets`).
    pub legacy_crouch_pose: bool,
    /// The time of day this player sees, `None` for the world's. Never sent to the server.
    pub time: Option<ViewTime>,
    /// The weather this player sees, `None` for the world's. Never sent to the server.
    pub weather: Option<ViewWeather>,
}
impl Default for Tweaks {
    fn default() -> Self {
        Self {
            numeric_enchants: false,
            overlays: false,
            pumpkin: 100,
            powder_snow: 100,
            portal: 100,
            fire_lower: 0,
            shield_size: 100,
            totem_size: 100,
            glint: None,
            clear_water: false,
            clear_lava: false,
            sneak_snap: false,
            legacy_crouch_pose: false,
            time: None,
            weather: None,
        }
    }
}
pub const FIRE_LOWER: (u8, u8) = (0, 80);
pub const SHIELD_SIZES: (u8, u8) = (50, 100);
pub const TOTEM_SIZES: (u8, u8) = (25, 100);
/// Percent of something vanilla shows whole.
pub const PERCENT: (u8, u8) = (0, 100);
impl Tweaks {
    /// Everything of the Overlays module back to vanilla's.
    fn no_overlays(&mut self) {
        let d = Self::default();
        (self.fire_lower, self.shield_size, self.totem_size) =
            (d.fire_lower, d.shield_size, d.totem_size);
        (self.pumpkin, self.powder_snow, self.portal) = (d.pumpkin, d.powder_snow, d.portal);
        (self.glint, self.clear_water, self.clear_lava) = (d.glint, d.clear_water, d.clear_lava);
    }
    /// `colour` as the glint shaders read it: `0` for vanilla's, else `0xFF` alpha over RGB in
    /// little-endian bytes (`unpack4x8unorm`'s order).
    pub fn glint_texel(&self) -> u32 {
        self.glint.map_or(0, |c| {
            let [_, r, g, b] = c.argb().to_be_bytes();
            u32::from_le_bytes([r, g, b, 255])
        })
    }
}

/// How the attack indicator module shows the cooldown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttackStyle {
    Bar,
    Ring,
    Percent,
}
impl AttackStyle {
    pub const ALL: [AttackStyle; 3] = [AttackStyle::Bar, AttackStyle::Ring, AttackStyle::Percent];
    pub fn name(self) -> &'static str {
        match self {
            AttackStyle::Bar => "bar",
            AttackStyle::Ring => "ring",
            AttackStyle::Percent => "percent",
        }
    }
    fn english(self) -> &'static str {
        match self {
            AttackStyle::Bar => "Bar",
            AttackStyle::Ring => "Ring",
            AttackStyle::Percent => "Percent",
        }
    }
    pub fn label(self) -> String {
        crate::lang::get_or(
            &format!("horizon.pvp.attack.{}", self.name()),
            self.english(),
        )
    }
    fn parse(s: &str) -> Option<AttackStyle> {
        Self::ALL.into_iter().find(|c| c.name() == s)
    }
}
/// The attack indicator module: the attack cooldown at the crosshair, in place of vanilla's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attack {
    pub custom: bool,
    pub style: AttackStyle,
    /// In percent.
    pub size: u8,
    /// How far from the crosshair it sits.
    pub distance: u8,
    pub colour: Colour,
    /// The colour once the attack is ready; `None` keeps `colour`.
    pub ready: Option<Colour>,
    pub opacity: u8,
    /// A dark track behind it.
    pub track: bool,
    /// Stays while the attack is ready.
    pub always: bool,
    /// The colour goes through every hue.
    pub rainbow: bool,
}
pub const ATTACK_SIZES: (u8, u8) = (50, 200);
pub const ATTACK_DISTANCES: (u8, u8) = (0, 40);
impl Default for Attack {
    fn default() -> Self {
        Self {
            custom: false,
            style: AttackStyle::Bar,
            size: 100,
            distance: 14,
            colour: Colour::White,
            ready: Some(Colour::Gold),
            opacity: 100,
            track: true,
            always: true,
            rainbow: false,
        }
    }
}

/// Chat options.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChatOptions {
    /// The local time before each message.
    pub timestamps: bool,
    /// A message repeated in a row shows once with its count.
    pub compact: bool,
    /// A click on a message (where it has no click action) copies it.
    pub copy: bool,
    /// Ctrl+F in the chat searches the chat's messages.
    pub search: bool,
}

/// Combat feel (`docs/pvp.md`): how fights look. Legacy draws them as 1.8.9 did; what the
/// game sends to a server never changes, so a vanilla server and its anticheat see 26.3.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Combat {
    /// Legacy (1.8.9) instead of Modern.
    pub legacy: bool,
    /// Keep the attack indicator under Legacy (1.8.9 had none).
    pub indicator: bool,
    /// Under Legacy, silence the attack sounds 1.9 added (1.8.9 played none on a hit).
    pub sounds: bool,
    /// The worlds this game hosts (single player and LAN) fight by 1.8.9's rules: no attack
    /// cooldown, no sweep, 1.8 weapon damage, effects, enchantments and critical hits
    /// (`horizon_client::legacy_combat`). Never used as a client of a server.
    pub rules: bool,
}

/// Settings the game keeps elsewhere (`options.txt`, the other extras) that the module menu
/// shows as modules. The menu's caller reads them before it asks the menu ([`Play::of`]) and
/// writes them back when one changed ([`Play::put`]); nothing else reads them here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Play {
    pub fullbright: bool,
    pub dynamic_lights: bool,
    pub no_block_particles: bool,
    pub auto_reconnect: bool,
    pub chat_animation: bool,
    pub skin_layers: bool,
    pub toggle_sprint: bool,
    pub toggle_sneak: bool,
    pub bobbing: bool,
    pub entity_shadows: bool,
    pub vignette: bool,
    /// How far the view tilts when hurt, how much speed widens it and how much nausea and
    /// portals bend it, in percent.
    pub hurt_tilt: u8,
    pub fov_effects: u8,
    pub distortion: u8,
    /// Degrees.
    pub fov: u8,
    pub zoom: bool,
    /// How many times nearer the zoom brings things.
    pub zoom_level: u8,
    /// Which of [`ZOOM_KEYS`] zooms while held; `None` for a key written into the file by hand.
    pub zoom_key: Option<u8>,
    /// The wheel changes the zoom while its key is held.
    pub zoom_scroll: bool,
    /// Look around without turning, while its key (of [`ZOOM_KEYS`] too) is held.
    pub freelook: bool,
    pub freelook_key: Option<u8>,
}
/// The keys the menu offers for the zoom and for looking around, by their place on an American keyboard.
pub const ZOOM_KEYS: [&str; 10] = [
    "key.keyboard.c",
    "key.keyboard.v",
    "key.keyboard.x",
    "key.keyboard.z",
    "key.keyboard.g",
    "key.keyboard.b",
    "key.keyboard.r",
    "key.keyboard.left.alt",
    "key.mouse.4",
    "key.mouse.5",
];
pub const ZOOM_LEVELS: (u8, u8) = (2, 10);
fn held_key(name: &str) -> Option<u8> {
    let place = ZOOM_KEYS.iter().position(|key| *key == name);
    place.map(|i| i as u8)
}
impl Default for Play {
    fn default() -> Self {
        // Written out: `Settings::default()` holds one of these itself.
        Self {
            fullbright: false,
            dynamic_lights: false,
            no_block_particles: false,
            auto_reconnect: false,
            chat_animation: false,
            skin_layers: false,
            toggle_sprint: false,
            toggle_sneak: false,
            bobbing: true,
            entity_shadows: true,
            vignette: true,
            hurt_tilt: 100,
            fov_effects: 100,
            distortion: 100,
            fov: 70,
            zoom: false,
            zoom_level: 4,
            zoom_key: Some(0),
            zoom_scroll: true,
            freelook: false,
            freelook_key: Some(7),
        }
    }
}
pub const FOVS: (u8, u8) = (30, 110);
/// The three of `options.txt` that are kept as a share of 1.
const SHARES: [&str; 3] = ["damageTiltStrength", "fovEffectScale", "screenEffectScale"];
impl Play {
    pub fn of(s: &crate::settings::Settings) -> Self {
        let [hurt_tilt, fov_effects, distortion] =
            SHARES.map(|key| (s.file.double(key) * 100.0).round().clamp(0.0, 100.0) as u8);
        let e = &s.extras;
        Self {
            fullbright: e.fullbright,
            dynamic_lights: e.dynamic_lights,
            no_block_particles: e.hide_block_particles,
            auto_reconnect: e.auto_reconnect,
            chat_animation: e.chat_animation,
            skin_layers: e.three_d_skin_layers,
            toggle_sprint: s.toggle_sprint,
            toggle_sneak: s.toggle_crouch,
            bobbing: s.view_bobbing,
            entity_shadows: s.entity_shadows,
            vignette: s.vignette,
            hurt_tilt,
            fov_effects,
            distortion,
            fov: s.fov.round().clamp(30.0, 110.0) as u8,
            zoom: e.zoom,
            zoom_level: e.zoom_level,
            zoom_key: held_key(&e.zoom_key),
            zoom_scroll: e.zoom_scroll,
            freelook: e.freelook,
            freelook_key: held_key(&e.freelook_key),
        }
    }
    /// Writes back what differs; true when something did.
    pub fn put(self, s: &mut crate::settings::Settings) -> bool {
        let was = Self::of(s);
        if was == self {
            return false;
        }
        let e = &mut s.extras;
        e.fullbright = self.fullbright;
        e.dynamic_lights = self.dynamic_lights;
        e.hide_block_particles = self.no_block_particles;
        e.auto_reconnect = self.auto_reconnect;
        e.chat_animation = self.chat_animation;
        e.three_d_skin_layers = self.skin_layers;
        e.zoom = self.zoom;
        e.zoom_level = self.zoom_level;
        if let Some(key) = self.zoom_key.and_then(|i| ZOOM_KEYS.get(usize::from(i))) {
            e.zoom_key = (*key).into();
        }
        e.zoom_scroll = self.zoom_scroll;
        e.freelook = self.freelook;
        if let Some(key) = self.freelook_key.and_then(|i| ZOOM_KEYS.get(usize::from(i))) {
            e.freelook_key = (*key).into();
        }
        s.toggle_sprint = self.toggle_sprint;
        s.toggle_crouch = self.toggle_sneak;
        s.view_bobbing = self.bobbing;
        s.entity_shadows = self.entity_shadows;
        s.vignette = self.vignette;
        if was.fov != self.fov {
            s.fov = f32::from(self.fov);
        }
        let shares = |p: Self| [p.hurt_tilt, p.fov_effects, p.distortion];
        for ((key, old), new) in SHARES.into_iter().zip(shares(was)).zip(shares(self)) {
            if old != new {
                let share = crate::options_file::V::Double(f64::from(new) / 100.0);
                s.file.set(key, share);
            }
        }
        true
    }
    fn parse_line(&mut self, key: &str, value: &str) {
        let on = |v: &mut bool| *v = flag(value, *v);
        let part = |v: &mut u8, range| *v = num(value, range, *v);
        match key {
            "playFullbright" => on(&mut self.fullbright),
            "playDynamicLights" => on(&mut self.dynamic_lights),
            "playNoBlockParticles" => on(&mut self.no_block_particles),
            "playAutoReconnect" => on(&mut self.auto_reconnect),
            "playChatAnimation" => on(&mut self.chat_animation),
            "playSkinLayers" => on(&mut self.skin_layers),
            "playToggleSprint" => on(&mut self.toggle_sprint),
            "playToggleSneak" => on(&mut self.toggle_sneak),
            "playBobbing" => on(&mut self.bobbing),
            "playEntityShadows" => on(&mut self.entity_shadows),
            "playVignette" => on(&mut self.vignette),
            "playHurtTilt" => part(&mut self.hurt_tilt, PERCENT),
            "playFovEffects" => part(&mut self.fov_effects, PERCENT),
            "playDistortion" => part(&mut self.distortion, PERCENT),
            "playFov" => part(&mut self.fov, FOVS),
            "playZoom" => on(&mut self.zoom),
            "playZoomLevel" => part(&mut self.zoom_level, ZOOM_LEVELS),
            "playZoomScroll" => on(&mut self.zoom_scroll),
            "playFreelook" => on(&mut self.freelook),
            _ => {}
        }
    }
    fn serialize(&self, out: &mut String) {
        use std::fmt::Write;
        let _ = write!(
            out,
            "playFullbright:{}\nplayDynamicLights:{}\nplayNoBlockParticles:{}\nplayAutoReconnect:{}\nplayChatAnimation:{}\nplaySkinLayers:{}\nplayToggleSprint:{}\nplayToggleSneak:{}\nplayBobbing:{}\nplayEntityShadows:{}\nplayVignette:{}\nplayHurtTilt:{}\nplayFovEffects:{}\nplayDistortion:{}\nplayFov:{}\nplayZoom:{}\nplayZoomLevel:{}\nplayZoomScroll:{}\nplayFreelook:{}\n",
            self.fullbright,
            self.dynamic_lights,
            self.no_block_particles,
            self.auto_reconnect,
            self.chat_animation,
            self.skin_layers,
            self.toggle_sprint,
            self.toggle_sneak,
            self.bobbing,
            self.entity_shadows,
            self.vignette,
            self.hurt_tilt,
            self.fov_effects,
            self.distortion,
            self.fov,
            self.zoom,
            self.zoom_level,
            self.zoom_scroll,
            self.freelook,
        );
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pvp {
    pub crosshair: Crosshair,
    pub outline: Outline,
    pub hit: Hit,
    pub attack: Attack,
    pub hud: Hud,
    pub tweaks: Tweaks,
    pub chat: ChatOptions,
    /// Where each HUD widget sits and its size.
    pub layout: crate::pvp_hud::Layout,
    /// The key that opens the HUD editor from the game (unbound at first).
    pub editor_key: String,
    pub combat: Combat,
    /// A copy of settings kept elsewhere, only for the module menu.
    pub play: Play,
}
/// The HUD editor key's name for the controls (`Extras::set_key`).
pub const HUD_EDITOR_KEY: &str = "horizon.hud_editor";
impl Default for Pvp {
    fn default() -> Self {
        Self {
            crosshair: Crosshair::default(),
            outline: Outline::default(),
            hit: Hit::default(),
            attack: Attack::default(),
            hud: Hud::default(),
            tweaks: Tweaks::default(),
            chat: ChatOptions::default(),
            layout: crate::pvp_hud::Layout::default(),
            editor_key: "key.keyboard.right.shift".into(),
            combat: Combat::default(),
            play: Play::default(),
        }
    }
}
fn flag(value: &str, d: bool) -> bool {
    match value {
        "true" => true,
        "false" => false,
        _ => d,
    }
}
fn num(value: &str, (lo, hi): (u8, u8), d: u8) -> u8 {
    value.parse::<u8>().map_or(d, |v| v.clamp(lo, hi))
}
/// The line that says a file is from Blossom Rust in gold ([`Pvp::older`]).
const LOOK_KEY: &str = "blossomLook";
impl Pvp {
    /// What a module profile holds: everything here and in [`Play`], a line each.
    pub fn profile(&self) -> String {
        let mut text = String::new();
        self.serialize(&mut text);
        self.play.serialize(&mut text);
        text
    }
    /// Takes over a profile's text. The menu's key stays the player's.
    pub fn read_profile(&mut self, text: &str) {
        let mut next = Self {
            play: self.play,
            ..Self::default()
        };
        for (key, value) in text.lines().filter_map(|l| l.split_once(':')) {
            if !next.parse_line(key, value) {
                next.play.parse_line(key, value);
            }
        }
        next.editor_key.clone_from(&self.editor_key);
        *self = next;
    }
    /// After reading a file's `text`: one from before gold was Blossom Rust's colour holds the
    /// old default pink, which becomes gold; any other colour is the player's own.
    pub fn older(&mut self, text: &str) {
        if text.lines().any(|l| l.starts_with(LOOK_KEY)) {
            return;
        }
        if self.outline.colour == Colour::Magenta {
            self.outline.colour = Colour::Gold;
        }
        if self.attack.ready == Some(Colour::Magenta) {
            self.attack.ready = Some(Colour::Gold);
        }
    }
    /// One `key:value` line of `horizon-extras.txt`; false when the key isn't a PvP one.
    pub fn parse_line(&mut self, key: &str, value: &str) -> bool {
        let c = &mut self.crosshair;
        let (o, h, u) = (&mut self.outline, &mut self.hit, &mut self.hud);
        let (t, a) = (&mut self.tweaks, &mut self.attack);
        // Files from before the Overlays module have its options without its switch.
        let overlays = t.overlays;
        let moved = match key {
            "lowFire" => value != "0",
            "shieldSize" | "totemSize" => value != "100",
            "glintColour" => value != "off",
            "clearWater" | "clearLava" => value == "true",
            _ => false,
        };
        t.overlays = overlays || moved;
        match key {
            LOOK_KEY => {}
            "overlays" => t.overlays = flag(value, t.overlays),
            "overlayPumpkin" => t.pumpkin = num(value, PERCENT, t.pumpkin),
            "overlaySnow" => t.powder_snow = num(value, PERCENT, t.powder_snow),
            "overlayPortal" => t.portal = num(value, PERCENT, t.portal),
            "crosshairOpacity" => c.opacity = num(value, OPACITIES, c.opacity),
            "crosshairRainbow" => c.rainbow = flag(value, c.rainbow),
            "crosshairPixels" => {
                if value.len() == GRID * GRID && value.bytes().all(|b| matches!(b, b'0' | b'1')) {
                    let bytes = value.as_bytes();
                    let at = |x: i32, y: i32| ((y + 7) * GRID as i32 + x + 7) as usize;
                    c.pixels = paint(|x, y| bytes[at(x, y)] == b'1');
                }
            }
            "attackRainbow" => a.rainbow = flag(value, a.rainbow),
            "hudRainbow" => u.rainbow = flag(value, u.rainbow),
            "hudClockSeconds" => u.clock_seconds = flag(value, u.clock_seconds),
            "hudClockHalf" => u.clock_half = flag(value, u.clock_half),
            "hudCpsRight" => u.cps_right = flag(value, u.cps_right),
            "hudKeysClicks" => u.keys_clicks = flag(value, u.keys_clicks),
            "hudKeysColour" => {
                u.keys_colour = Colour::parse(value)
                    .filter(|c| *c != Colour::Inverted)
                    .unwrap_or(u.keys_colour)
            }
            "crosshair" => c.custom = flag(value, c.custom),
            "crosshairShape" => c.shape = Shape::parse(value).unwrap_or(c.shape),
            "crosshairSize" => c.size = num(value, SIZES, c.size),
            "crosshairGap" => c.gap = num(value, GAPS, c.gap),
            "crosshairThickness" => c.thickness = num(value, THICKNESSES, c.thickness),
            "crosshairColour" => c.colour = Colour::parse(value).unwrap_or(c.colour),
            "crosshairOutline" => c.outline = flag(value, c.outline),
            "crosshairDot" => c.dot = flag(value, c.dot),
            "crosshairHover" => {
                c.hover = match value {
                    "off" => None,
                    v => Colour::parse(v).or(c.hover),
                }
            }
            "attack" => a.custom = flag(value, a.custom),
            "attackStyle" => a.style = AttackStyle::parse(value).unwrap_or(a.style),
            "attackSize" => a.size = num(value, ATTACK_SIZES, a.size),
            "attackDistance" => a.distance = num(value, ATTACK_DISTANCES, a.distance),
            "attackColour" => a.colour = Colour::parse(value).unwrap_or(a.colour),
            "attackReady" => {
                a.ready = match value {
                    "off" => None,
                    v => Colour::parse(v).or(a.ready),
                }
            }
            "attackOpacity" => a.opacity = num(value, OPACITIES, a.opacity),
            "attackTrack" => a.track = flag(value, a.track),
            "attackAlways" => a.always = flag(value, a.always),
            "outlineRainbow" => o.rainbow = flag(value, o.rainbow),
            "hitRainbow" => h.rainbow = flag(value, h.rainbow),
            "outline" => o.custom = flag(value, o.custom),
            "outlineColour" => o.colour = Colour::parse(value).unwrap_or(o.colour),
            "outlineOpacity" => o.opacity = num(value, OPACITIES, o.opacity),
            "outlineThickness" => o.thickness = num(value, OUTLINE_THICKNESSES, o.thickness),
            "outlineFill" => {
                o.fill = match value {
                    "off" => None,
                    v => Colour::parse(v).or(o.fill),
                }
            }
            "hit" => h.custom = flag(value, h.custom),
            "hitColour" => h.colour = Colour::parse(value).unwrap_or(h.colour),
            "hitOpacity" => h.opacity = num(value, HIT_OPACITIES, h.opacity),
            "hudArmour" => u.armour = flag(value, u.armour),
            "hudArmourCorner" => u.armour_corner = Corner::parse(value, u.armour_corner),
            "hudArmourPercent" => u.armour_percent = flag(value, u.armour_percent),
            "hudEffects" => u.effects = flag(value, u.effects),
            "hudEffectsCorner" => u.effects_corner = Corner::parse(value, u.effects_corner),
            "hudHeld" => u.held = flag(value, u.held),
            "hudHeldCorner" => u.held_corner = Corner::parse(value, u.held_corner),
            "hudBackground" => u.background = flag(value, u.background),
            "hudOpacity" => u.opacity = num(value, HUD_OPACITIES, u.opacity),
            "hudTextColour" => {
                u.text = Colour::parse(value)
                    .filter(|c| *c != Colour::Inverted)
                    .unwrap_or(u.text)
            }
            "hudShadow" => u.shadow = flag(value, u.shadow),
            "hudPlace" => self.layout.parse(value),
            "hudEditorKey" if value.starts_with("key.") => self.editor_key = value.to_owned(),
            "hudPing" => u.ping = flag(value, u.ping),
            "hudPingCorner" => u.ping_corner = Corner::parse(value, u.ping_corner),
            "hudCoords" => u.coords = flag(value, u.coords),
            "hudCoordsCorner" => u.coords_corner = Corner::parse(value, u.coords_corner),
            "hudServer" => u.server = flag(value, u.server),
            "hudServerCorner" => u.server_corner = Corner::parse(value, u.server_corner),
            "hudCombo" => u.combo = flag(value, u.combo),
            "hudComboCorner" => u.combo_corner = Corner::parse(value, u.combo_corner),
            "hudFps" => u.fps = flag(value, u.fps),
            "hudFpsCorner" => u.fps_corner = Corner::parse(value, u.fps_corner),
            "hudCps" => u.cps = flag(value, u.cps),
            "hudCpsCorner" => u.cps_corner = Corner::parse(value, u.cps_corner),
            "hudKeys" => u.keys = flag(value, u.keys),
            "hudKeysCorner" => u.keys_corner = Corner::parse(value, u.keys_corner),
            "hudClock" => u.clock = flag(value, u.clock),
            "hudClockCorner" => u.clock_corner = Corner::parse(value, u.clock_corner),
            "hudReach" => u.reach = flag(value, u.reach),
            "hudReachCorner" => u.reach_corner = Corner::parse(value, u.reach_corner),
            "hudSpeed" => u.speed = flag(value, u.speed),
            "hudSpeedCorner" => u.speed_corner = Corner::parse(value, u.speed_corner),
            "numericEnchants" => t.numeric_enchants = flag(value, t.numeric_enchants),
            "lowFire" => t.fire_lower = num(value, FIRE_LOWER, t.fire_lower),
            "shieldSize" => t.shield_size = num(value, SHIELD_SIZES, t.shield_size),
            "totemSize" => t.totem_size = num(value, TOTEM_SIZES, t.totem_size),
            "glintColour" => {
                t.glint = match value {
                    "off" => None,
                    v => Colour::parse(v).or(t.glint),
                }
            }
            "clearWater" => t.clear_water = flag(value, t.clear_water),
            "clearLava" => t.clear_lava = flag(value, t.clear_lava),
            "sneakSnap" => t.sneak_snap = flag(value, t.sneak_snap),
            "legacyCrouchPose" => t.legacy_crouch_pose = flag(value, t.legacy_crouch_pose),
            "chatTimestamps" => self.chat.timestamps = flag(value, self.chat.timestamps),
            "chatCompact" => self.chat.compact = flag(value, self.chat.compact),
            "chatCopy" => self.chat.copy = flag(value, self.chat.copy),
            "chatSearch" => self.chat.search = flag(value, self.chat.search),
            "combatFeel" => match value {
                "legacy" => self.combat.legacy = true,
                "modern" => self.combat.legacy = false,
                _ => {}
            },
            "combatIndicator" => self.combat.indicator = flag(value, self.combat.indicator),
            "combatSounds" => self.combat.sounds = flag(value, self.combat.sounds),
            "combatRules" => self.combat.rules = flag(value, self.combat.rules),
            "viewTime" => {
                t.time = match value {
                    "off" => None,
                    v => ViewTime::parse(v).or(t.time),
                }
            }
            "viewWeather" => {
                t.weather = match value {
                    "off" => None,
                    v => ViewWeather::parse(v).or(t.weather),
                }
            }
            _ => return false,
        }
        true
    }
    /// The PvP lines of `horizon-extras.txt`.
    pub fn serialize(&self, out: &mut String) {
        use std::fmt::Write;
        let off_or = |c: Option<Colour>| c.map_or_else(|| "off".to_owned(), Colour::saved);
        let a = &self.attack;
        let _ = write!(
            out,
            "attack:{}\nattackStyle:{}\nattackSize:{}\nattackDistance:{}\nattackColour:{}\nattackReady:{}\nattackOpacity:{}\nattackTrack:{}\nattackAlways:{}\noutlineRainbow:{}\nhitRainbow:{}\n",
            a.custom,
            a.style.name(),
            a.size,
            a.distance,
            a.colour.saved(),
            off_or(a.ready),
            a.opacity,
            a.track,
            a.always,
            self.outline.rainbow,
            self.hit.rainbow,
        );
        let c = &self.crosshair;
        let _ = write!(
            out,
            "crosshair:{}\ncrosshairShape:{}\ncrosshairSize:{}\ncrosshairGap:{}\ncrosshairThickness:{}\ncrosshairColour:{}\ncrosshairOutline:{}\ncrosshairDot:{}\ncrosshairHover:{}\n",
            c.custom,
            c.shape.name(),
            c.size,
            c.gap,
            c.thickness,
            c.colour.saved(),
            c.outline,
            c.dot,
            off_or(c.hover),
        );
        let pixels: String = (0..GRID * GRID)
            .map(|i| match c.pixels[i / GRID] >> (i % GRID) & 1 {
                1 => '1',
                _ => '0',
            })
            .collect();
        let _ = write!(
            out,
            "{LOOK_KEY}:gold\ncrosshairOpacity:{}\ncrosshairRainbow:{}\ncrosshairPixels:{pixels}\nattackRainbow:{}\n",
            c.opacity, c.rainbow, a.rainbow,
        );
        let (o, h) = (&self.outline, &self.hit);
        let _ = write!(
            out,
            "outline:{}\noutlineColour:{}\noutlineOpacity:{}\noutlineThickness:{}\noutlineFill:{}\nhit:{}\nhitColour:{}\nhitOpacity:{}\n",
            o.custom,
            o.colour.saved(),
            o.opacity,
            o.thickness,
            off_or(o.fill),
            h.custom,
            h.colour.saved(),
            h.opacity,
        );
        let u = &self.hud;
        let _ = write!(
            out,
            "hudArmour:{}\nhudArmourCorner:{}\nhudArmourPercent:{}\nhudEffects:{}\nhudEffectsCorner:{}\nhudHeld:{}\nhudHeldCorner:{}\nhudBackground:{}\n",
            u.armour,
            u.armour_corner.name(),
            u.armour_percent,
            u.effects,
            u.effects_corner.name(),
            u.held,
            u.held_corner.name(),
            u.background,
        );
        let _ = write!(
            out,
            "hudPing:{}\nhudPingCorner:{}\nhudCoords:{}\nhudCoordsCorner:{}\nhudServer:{}\nhudServerCorner:{}\nhudCombo:{}\nhudComboCorner:{}\n",
            u.ping,
            u.ping_corner.name(),
            u.coords,
            u.coords_corner.name(),
            u.server,
            u.server_corner.name(),
            u.combo,
            u.combo_corner.name(),
        );
        let _ = write!(
            out,
            "hudFps:{}\nhudFpsCorner:{}\nhudCps:{}\nhudCpsCorner:{}\nhudKeys:{}\nhudKeysCorner:{}\n",
            u.fps,
            u.fps_corner.name(),
            u.cps,
            u.cps_corner.name(),
            u.keys,
            u.keys_corner.name(),
        );
        let _ = write!(
            out,
            "hudClock:{}\nhudClockCorner:{}\nhudReach:{}\nhudReachCorner:{}\nhudSpeed:{}\nhudSpeedCorner:{}\n",
            u.clock,
            u.clock_corner.name(),
            u.reach,
            u.reach_corner.name(),
            u.speed,
            u.speed_corner.name(),
        );
        let _ = write!(
            out,
            "hudOpacity:{}\nhudTextColour:{}\nhudShadow:{}\n",
            u.opacity,
            u.text.saved(),
            u.shadow,
        );
        let _ = write!(
            out,
            "hudRainbow:{}\nhudClockSeconds:{}\nhudClockHalf:{}\nhudCpsRight:{}\nhudKeysClicks:{}\nhudKeysColour:{}\n",
            u.rainbow,
            u.clock_seconds,
            u.clock_half,
            u.cps_right,
            u.keys_clicks,
            u.keys_colour.saved(),
        );
        self.layout.serialize(out);
        let _ = writeln!(out, "hudEditorKey:{}", self.editor_key);
        let t = &self.tweaks;
        let _ = write!(
            out,
            "numericEnchants:{}\nlowFire:{}\nshieldSize:{}\ntotemSize:{}\nglintColour:{}\nclearWater:{}\nclearLava:{}\nsneakSnap:{}\nlegacyCrouchPose:{}\n",
            t.numeric_enchants,
            t.fire_lower,
            t.shield_size,
            t.totem_size,
            off_or(t.glint),
            t.clear_water,
            t.clear_lava,
            t.sneak_snap,
            t.legacy_crouch_pose,
        );
        // After the options it switches: an explicit switch wins over what they suggest.
        let _ = write!(
            out,
            "overlayPumpkin:{}\noverlaySnow:{}\noverlayPortal:{}\noverlays:{}\n",
            t.pumpkin, t.powder_snow, t.portal, t.overlays,
        );
        let _ = write!(
            out,
            "viewTime:{}\nviewWeather:{}\n",
            t.time.map_or("off", ViewTime::name),
            t.weather.map_or("off", ViewWeather::name),
        );
        let c = &self.chat;
        let _ = write!(
            out,
            "chatTimestamps:{}\nchatCompact:{}\nchatCopy:{}\nchatSearch:{}\n",
            c.timestamps, c.compact, c.copy, c.search,
        );
        let c = &self.combat;
        let feel = if c.legacy { "legacy" } else { "modern" };
        let _ = write!(
            out,
            "combatFeel:{feel}\ncombatIndicator:{}\ncombatSounds:{}\ncombatRules:{}\n",
            c.indicator, c.sounds, c.rules
        );
    }
}

/// The official mods the PvP preset turns on when they are installed: the FPS counter and the
/// keystrokes with clicks per second.
pub const PRESET_MODS: [&str; 2] = ["fps_overlay", "keystrokes"];
/// Fire overlay's place under the PvP preset (percent of its height down).
const PRESET_FIRE_LOWER: u8 = 40;
/// The PvP preset: the custom crosshair, the armour and effects widgets, vanilla's toggle sprint
/// and toggle sneak, lower fire, and the FPS and keystrokes mods when installed. It only turns
/// things on; each keeps its own settings, so it can be undone option by option.
pub fn apply_preset(s: &mut crate::settings::Settings) {
    let p = &mut s.extras.pvp;
    p.crosshair.custom = true;
    p.hud.armour = true;
    p.hud.effects = true;
    p.tweaks.overlays = true;
    if p.tweaks.fire_lower == 0 {
        p.tweaks.fire_lower = PRESET_FIRE_LOWER;
    }
    s.toggle_sprint = true;
    s.toggle_crouch = true;
    for id in PRESET_MODS {
        s.mods.turn_on(id);
    }
}

/// The options of the PvP & HUD page: each one's id (its language keys are `horizon.pvp.<id>`
/// and `horizon.pvp.<id>.tooltip`), English caption and description (en_us.json has the same
/// text; a test keeps them equal).
macro_rules! opts {
    ($($name:ident, $id:literal, $caption:literal, $description:literal;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Opt { $($name),* }
        impl Opt {
            pub const ALL: &'static [Opt] = &[$(Opt::$name),*];
            pub fn caption_key(self) -> &'static str {
                match self { $(Opt::$name => concat!("horizon.pvp", ".", $id)),* }
            }
            pub fn description_key(self) -> &'static str {
                match self { $(Opt::$name => concat!("horizon.pvp", ".", $id, ".tooltip")),* }
            }
            pub fn caption(self) -> &'static str {
                match self { $(Opt::$name => $caption),* }
            }
            pub fn description(self) -> &'static str {
                match self { $(Opt::$name => $description),* }
            }
        }
    };
}
opts! {
    Crosshair, "crosshair", "Crosshair",
        "Draws your own crosshair instead of vanilla's. Its first settings look like vanilla's.";
    CrosshairShape, "crosshair_shape", "Shape", "A cross, a T, an X, a circle, brackets, only a dot, or the one you paint.";
    CrosshairSize, "crosshair_size", "Size", "The length of each arm, in GUI pixels.";
    CrosshairGap, "crosshair_gap", "Gap", "The empty space in the middle.";
    CrosshairThickness, "crosshair_thickness", "Thickness", "How wide each line is.";
    CrosshairColour, "crosshair_colour", "Colour",
        "Inverted shows the colour under it inverted, as vanilla's crosshair does.";
    CrosshairOutline, "crosshair_outline", "Outline", "A thin black edge, so it shows on any background.";
    CrosshairDot, "crosshair_dot", "Centre dot", "A dot in the middle of the crosshair.";
    CrosshairHover, "crosshair_hover", "Colour on entities",
        "Another colour while the crosshair is over a mob or a player you could hit, as vanilla's attack indicator knows it.";
    CrosshairOpacity, "crosshair_opacity", "Opacity", "How solid the crosshair is. Inverted is always solid.";
    CrosshairRainbow, "crosshair_rainbow", "Rainbow", "The crosshair goes through every colour.";
    Attack, "attack", "Attack indicator",
        "Shows how far your attack has charged, at the crosshair, in place of vanilla's indicator.";
    AttackStyle, "attack_style", "Style", "A bar under the crosshair, a ring around it, or the percentage.";
    AttackSize, "attack_size", "Size", "How big the indicator is.";
    AttackDistance, "attack_distance", "Distance", "How far from the crosshair the indicator sits.";
    AttackColour, "attack_colour", "Colour", "The colour while the attack charges.";
    AttackReady, "attack_ready", "Colour when ready", "Another colour once the attack is fully charged.";
    AttackOpacity, "attack_opacity", "Opacity", "How solid the indicator is.";
    AttackTrack, "attack_track", "Dark track", "A dark track behind the indicator, so it shows on any background.";
    AttackAlways, "attack_always", "Stay when ready", "Keeps the indicator on screen while the attack is charged.";
    AttackRainbow, "attack_rainbow", "Rainbow", "The indicator goes through every colour.";
    Outline, "outline", "Block outline", "Changes the outline around the block you look at.";
    OutlineColour, "outline_colour", "Colour", "The outline's colour. Black at 40% is vanilla's.";
    OutlineOpacity, "outline_opacity", "Opacity", "How solid the outline is.";
    OutlineThickness, "outline_thickness", "Thickness", "The outline's width, in times vanilla's.";
    OutlineFill, "outline_fill", "Fill", "Tints the faces of the block you look at, lightly.";
    OutlineRainbow, "outline_rainbow", "Rainbow", "The outline goes through every colour.";
    Hit, "hit", "Hit colour",
        "Changes the colour mobs and players flash when they are hurt. Red at 30% is vanilla's.";
    HitColour, "hit_colour", "Colour", "The colour hurt mobs and players flash.";
    HitOpacity, "hit_opacity", "Opacity", "How much of the colour covers them.";
    HitRainbow, "hit_rainbow", "Rainbow", "The hit colour goes through every colour.";
    HudArmour, "hud_armour", "Armour",
        "The armour you wear, head first, with how many uses each piece has left.";
    HudArmourCorner, "hud_armour_corner", "Armour corner", "Where the armour shows.";
    HudArmourPercent, "hud_armour_percent", "Durability in %",
        "Uses left as a percent of the piece's maximum instead of a number.";
    HudEffects, "hud_effects", "Effects",
        "Your effects with their names, levels and time left, in place of the icons at the top right.";
    HudEffectsCorner, "hud_effects_corner", "Effects corner", "Where the effects show.";
    HudHeld, "hud_held", "Held item count",
        "How many of the item in your hand your inventory holds; arrows with a bow or crossbow.";
    HudHeldCorner, "hud_held_corner", "Held count corner", "Where the count shows.";
    HudPing, "hud_ping", "Ping", "The latency the server reports for you, in milliseconds. Multiplayer only.";
    HudPingCorner, "hud_ping_corner", "Ping corner", "Where the ping shows.";
    HudCoords, "hud_coords", "Coordinates",
        "Your block position and the direction you face, as F3 shows them. Hidden when the world or server reduces F3.";
    HudCoordsCorner, "hud_coords_corner", "Coordinates corner", "Where the coordinates show.";
    HudServer, "hud_server", "Server address", "The address of the server you play on. Multiplayer only.";
    HudServerCorner, "hud_server_corner", "Server corner", "Where the address shows.";
    HudCombo, "hud_combo", "Combo counter",
        "Hits in a row the server confirmed, until you are hurt or 3 seconds pass without one.";
    HudComboCorner, "hud_combo_corner", "Combo corner", "Where the combo shows.";
    HudFps, "hud_fps", "FPS", "Frames drawn in the last second.";
    HudFpsCorner, "hud_fps_corner", "FPS corner", "Where the FPS shows.";
    HudCps, "hud_cps", "Clicks per second", "Your left and right clicks in the last second.";
    HudCpsCorner, "hud_cps_corner", "CPS corner", "Where the clicks per second show.";
    HudKeys, "hud_keys", "Keystrokes",
        "Your movement keys, mouse buttons and jump, lit while you hold them, with clicks per second.";
    HudKeysCorner, "hud_keys_corner", "Keystrokes corner", "Where the keystrokes show.";
    HudClock, "hud_clock", "Clock", "Your computer's time.";
    HudClockCorner, "hud_clock_corner", "Clock corner", "Where the clock shows.";
    HudReach, "hud_reach", "Reach",
        "How far from your eyes your last hit landed, for 3 seconds. It only measures: your reach stays vanilla's.";
    HudReachCorner, "hud_reach_corner", "Reach corner", "Where the reach shows.";
    HudSpeed, "hud_speed", "Speed", "How fast you move across the ground, in blocks per second.";
    HudSpeedCorner, "hud_speed_corner", "Speed corner", "Where the speed shows.";
    HudBackground, "hud_background", "Widget backgrounds", "A dark box behind each widget.";
    HudOpacity, "hud_opacity", "Background opacity", "How dark the boxes behind the widgets are.";
    HudTextColour, "hud_text_colour", "Text colour",
        "The widgets' text colour. Durability keeps its green to red.";
    HudShadow, "hud_shadow", "Text shadow", "A shadow under the widgets' text, as vanilla's HUD text has.";
    HudRainbow, "hud_rainbow", "Rainbow text", "The widgets' text goes through every colour.";
    HudClockSeconds, "hud_clock_seconds", "Seconds", "The clock shows seconds.";
    HudClockHalf, "hud_clock_half", "12 hours", "The clock counts to 12, with AM and PM.";
    HudCpsRight, "hud_cps_right", "Right clicks", "Shows the right button's clicks beside the left one's.";
    HudKeysClicks, "hud_keys_clicks", "Clicks per second", "Shows your clicks per second under the mouse buttons.";
    HudKeysColour, "hud_keys_colour", "Colour when held", "The box of a key while you hold it.";
    HudEditorKey, "hud_editor_key", "HUD editor key",
        "Opens the HUD editor from the game. Click, then press a key; Escape unbinds it.";
    NumericEnchants, "numeric_enchants", "Enchantment levels as numbers",
        "Tooltips and the enchanting table show Sharpness 5 instead of Sharpness V.";
    Overlays, "overlays", "Overlays",
        "Everything that covers your view: fire, shield, totem, enchantment glint, pumpkin, powder snow, portal, water and lava.";
    OverlayPumpkin, "overlay_pumpkin", "Pumpkin", "How much of the carved pumpkin's overlay shows. 100% is vanilla's.";
    OverlaySnow, "overlay_snow", "Powder snow", "How much of the frost at the edges shows. 100% is vanilla's.";
    OverlayPortal, "overlay_portal", "Portal", "How much of the nether portal's overlay shows. 100% is vanilla's.";
    OverlayVignette, "overlay_vignette", "Dark edges", "The dark edges of the screen, as in the video settings.";
    OverlayDistortion, "overlay_distortion", "Distortion", "How far nausea and portals bend the view.";
    Fullbright, "fullbright", "Fullbright", "Everything is as bright as by day. A server can hold it off.";
    DynamicLights, "dynamic_lights", "Dynamic lights", "Torches and other light sources light the ground while you hold them.";
    NoBlockParticles, "no_block_particles", "No breaking particles", "Leaves out the particles of a block you mine or break.";
    AutoReconnect, "auto_reconnect", "Auto reconnect", "Joins a server again when the connection was lost.";
    ChatAnimation, "chat_animation", "Smooth chat", "New messages slide in.";
    SkinLayers, "skin_layers", "3D skins", "The outer layer of skins has depth.";
    ToggleSprint, "toggle_sprint", "Toggle sprint", "Press sprint once and keep sprinting.";
    ToggleSneak, "toggle_sneak", "Toggle sneak", "Press sneak once and stay sneaking.";
    HurtTilt, "hurt_tilt", "Hurt camera", "How far the view tilts when you are hit. 0% keeps it still.";
    Bobbing, "bobbing", "View bobbing", "The view moves with your steps.";
    EntityShadows, "entity_shadows", "Entity shadows", "The round shadows under mobs, players and items. Off also keeps their shadows out of shader packs, which is much faster on full servers.";
    FovEffects, "fov_effects", "FOV effects", "How much sprinting, bows and speed change your field of view.";
    Fov, "fov", "Field of view", "How wide you see, in degrees.";
    Zoom, "zoom", "Zoom", "Brings far things near while you hold the key.";
    ZoomKey, "zoom_key", "Zoom key", "Click for the next key. Hold it in the game to zoom.";
    ZoomLevel, "zoom_level", "Zoom strength", "How many times nearer things come.";
    ZoomScroll, "zoom_scroll", "Zoom with the mouse wheel", "Turn the wheel while you zoom to get nearer or further away.";
    Freelook, "freelook", "Freelook", "Look around you without turning, while you hold the key.";
    FreelookKey, "freelook_key", "Freelook key", "Click for the next key. Hold it in the game to look around.";
    FireLower, "fire_lower", "Lower fire",
        "Moves the flames you see while burning down, so they cover less of the screen.";
    ShieldSize, "shield_size", "Shield size", "The size of the shield in your hand, in first person.";
    TotemSize, "totem_size", "Totem animation size",
        "The size of the totem that fills the screen when it saves you.";
    GlintColour, "glint_colour", "Enchantment glint colour",
        "The colour of the shimmer on enchanted items and armour. Off is vanilla's purple.";
    ClearWater, "clear_water", "Clear water",
        "Under water, see as far as vanilla lets you after 30 seconds there, from the start.";
    ClearLava, "clear_lava", "Clear lava",
        "In lava, see as far as vanilla's Fire Resistance lets you, without the effect.";
    SneakSnap, "sneak_snap", "Snap camera on sneak",
        "Sneaking moves your view down at once instead of easing, as in 1.8.9.";
    LegacyCrouchPose, "legacy_crouch_pose", "1.8 crouch pose",
        "In third person, a crouching model bends as in 1.8.9: the legs rise and the head drops only a little, instead of the body sinking.";
    ViewTime, "view_time", "Time of day",
        "The time of day you see: the sky and its light only. The world's time goes on and nothing is sent to the server.";
    ViewWeather, "view_weather", "Weather",
        "The weather you see: rain, its light and fog only. The world's weather goes on and nothing is sent to the server.";
    ChatTimestamps, "chat_timestamps", "Timestamps", "The time each message came in, before it.";
    ChatCompact, "chat_compact", "Compact chat",
        "A message repeated in a row shows once, with how many times it came: (x3).";
    ChatCopy, "chat_copy", "Copy on click",
        "Clicking a message in the open chat copies its text, unless the click does something else.";
    ChatSearch, "chat_search", "Chat search",
        "Ctrl+F in the open chat: what you type shows only the messages holding it. Enter or Ctrl+F again stops.";
    CombatFeel, "combat_feel", "Combat feel",
        "Legacy draws fights as 1.8.9 did: the item in your hand, its swing, eating, the bow and a sword held up while you hold use, without the dip after each hit or the attack indicator. Only the look: what you send a server stays the same.";
    CombatIndicator, "combat_indicator", "Attack indicator in Legacy",
        "Keeps the attack indicator under Legacy, which 1.8.9 didn't have.";
    CombatSounds, "combat_sounds", "1.8 hit sounds",
        "Under Legacy, leaves out the attack sounds 1.9 added (strong, weak, sweep, critical...). Hurt sounds stay.";
    CombatRules, "combat_rules", "1.8 combat in worlds you host",
        "Single player and the worlds you open to LAN fight by 1.8.9's rules: no attack cooldown or sweep, 1.8 weapon damage, Strength, Sharpness and critical hits. Servers you join keep their own rules.";
}
/// The PvP & HUD page: headers (language keys) and options.
pub fn rows() -> Vec<Result<Opt, &'static str>> {
    use Opt::*;
    let mut rows = vec![Err("horizon.pvp.header.crosshair")];
    rows.extend(
        [
            Crosshair,
            CrosshairShape,
            CrosshairSize,
            CrosshairGap,
            CrosshairThickness,
            CrosshairColour,
            CrosshairOutline,
            CrosshairDot,
            CrosshairHover,
            CrosshairOpacity,
            CrosshairRainbow,
        ]
        .map(Ok),
    );
    rows.push(Err("horizon.pvp.header.attack"));
    rows.extend(
        [
            Attack,
            AttackStyle,
            AttackSize,
            AttackDistance,
            AttackColour,
            AttackReady,
            AttackOpacity,
            AttackTrack,
            AttackAlways,
            AttackRainbow,
        ]
        .map(Ok),
    );
    rows.push(Err("horizon.pvp.header.outline"));
    rows.extend(
        [
            Outline,
            OutlineColour,
            OutlineOpacity,
            OutlineThickness,
            OutlineFill,
            OutlineRainbow,
        ]
        .map(Ok),
    );
    rows.push(Err("horizon.pvp.header.hit"));
    rows.extend([Hit, HitColour, HitOpacity, HitRainbow].map(Ok));
    rows.push(Err("horizon.pvp.header.hud"));
    rows.extend(
        [
            HudArmour,
            HudArmourCorner,
            HudArmourPercent,
            HudEffects,
            HudEffectsCorner,
            HudHeld,
            HudHeldCorner,
            HudPing,
            HudPingCorner,
            HudCoords,
            HudCoordsCorner,
            HudServer,
            HudServerCorner,
            HudCombo,
            HudComboCorner,
            HudFps,
            HudFpsCorner,
            HudCps,
            HudCpsCorner,
            HudCpsRight,
            HudKeys,
            HudKeysCorner,
            HudKeysClicks,
            HudKeysColour,
            HudClock,
            HudClockCorner,
            HudClockSeconds,
            HudClockHalf,
            HudReach,
            HudReachCorner,
            HudSpeed,
            HudSpeedCorner,
            HudBackground,
            HudOpacity,
            HudTextColour,
            HudShadow,
            HudRainbow,
            HudEditorKey,
        ]
        .map(Ok),
    );
    rows.push(Err("horizon.pvp.header.items"));
    rows.push(Ok(NumericEnchants));
    rows.push(Err("horizon.pvp.header.visual"));
    rows.extend(
        [
            Overlays,
            FireLower,
            ShieldSize,
            TotemSize,
            GlintColour,
            OverlayPumpkin,
            OverlaySnow,
            OverlayPortal,
            ClearWater,
            ClearLava,
            SneakSnap,
            LegacyCrouchPose,
        ]
        .map(Ok),
    );
    rows.push(Err("horizon.pvp.header.view"));
    rows.extend([ViewTime, ViewWeather].map(Ok));
    rows.push(Err("horizon.pvp.header.chat"));
    rows.extend([ChatTimestamps, ChatCompact, ChatCopy, ChatSearch].map(Ok));
    rows.push(Err("horizon.pvp.header.combat"));
    rows.extend([CombatFeel, CombatIndicator, CombatSounds, CombatRules].map(Ok));
    rows
}
/// The settings the game keeps elsewhere, as modules ([`Play`]); the options page has them on its
/// own pages, so [`rows`] leaves them out.
pub const PLAY: [Opt; 15] = [
    Opt::Zoom,
    Opt::Freelook,
    Opt::ToggleSprint,
    Opt::ToggleSneak,
    Opt::Fullbright,
    Opt::Fov,
    Opt::FovEffects,
    Opt::HurtTilt,
    Opt::Bobbing,
    Opt::DynamicLights,
    Opt::SkinLayers,
    Opt::EntityShadows,
    Opt::NoBlockParticles,
    Opt::ChatAnimation,
    Opt::AutoReconnect,
];
impl Opt {
    /// The switch this option belongs to.
    pub fn parent(self) -> Option<Opt> {
        use Opt::*;
        match self {
            Crosshair | Outline | Hit | Attack => None,
            AttackStyle | AttackSize | AttackDistance | AttackColour | AttackReady
            | AttackOpacity | AttackTrack | AttackAlways | AttackRainbow => Some(Attack),
            OutlineColour | OutlineOpacity | OutlineThickness | OutlineFill | OutlineRainbow => {
                Some(Outline)
            }
            HitColour | HitOpacity | HitRainbow => Some(Hit),
            HudArmour | HudEffects | HudHeld | HudPing | HudCoords | HudServer | HudCombo
            | HudFps | HudCps | HudKeys | HudClock | HudReach | HudSpeed | HudBackground
            | HudTextColour | HudShadow | HudRainbow | HudEditorKey | NumericEnchants => None,
            HudCpsRight => Some(HudCps),
            HudKeysClicks | HudKeysColour => Some(HudKeys),
            HudClockSeconds | HudClockHalf => Some(HudClock),
            HudOpacity => Some(HudBackground),
            HudFpsCorner => Some(HudFps),
            HudCpsCorner => Some(HudCps),
            HudKeysCorner => Some(HudKeys),
            HudClockCorner => Some(HudClock),
            HudReachCorner => Some(HudReach),
            HudSpeedCorner => Some(HudSpeed),
            FireLower | ShieldSize | TotemSize | GlintColour | ClearWater | ClearLava
            | OverlayPumpkin | OverlaySnow | OverlayPortal | OverlayVignette
            | OverlayDistortion => Some(Overlays),
            Overlays | SneakSnap | LegacyCrouchPose => None,
            ZoomKey | ZoomLevel | ZoomScroll => Some(Zoom),
            FreelookKey => Some(Freelook),
            opt if PLAY.contains(&opt) => None,
            ViewTime | ViewWeather => None,
            ChatTimestamps | ChatCompact | ChatCopy | ChatSearch => None,
            CombatFeel | CombatIndicator | CombatSounds | CombatRules => None,
            HudPingCorner => Some(HudPing),
            HudCoordsCorner => Some(HudCoords),
            HudServerCorner => Some(HudServer),
            HudComboCorner => Some(HudCombo),
            HudArmourCorner | HudArmourPercent => Some(HudArmour),
            HudEffectsCorner => Some(HudEffects),
            HudHeldCorner => Some(HudHeld),
            _ => Some(Crosshair),
        }
    }
    pub fn switch(self, p: &Pvp) -> Option<bool> {
        let c = &p.crosshair;
        Some(match self {
            Opt::Crosshair => c.custom,
            Opt::CrosshairOutline => c.outline,
            Opt::CrosshairDot => c.dot,
            Opt::Outline => p.outline.custom,
            Opt::Hit => p.hit.custom,
            Opt::HitRainbow => p.hit.rainbow,
            Opt::OutlineRainbow => p.outline.rainbow,
            Opt::CrosshairRainbow => c.rainbow,
            Opt::AttackRainbow => p.attack.rainbow,
            Opt::HudRainbow => p.hud.rainbow,
            Opt::HudClockSeconds => p.hud.clock_seconds,
            Opt::HudClockHalf => p.hud.clock_half,
            Opt::HudCpsRight => p.hud.cps_right,
            Opt::HudKeysClicks => p.hud.keys_clicks,
            Opt::Overlays => p.tweaks.overlays,
            Opt::OverlayVignette => p.play.vignette,
            Opt::Zoom => p.play.zoom,
            Opt::ZoomScroll => p.play.zoom_scroll,
            Opt::Freelook => p.play.freelook,
            Opt::Fullbright => p.play.fullbright,
            Opt::DynamicLights => p.play.dynamic_lights,
            Opt::NoBlockParticles => p.play.no_block_particles,
            Opt::AutoReconnect => p.play.auto_reconnect,
            Opt::ChatAnimation => p.play.chat_animation,
            Opt::SkinLayers => p.play.skin_layers,
            Opt::ToggleSprint => p.play.toggle_sprint,
            Opt::ToggleSneak => p.play.toggle_sneak,
            Opt::Bobbing => p.play.bobbing,
            Opt::EntityShadows => p.play.entity_shadows,
            Opt::Attack => p.attack.custom,
            Opt::AttackTrack => p.attack.track,
            Opt::AttackAlways => p.attack.always,
            Opt::HudArmour => p.hud.armour,
            Opt::HudArmourPercent => p.hud.armour_percent,
            Opt::HudEffects => p.hud.effects,
            Opt::HudHeld => p.hud.held,
            Opt::HudBackground => p.hud.background,
            Opt::HudShadow => p.hud.shadow,
            Opt::HudPing => p.hud.ping,
            Opt::HudCoords => p.hud.coords,
            Opt::HudServer => p.hud.server,
            Opt::HudCombo => p.hud.combo,
            Opt::HudFps => p.hud.fps,
            Opt::HudCps => p.hud.cps,
            Opt::HudKeys => p.hud.keys,
            Opt::HudClock => p.hud.clock,
            Opt::HudReach => p.hud.reach,
            Opt::HudSpeed => p.hud.speed,
            Opt::NumericEnchants => p.tweaks.numeric_enchants,
            Opt::ClearWater => p.tweaks.clear_water,
            Opt::ClearLava => p.tweaks.clear_lava,
            Opt::SneakSnap => p.tweaks.sneak_snap,
            Opt::LegacyCrouchPose => p.tweaks.legacy_crouch_pose,
            Opt::ChatTimestamps => p.chat.timestamps,
            Opt::ChatCompact => p.chat.compact,
            Opt::ChatCopy => p.chat.copy,
            Opt::ChatSearch => p.chat.search,
            Opt::CombatIndicator => p.combat.indicator,
            Opt::CombatSounds => p.combat.sounds,
            Opt::CombatRules => p.combat.rules,
            _ => return None,
        })
    }
    /// The value its button shows, for the options that aren't switches.
    pub fn value(self, p: &Pvp) -> Option<String> {
        let c = &p.crosshair;
        Some(match self {
            Opt::CrosshairShape => c.shape.label(),
            Opt::CrosshairSize => c.size.to_string(),
            Opt::CrosshairGap => c.gap.to_string(),
            Opt::CrosshairThickness => c.thickness.to_string(),
            Opt::CrosshairColour => c.colour.label(),
            Opt::CrosshairHover => match c.hover {
                Some(colour) => colour.label(),
                None => crate::lang::get_or("Off", "Off"),
            },
            Opt::CrosshairOpacity => format!("{}%", c.opacity),
            Opt::HudKeysColour => p.hud.keys_colour.label(),
            Opt::OverlayPumpkin => format!("{}%", p.tweaks.pumpkin),
            Opt::OverlaySnow => format!("{}%", p.tweaks.powder_snow),
            Opt::OverlayPortal => format!("{}%", p.tweaks.portal),
            Opt::OverlayDistortion => format!("{}%", p.play.distortion),
            Opt::HurtTilt => format!("{}%", p.play.hurt_tilt),
            Opt::FovEffects => format!("{}%", p.play.fov_effects),
            Opt::Fov => format!("{}°", p.play.fov),
            Opt::ZoomLevel => format!("{}x", p.play.zoom_level),
            Opt::ZoomKey | Opt::FreelookKey => {
                let key = if self == Opt::ZoomKey {
                    p.play.zoom_key
                } else {
                    p.play.freelook_key
                };
                let key = key.and_then(|i| ZOOM_KEYS.get(usize::from(i)));
                key.map_or_else(
                    || "?".into(),
                    |key| crate::keybinds::display_name(key).plain(),
                )
            }
            Opt::OutlineColour => p.outline.colour.label(),
            Opt::OutlineOpacity => format!("{}%", p.outline.opacity),
            Opt::OutlineThickness => format!("{}x", p.outline.thickness),
            Opt::OutlineFill => match p.outline.fill {
                Some(colour) => colour.label(),
                None => crate::lang::get_or("Off", "Off"),
            },
            Opt::HitColour => p.hit.colour.label(),
            Opt::AttackStyle => p.attack.style.label(),
            Opt::AttackSize => format!("{}%", p.attack.size),
            Opt::AttackDistance => p.attack.distance.to_string(),
            Opt::AttackColour => p.attack.colour.label(),
            Opt::AttackReady => match p.attack.ready {
                Some(colour) => colour.label(),
                None => crate::lang::get_or("Off", "Off"),
            },
            Opt::AttackOpacity => format!("{}%", p.attack.opacity),
            Opt::HitOpacity => format!("{}%", p.hit.opacity),
            Opt::HudArmourCorner => corner_label(p.hud.armour_corner),
            Opt::HudEffectsCorner => corner_label(p.hud.effects_corner),
            Opt::HudHeldCorner => corner_label(p.hud.held_corner),
            Opt::HudPingCorner => corner_label(p.hud.ping_corner),
            Opt::HudCoordsCorner => corner_label(p.hud.coords_corner),
            Opt::HudServerCorner => corner_label(p.hud.server_corner),
            Opt::HudComboCorner => corner_label(p.hud.combo_corner),
            Opt::HudFpsCorner => corner_label(p.hud.fps_corner),
            Opt::HudCpsCorner => corner_label(p.hud.cps_corner),
            Opt::HudKeysCorner => corner_label(p.hud.keys_corner),
            Opt::HudClockCorner => corner_label(p.hud.clock_corner),
            Opt::HudReachCorner => corner_label(p.hud.reach_corner),
            Opt::HudSpeedCorner => corner_label(p.hud.speed_corner),
            Opt::HudOpacity => format!("{}%", p.hud.opacity),
            Opt::HudTextColour => p.hud.text.label(),
            Opt::HudEditorKey => crate::keybinds::display_name(&p.editor_key).plain(),
            Opt::FireLower => match p.tweaks.fire_lower {
                0 => crate::lang::get_or("Off", "Off"),
                v => format!("{v}%"),
            },
            Opt::ShieldSize => format!("{}%", p.tweaks.shield_size),
            Opt::TotemSize => format!("{}%", p.tweaks.totem_size),
            Opt::GlintColour => match p.tweaks.glint {
                Some(colour) => colour.label(),
                None => crate::lang::get_or("Off", "Off"),
            },
            Opt::CombatFeel => match p.combat.legacy {
                true => crate::lang::get_or("horizon.pvp.combat_feel.legacy", "Legacy (1.8.9)"),
                false => crate::lang::get_or("horizon.pvp.combat_feel.modern", "Modern"),
            },
            Opt::ViewTime => p.tweaks.time.map_or_else(world_label, ViewTime::label),
            Opt::ViewWeather => p
                .tweaks
                .weather
                .map_or_else(world_label, ViewWeather::label),
            _ => return None,
        })
    }
    /// A number the module menu shows as a slider: where it is kept, its bounds and its step.
    fn number(self, p: &mut Pvp) -> Option<(&mut u8, (u8, u8), u8)> {
        let c = &mut p.crosshair;
        Some(match self {
            Opt::CrosshairSize => (&mut c.size, SIZES, 1),
            Opt::CrosshairGap => (&mut c.gap, GAPS, 1),
            Opt::CrosshairThickness => (&mut c.thickness, THICKNESSES, 1),
            Opt::CrosshairOpacity => (&mut c.opacity, OPACITIES, 5),
            Opt::OverlayPumpkin => (&mut p.tweaks.pumpkin, PERCENT, 5),
            Opt::OverlaySnow => (&mut p.tweaks.powder_snow, PERCENT, 5),
            Opt::OverlayPortal => (&mut p.tweaks.portal, PERCENT, 5),
            Opt::OverlayDistortion => (&mut p.play.distortion, PERCENT, 5),
            Opt::HurtTilt => (&mut p.play.hurt_tilt, PERCENT, 5),
            Opt::FovEffects => (&mut p.play.fov_effects, PERCENT, 5),
            Opt::Fov => (&mut p.play.fov, FOVS, 1),
            Opt::ZoomLevel => (&mut p.play.zoom_level, ZOOM_LEVELS, 1),
            Opt::AttackSize => (&mut p.attack.size, ATTACK_SIZES, 5),
            Opt::AttackDistance => (&mut p.attack.distance, ATTACK_DISTANCES, 1),
            Opt::AttackOpacity => (&mut p.attack.opacity, OPACITIES, 5),
            Opt::OutlineOpacity => (&mut p.outline.opacity, OPACITIES, 5),
            Opt::OutlineThickness => (&mut p.outline.thickness, OUTLINE_THICKNESSES, 1),
            Opt::HitOpacity => (&mut p.hit.opacity, HIT_OPACITIES, 5),
            Opt::HudOpacity => (&mut p.hud.opacity, HUD_OPACITIES, 5),
            Opt::FireLower => (&mut p.tweaks.fire_lower, FIRE_LOWER, 5),
            Opt::ShieldSize => (&mut p.tweaks.shield_size, SHIELD_SIZES, 5),
            Opt::TotemSize => (&mut p.tweaks.totem_size, TOTEM_SIZES, 5),
            _ => return None,
        })
    }
    /// Where a slider's knob is, 0 to 1; `None` for an option without one.
    pub fn slider(self, p: &Pvp) -> Option<f32> {
        let mut p = p.clone();
        let (v, (lo, hi), _) = self.number(&mut p)?;
        Some(f32::from(*v - lo) / f32::from(hi - lo))
    }
    /// Moves a slider's knob, onto the nearest step.
    pub fn slide(self, p: &mut Pvp, to: f32) {
        if let Some((v, (lo, hi), by)) = self.number(p) {
            let steps = (f32::from(hi - lo) * to.clamp(0.0, 1.0) / f32::from(by)).round() as u8;
            *v = lo.saturating_add(steps.saturating_mul(by)).min(hi);
        }
    }
    /// Whether the option is a colour, and whether it can be off.
    pub fn is_colour(self) -> Option<bool> {
        Some(match self {
            Opt::CrosshairColour
            | Opt::AttackColour
            | Opt::OutlineColour
            | Opt::HitColour
            | Opt::HudKeysColour
            | Opt::HudTextColour => false,
            Opt::CrosshairHover | Opt::AttackReady | Opt::OutlineFill | Opt::GlintColour => true,
            _ => return None,
        })
    }
    pub fn colour(self, p: &Pvp) -> Option<Colour> {
        match self {
            Opt::CrosshairColour => Some(p.crosshair.colour),
            Opt::CrosshairHover => p.crosshair.hover,
            Opt::AttackColour => Some(p.attack.colour),
            Opt::AttackReady => p.attack.ready,
            Opt::OutlineColour => Some(p.outline.colour),
            Opt::OutlineFill => p.outline.fill,
            Opt::HitColour => Some(p.hit.colour),
            Opt::HudTextColour => Some(p.hud.text),
            Opt::HudKeysColour => Some(p.hud.keys_colour),
            Opt::GlintColour => p.tweaks.glint,
            _ => None,
        }
    }
    /// Sets a colour; `None` turns one off that can be.
    pub fn set_colour(self, p: &mut Pvp, to: Option<Colour>) {
        match self {
            Opt::CrosshairHover => p.crosshair.hover = to,
            Opt::AttackReady => p.attack.ready = to,
            Opt::OutlineFill => p.outline.fill = to,
            Opt::GlintColour => p.tweaks.glint = to,
            _ => {
                let Some(to) = to else { return };
                match self {
                    Opt::CrosshairColour => p.crosshair.colour = to,
                    Opt::AttackColour => p.attack.colour = to,
                    Opt::OutlineColour => p.outline.colour = to,
                    Opt::HitColour => p.hit.colour = to,
                    Opt::HudTextColour => p.hud.text = to,
                    Opt::HudKeysColour => p.hud.keys_colour = to,
                    _ => {}
                }
            }
        }
    }
    /// Back to what it is on a new install.
    pub fn reset(self, p: &mut Pvp) {
        let mut fresh = Pvp::default();
        if self.is_colour().is_some() {
            self.set_colour(p, self.colour(&fresh));
        } else if let Some((from, ..)) = self.number(&mut fresh) {
            let from = *from;
            if let Some((v, ..)) = self.number(p) {
                *v = from;
            }
        } else {
            // Switches and short lists: round until it fits.
            for _ in 0..16 {
                if self.switch(p) == self.switch(&fresh) && self.value(p) == self.value(&fresh) {
                    break;
                }
                self.cycle(p, false);
            }
        }
    }
    /// A click; `back` (right button, wheel up) goes the other way.
    pub fn cycle(self, p: &mut Pvp, back: bool) {
        // The percentages and degrees with nothing of their own below.
        if matches!(
            self,
            Opt::CrosshairOpacity
                | Opt::OverlayPumpkin
                | Opt::OverlaySnow
                | Opt::OverlayPortal
                | Opt::OverlayDistortion
                | Opt::HurtTilt
                | Opt::FovEffects
                | Opt::Fov
        ) {
            if let Some((v, bounds, _)) = self.number(p) {
                *v = step_by(*v, bounds, 10, back);
            }
            return;
        }
        let g = &mut p.play;
        let c = &mut p.crosshair;
        let (o, h, u) = (&mut p.outline, &mut p.hit, &mut p.hud);
        let (t, a) = (&mut p.tweaks, &mut p.attack);
        let corner = |c: Corner| step(&Corner::ALL, c, back);
        // Off, then every solid colour.
        let solid_or_off = |v: Option<Colour>| {
            let all = [None]
                .into_iter()
                .chain(Colour::ALL[1..].iter().copied().map(Some));
            step(&all.collect::<Vec<_>>(), v, back)
        };
        match self {
            Opt::Crosshair => c.custom = !c.custom,
            Opt::CrosshairShape => c.shape = step(&Shape::ALL, c.shape, back),
            Opt::CrosshairSize => c.size = step_num(c.size, SIZES.0, SIZES.1, back),
            Opt::CrosshairGap => c.gap = step_num(c.gap, GAPS.0, GAPS.1, back),
            Opt::CrosshairThickness => {
                c.thickness = step_num(c.thickness, THICKNESSES.0, THICKNESSES.1, back)
            }
            Opt::CrosshairColour => c.colour = c.colour.step(back),
            Opt::CrosshairOutline => c.outline = !c.outline,
            Opt::CrosshairDot => c.dot = !c.dot,
            Opt::CrosshairHover => {
                // Off, then every colour.
                let all: Vec<Option<Colour>> = std::iter::once(None)
                    .chain(Colour::ALL.into_iter().map(Some))
                    .collect();
                c.hover = step(&all, c.hover, back);
            }
            Opt::Outline => o.custom = !o.custom,
            Opt::OutlineColour => o.colour = o.colour.step_solid(back),
            Opt::OutlineOpacity => o.opacity = step_by(o.opacity, OPACITIES, 10, back),
            Opt::OutlineThickness => {
                o.thickness = step_by(o.thickness, OUTLINE_THICKNESSES, 1, back)
            }
            Opt::OutlineFill => o.fill = solid_or_off(o.fill),
            Opt::Hit => h.custom = !h.custom,
            Opt::HitRainbow => h.rainbow = !h.rainbow,
            Opt::OutlineRainbow => o.rainbow = !o.rainbow,
            Opt::Attack => a.custom = !a.custom,
            Opt::CrosshairRainbow => c.rainbow = !c.rainbow,
            Opt::AttackRainbow => a.rainbow = !a.rainbow,
            Opt::HudRainbow => u.rainbow = !u.rainbow,
            Opt::HudClockSeconds => u.clock_seconds = !u.clock_seconds,
            Opt::HudClockHalf => u.clock_half = !u.clock_half,
            Opt::HudCpsRight => u.cps_right = !u.cps_right,
            Opt::HudKeysClicks => u.keys_clicks = !u.keys_clicks,
            Opt::HudKeysColour => u.keys_colour = u.keys_colour.step_solid(back),
            Opt::Overlays => t.overlays = !t.overlays,
            Opt::OverlayVignette => g.vignette = !g.vignette,
            Opt::Zoom => g.zoom = !g.zoom,
            Opt::ZoomScroll => g.zoom_scroll = !g.zoom_scroll,
            Opt::Freelook => g.freelook = !g.freelook,
            Opt::FreelookKey => {
                let all: Vec<u8> = (0..ZOOM_KEYS.len() as u8).collect();
                g.freelook_key = Some(step(&all, g.freelook_key.unwrap_or(7), back));
            }
            Opt::ZoomLevel => {
                g.zoom_level = step_by(g.zoom_level, ZOOM_LEVELS, 1, back);
            }
            Opt::ZoomKey => {
                let all: Vec<u8> = (0..ZOOM_KEYS.len() as u8).collect();
                g.zoom_key = Some(step(&all, g.zoom_key.unwrap_or(0), back));
            }
            Opt::Fullbright => g.fullbright = !g.fullbright,
            Opt::DynamicLights => g.dynamic_lights = !g.dynamic_lights,
            Opt::NoBlockParticles => g.no_block_particles = !g.no_block_particles,
            Opt::AutoReconnect => g.auto_reconnect = !g.auto_reconnect,
            Opt::ChatAnimation => g.chat_animation = !g.chat_animation,
            Opt::SkinLayers => g.skin_layers = !g.skin_layers,
            Opt::ToggleSprint => g.toggle_sprint = !g.toggle_sprint,
            Opt::ToggleSneak => g.toggle_sneak = !g.toggle_sneak,
            Opt::Bobbing => g.bobbing = !g.bobbing,
            Opt::EntityShadows => g.entity_shadows = !g.entity_shadows,
            // Above, through `number`.
            Opt::CrosshairOpacity
            | Opt::OverlayPumpkin
            | Opt::OverlaySnow
            | Opt::OverlayPortal
            | Opt::OverlayDistortion
            | Opt::HurtTilt
            | Opt::FovEffects
            | Opt::Fov => {}
            Opt::AttackStyle => a.style = step(&AttackStyle::ALL, a.style, back),
            Opt::AttackSize => a.size = step_by(a.size, ATTACK_SIZES, 10, back),
            Opt::AttackDistance => a.distance = step_by(a.distance, ATTACK_DISTANCES, 2, back),
            Opt::AttackColour => a.colour = a.colour.step_solid(back),
            Opt::AttackReady => a.ready = solid_or_off(a.ready),
            Opt::AttackOpacity => a.opacity = step_by(a.opacity, OPACITIES, 10, back),
            Opt::AttackTrack => a.track = !a.track,
            Opt::AttackAlways => a.always = !a.always,
            Opt::HitColour => h.colour = h.colour.step_solid(back),
            Opt::HitOpacity => h.opacity = step_by(h.opacity, HIT_OPACITIES, 10, back),
            Opt::HudArmour => u.armour = !u.armour,
            Opt::HudArmourCorner => u.armour_corner = corner(u.armour_corner),
            Opt::HudArmourPercent => u.armour_percent = !u.armour_percent,
            Opt::HudEffects => u.effects = !u.effects,
            Opt::HudEffectsCorner => u.effects_corner = corner(u.effects_corner),
            Opt::HudHeld => u.held = !u.held,
            Opt::HudHeldCorner => u.held_corner = corner(u.held_corner),
            Opt::HudBackground => u.background = !u.background,
            Opt::HudOpacity => u.opacity = step_by(u.opacity, HUD_OPACITIES, 10, back),
            Opt::HudTextColour => u.text = u.text.step_solid(back),
            Opt::HudShadow => u.shadow = !u.shadow,
            // Bound through the controls' key capture (`Item::key_name`).
            Opt::HudEditorKey => {}
            Opt::HudPing => u.ping = !u.ping,
            Opt::HudPingCorner => u.ping_corner = corner(u.ping_corner),
            Opt::HudCoords => u.coords = !u.coords,
            Opt::HudCoordsCorner => u.coords_corner = corner(u.coords_corner),
            Opt::HudServer => u.server = !u.server,
            Opt::HudServerCorner => u.server_corner = corner(u.server_corner),
            Opt::HudCombo => u.combo = !u.combo,
            Opt::HudComboCorner => u.combo_corner = corner(u.combo_corner),
            Opt::HudFps => u.fps = !u.fps,
            Opt::HudFpsCorner => u.fps_corner = corner(u.fps_corner),
            Opt::HudCps => u.cps = !u.cps,
            Opt::HudCpsCorner => u.cps_corner = corner(u.cps_corner),
            Opt::HudKeys => u.keys = !u.keys,
            Opt::HudKeysCorner => u.keys_corner = corner(u.keys_corner),
            Opt::HudClock => u.clock = !u.clock,
            Opt::HudClockCorner => u.clock_corner = corner(u.clock_corner),
            Opt::HudReach => u.reach = !u.reach,
            Opt::HudReachCorner => u.reach_corner = corner(u.reach_corner),
            Opt::HudSpeed => u.speed = !u.speed,
            Opt::HudSpeedCorner => u.speed_corner = corner(u.speed_corner),
            Opt::NumericEnchants => p.tweaks.numeric_enchants = !p.tweaks.numeric_enchants,
            Opt::FireLower => t.fire_lower = step_by(t.fire_lower, FIRE_LOWER, 10, back),
            Opt::ShieldSize => t.shield_size = step_by(t.shield_size, SHIELD_SIZES, 10, back),
            Opt::TotemSize => t.totem_size = step_by(t.totem_size, TOTEM_SIZES, 25, back),
            Opt::GlintColour => t.glint = solid_or_off(t.glint),
            Opt::ClearWater => t.clear_water = !t.clear_water,
            Opt::ClearLava => t.clear_lava = !t.clear_lava,
            Opt::SneakSnap => t.sneak_snap = !t.sneak_snap,
            Opt::LegacyCrouchPose => t.legacy_crouch_pose = !t.legacy_crouch_pose,
            Opt::ViewTime => {
                let all: Vec<_> = std::iter::once(None)
                    .chain(ViewTime::ALL.map(Some))
                    .collect();
                t.time = step(&all, t.time, back);
            }
            Opt::ChatTimestamps => p.chat.timestamps = !p.chat.timestamps,
            Opt::ChatCompact => p.chat.compact = !p.chat.compact,
            Opt::ChatCopy => p.chat.copy = !p.chat.copy,
            Opt::ChatSearch => p.chat.search = !p.chat.search,
            Opt::CombatFeel => p.combat.legacy = !p.combat.legacy,
            Opt::CombatIndicator => p.combat.indicator = !p.combat.indicator,
            Opt::CombatSounds => p.combat.sounds = !p.combat.sounds,
            Opt::CombatRules => p.combat.rules = !p.combat.rules,
            Opt::ViewWeather => {
                let all: Vec<_> = std::iter::once(None)
                    .chain(ViewWeather::ALL.map(Some))
                    .collect();
                t.weather = step(&all, t.weather, back);
            }
        }
    }
}

#[cfg(test)]
mod tests;
