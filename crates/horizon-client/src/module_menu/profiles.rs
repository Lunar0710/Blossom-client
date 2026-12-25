//! Module profiles: every module, its settings and the HUD's layout under a name, in a folder of
//! their own beside the game's options, and the menu's page for them. A profile can name a server
//! it loads on by itself.
use super::{Area, Field, GOLD, Hit, INK, INK_DARK, ModuleMenu, PAD, WHITE, active, icon, modules};
use crate::lang;
use crate::pvp::Pvp;
use crate::ui_theme::{Face, Ui};
use horizon_client_render::menu_style::hud_colour;
use std::path::{Path, PathBuf};

/// As many as the Java client keeps.
pub const SLOTS: usize = 10;
pub(super) const NAME: usize = 24;
pub(super) const SERVER: usize = 64;
const FOLDER: &str = "blossom-profiles";
const ACTIVE: &str = "active.txt";

#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub slot: usize,
    pub name: String,
    /// The server it loads on, lower case; empty for none.
    pub server: String,
    /// The modules' lines ([`Pvp::profile`]).
    text: String,
    /// How many modules it has on.
    on: usize,
}
fn count(p: &Pvp) -> usize {
    modules().iter().filter(|(_, o)| active(*o, p)).count()
}
/// One line, trimmed and cut to `most` characters.
fn clean(text: &str, most: usize) -> String {
    let one: String = text.chars().filter(|c| !c.is_control()).collect();
    one.trim().chars().take(most).collect()
}
/// An address without its port, lower case.
fn host(address: &str) -> String {
    let address = address.trim().to_lowercase();
    match address.rsplit_once(':') {
        Some((host, port)) if port.bytes().all(|b| b.is_ascii_digit()) => host.to_owned(),
        _ => address,
    }
}

/// The profiles on disk.
#[derive(Default)]
pub struct Store {
    dir: PathBuf,
    pub list: Vec<Profile>,
    /// The profile the modules follow.
    pub active: Option<usize>,
}
impl Store {
    /// The profiles beside the options file at `options`.
    pub fn open(options: &Path) -> Self {
        let dir = options.with_file_name(FOLDER);
        let read = |name: &str| std::fs::read_to_string(dir.join(name)).ok();
        let list: Vec<Profile> = (1..=SLOTS)
            .filter_map(|slot| Some(Self::parse(slot, &read(&Self::file(slot))?)))
            .collect();
        let active = read(ACTIVE)
            .and_then(|t| t.trim().parse().ok())
            .filter(|slot| list.iter().any(|p| p.slot == *slot));
        Self { dir, list, active }
    }
    fn file(slot: usize) -> String {
        format!("slot{slot}.txt")
    }
    fn parse(slot: usize, file: &str) -> Profile {
        let (mut name, mut server, mut text) = (String::new(), String::new(), String::new());
        for line in file.lines() {
            if let Some(v) = line.strip_prefix("name:") {
                name = clean(v, NAME);
            } else if let Some(v) = line.strip_prefix("server:") {
                server = clean(v, SERVER).to_lowercase();
            } else {
                text.push_str(line);
                text.push('\n');
            }
        }
        if name.is_empty() {
            name = lang::tr("blossom.profiles.name", &[&slot]);
        }
        let mut p = Pvp::default();
        p.read_profile(&text);
        let on = count(&p);
        Profile { slot, name, server, text, on }
    }
    fn write(&self, slot: usize) {
        let Some(p) = self.get(slot) else { return };
        let text = format!("name:{}\nserver:{}\n{}", p.name, p.server, p.text);
        let done = std::fs::create_dir_all(&self.dir)
            .and_then(|()| std::fs::write(self.dir.join(Self::file(slot)), text));
        if let Err(e) = done {
            log::warn!("Blossom: profile {slot} is not saved: {e}");
        }
    }
    fn follow_slot(&mut self, slot: Option<usize>) {
        self.active = slot;
        let text = slot.map_or_else(String::new, |s| s.to_string());
        if let Err(e) = std::fs::write(self.dir.join(ACTIVE), text) {
            log::warn!("Blossom: the active profile is not saved: {e}");
        }
    }
    pub fn get(&self, slot: usize) -> Option<&Profile> {
        self.list.iter().find(|p| p.slot == slot)
    }
    /// A new profile of what is set now, in the first free slot; it is the active one then.
    pub fn create(&mut self, p: &Pvp) -> Option<usize> {
        let slot = (1..=SLOTS).find(|s| self.get(*s).is_none())?;
        self.list.push(Profile {
            slot,
            name: lang::tr("blossom.profiles.name", &[&slot]),
            server: String::new(),
            text: p.profile(),
            on: count(p),
        });
        self.list.sort_by_key(|p| p.slot);
        self.write(slot);
        self.follow_slot(Some(slot));
        Some(slot)
    }
    /// What is set now goes into the active profile.
    pub fn follow(&mut self, p: &Pvp) {
        let Some(slot) = self.active else { return };
        let text = p.profile();
        let Some(profile) = self.list.iter_mut().find(|q| q.slot == slot) else {
            return;
        };
        if profile.text != text {
            (profile.text, profile.on) = (text, count(p));
            self.write(slot);
        }
    }
    pub fn load(&mut self, slot: usize, p: &mut Pvp) -> bool {
        // What was changed since goes to the one that is left.
        self.follow(p);
        let Some(profile) = self.get(slot) else {
            return false;
        };
        p.read_profile(&profile.text);
        self.follow_slot(Some(slot));
        true
    }
    pub fn delete(&mut self, slot: usize) {
        if let Err(e) = std::fs::remove_file(self.dir.join(Self::file(slot))) {
            log::warn!("Blossom: profile {slot} is not deleted: {e}");
        }
        self.list.retain(|p| p.slot != slot);
        if self.active == Some(slot) {
            self.follow_slot(None);
        }
    }
    pub(super) fn set(&mut self, field: Field, text: &str) {
        let (Field::Name(slot) | Field::Server(slot)) = field;
        let Some(p) = self.list.iter_mut().find(|p| p.slot == slot) else {
            return;
        };
        match field {
            Field::Name(_) => {
                let name = clean(text, NAME);
                if !name.is_empty() {
                    p.name = name;
                }
            }
            Field::Server(_) => p.server = clean(text, SERVER).to_lowercase(),
        }
        self.write(slot);
    }
    /// The profile for the server at `address`: its own address or the end of it, so
    /// `example.net` also fits `play.example.net`.
    pub fn for_server(&self, address: &str) -> Option<usize> {
        let at = host(address);
        let fits = |wanted: &str| {
            let wanted = host(wanted);
            let end = at.strip_suffix(&wanted);
            !wanted.is_empty() && end.is_some_and(|sub| sub.is_empty() || sub.ends_with('.'))
        };
        self.list.iter().find(|p| fits(&p.server)).map(|p| p.slot)
    }
}

const ROW: f32 = 58.0;
impl ModuleMenu {
    pub(super) fn draw_profiles(&mut self, ui: &mut Ui, panel: Area, close: Area) {
        let x = panel.x + PAD;
        let (ink, ash) = (hud_colour(INK, 255), hud_colour(super::ASH, 255));
        let title = lang::get_or("blossom.profiles.title", "Profiles");
        ui.text(Face::SemiBold, 21.0, x, panel.y + 15.0, ink, &title);
        let about = lang::get_or(
            "blossom.profiles.about",
            "Each one remembers all modules, their settings and your HUD.",
        );
        ui.text(Face::Regular, 13.0, x, panel.y + 48.0, ash, &about);
        let list = self.store.list.clone();
        if list.len() < SLOTS {
            let new = lang::get_or(
                "blossom.profiles.new",
                "New profile from the current settings",
            );
            self.pill(ui, close.x - 10.0, close.y, "plus", &new, Hit::NewProfile);
        } else {
            let full = lang::tr("blossom.profiles.full", &[&SLOTS]);
            let w = ui.measure(Face::Regular, 13.0, &full);
            ui.text_line(Face::Regular, 13.0, 30.0, close.x - 14.0 - w, close.y, ash, &full);
        }
        let top = panel.y + 78.0;
        let clip = Area::new(panel.x, top, panel.w, panel.h - 79.0);
        if list.is_empty() {
            let none = lang::get_or("blossom.profiles.none", "No profile yet.");
            ui.text(Face::Medium, 15.0, x, top + 10.0, ink, &none);
            let hint = lang::get_or(
                "blossom.profiles.none_hint",
                "Set your modules up as you like them, then save them as a profile.",
            );
            ui.text(Face::Regular, 13.0, x, top + 34.0, ash, &hint);
        }
        let start = ui.batch.vertices.len();
        for (i, p) in list.iter().enumerate() {
            let y = top + i as f32 * (ROW + 8.0) - self.scroll;
            self.profile(ui, p, Area::new(x, y, panel.w - 2.0 * PAD, ROW), clip);
        }
        ui.clip(start, clip.x, clip.y, clip.w, clip.h);
        self.scrollbar(ui, clip, list.len() as f32 * (ROW + 8.0) + PAD);
    }
    fn profile(&mut self, ui: &mut Ui, p: &Profile, a: Area, clip: Area) {
        if a.within(clip).h <= 0.0 {
            return;
        }
        let on = self.store.active == Some(p.slot);
        let hover = a.within(clip).has(ui.cursor);
        let face = if on { hud_colour(GOLD, 0x24) } else { hud_colour(0, 0x59) };
        ui.rounded(a.x, a.y, a.w, a.h, 10.0, face);
        let edge = match (on, hover) {
            (true, _) => hud_colour(GOLD, 0xC0),
            (_, true) => hud_colour(GOLD, 0x70),
            _ => hud_colour(WHITE, 0x18),
        };
        ui.border(a.x, a.y, a.w, a.h, 10.0, edge);
        let (ink, ash) = (hud_colour(INK, 255), hud_colour(super::ASH, 255));

        // From the right: delete, the server, the name, load.
        let mut right = a.x + a.w - 12.0;
        let y = a.y + (a.h - 30.0) / 2.0;
        if self.sure == Some(p.slot) {
            let sure = lang::get_or("blossom.profiles.sure", "Delete?");
            right = self.pill(ui, right, y, "trash", &sure, Hit::Delete(p.slot)) - 6.0;
        } else {
            let b = Area::new(right - 30.0, y, 30.0, 30.0);
            self.round_button(ui, b, "trash", Hit::Delete(p.slot));
            right = b.x - 6.0;
        }
        for (name, field) in [("globe", Field::Server(p.slot)), ("pencil", Field::Name(p.slot))] {
            let b = Area::new(right - 30.0, y, 30.0, 30.0);
            self.round_button(ui, b, name, Hit::Edit(field));
            right = b.x - 6.0;
        }
        if on {
            let label = lang::get_or("blossom.menu.on", "Active");
            let w = ui.measure(Face::SemiBold, 13.0, &label) + 28.0;
            ui.rounded(right - w, y, w, 30.0, 15.0, hud_colour(GOLD, 255));
            let c = hud_colour(INK_DARK, 255);
            ui.text_line(Face::SemiBold, 13.0, 30.0, right - w + 14.0, y, c, &label);
        } else {
            let label = lang::get_or("blossom.profiles.load", "Load");
            self.pill(ui, right, y, "", &label, Hit::Load(p.slot));
        }

        let x = a.x + 16.0;
        let editing = self.field.filter(|f| f.slot() == p.slot);
        if let Some(field) = editing {
            let b = Area::new(a.x + 10.0, a.y + 11.0, 300.0, 36.0);
            let hint = match field {
                Field::Name(_) => String::new(),
                Field::Server(_) => lang::get_or(
                    "blossom.profiles.server_hint",
                    "Server address, for example play.example.net",
                ),
            };
            let text = self.text.clone();
            self.text_box(ui, b, "", &text, &hint, true);
            return;
        }
        ui.text(Face::Medium, 15.0, x, a.y + 9.0, ink, &p.name);
        let mut line = lang::tr("blossom.profiles.count", &[&p.on]);
        if !p.server.is_empty() {
            let auto = lang::tr("blossom.profiles.auto", &[&p.server]);
            line = format!("{line} · {auto}");
        }
        ui.text(Face::Regular, 12.5, x, a.y + 33.0, ash, &line);
    }
    /// A field: an icon, its text with a blinking caret while it is typed in, else `hint`.
    pub(super) fn text_box(
        &self,
        ui: &mut Ui,
        a: Area,
        name: &str,
        text: &str,
        hint: &str,
        typing: bool,
    ) {
        let r = a.h / 2.0;
        ui.rounded(a.x, a.y, a.w, a.h, r, hud_colour(0, 0x70));
        let edge = if typing { hud_colour(GOLD, 0xD0) } else { hud_colour(WHITE, 0x26) };
        ui.border(a.x, a.y, a.w, a.h, r, edge);
        let mut x = a.x + 14.0;
        if !name.is_empty() {
            let c = if typing { GOLD } else { super::ASH };
            ui.icon(icon(name), x - 2.0, a.y + (a.h - 14.0) / 2.0, 14.0, hud_colour(c, 255));
            x += 20.0;
        }
        let room = a.x + a.w - 14.0 - x;
        if text.is_empty() {
            let size = ui.fit(Face::Regular, 13.0, hint, room);
            let c = hud_colour(super::ASH, 0xC0);
            ui.text_line(Face::Regular, size, a.h, x, a.y, c, hint);
        } else {
            let size = ui.fit(Face::Medium, 13.0, text, room);
            ui.text_line(Face::Medium, size, a.h, x, a.y, hud_colour(INK, 255), text);
            x += ui.measure(Face::Medium, size, text) + 1.0;
        }
        if typing && self.clock % 1.0 < 0.55 {
            ui.rounded(x, a.y + 8.0, 1.5, a.h - 16.0, 0.0, hud_colour(GOLD, 255));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pvp::Opt;

    #[test]
    fn profiles_are_kept_loaded_and_follow_what_changes() {
        let dir = std::env::temp_dir().join(format!("blossom-profiles-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let options = dir.join("options.txt");
        let mut p = Pvp::default();
        let mut store = Store::open(&options);
        Opt::HudFps.cycle(&mut p, false);
        let first = store.create(&p).unwrap();
        Opt::Crosshair.cycle(&mut p, false);
        store.follow(&p);
        let second = store.create(&p).unwrap();
        Opt::HudFps.cycle(&mut p, false);
        // Leaving the second takes its change along.
        assert!(store.load(first, &mut p));
        assert!(p.hud.fps && p.crosshair.custom);
        store.set(Field::Name(first), "  PvP \n");
        store.set(Field::Server(second), "Example.net:25565");
        let mut again = Store::open(&options);
        assert_eq!(again.active, Some(first));
        assert_eq!(again.get(first).unwrap().name, "PvP");
        assert!(again.load(second, &mut p) && !p.hud.fps);
        assert_eq!(again.for_server("play.example.net"), Some(second));
        assert_eq!(again.for_server("EXAMPLE.net:1"), Some(second));
        assert_eq!(again.for_server("notexample.net"), None);
        again.delete(second);
        assert_eq!((again.active, again.list.len()), (None, 1));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
