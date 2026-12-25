//! The HUD editor (`docs/pvp.md`): the PvP & HUD widgets on the game, each in a frame the
//! player drags anywhere (snapping to the screen's edges and middle and to the other
//! widgets), resizes with the wheel and sends back to its corner with a right click; Reset
//! and Done in the middle. Opened from the PvP & HUD page or the module menu. Nothing here
//! reaches the server.
use super::{Game, Screen};
use horizon_client::{
    hud::HudBatch,
    module_menu::{self, ModuleMenu, Outcome},
    options_ui::Event,
    pvp::Play,
    pvp_hud::{self, Layout, Place, WidgetId},
    ui,
};
use winit::keyboard::KeyCode;

#[derive(Default)]
pub(super) struct HudEditor {
    /// The widget held, and where the cursor took it from its top left corner.
    drag: Option<(WidgetId, f32, f32)>,
    /// The lines the dragged box snapped to: a vertical one at x, a horizontal one at y.
    guides: (Option<f32>, Option<f32>),
    /// Opened from the PvP & HUD page: Done goes back there.
    from_options: bool,
    /// Blossom's module menu, over the game in place of the editor.
    menu: Option<ModuleMenu>,
    /// The menu the editor was opened from: Done goes back to it.
    behind: Option<ModuleMenu>,
    /// Reset and Done as last drawn, in GUI pixels.
    buttons: [[f32; 4]; 2],
}

impl Game<'_> {
    /// Opens the editor over the game, from the page (`from_options`) or the key.
    pub(super) fn open_hud_editor(&mut self, from_options: bool) {
        if self.player.is_none() || self.title.is_some() {
            return;
        }
        self.set_screen(Screen::HudEditor);
        if self.screen != Screen::HudEditor {
            // A mod's `screen_opening` answered.
            return;
        }
        self.native_input.mappings.release_all();
        self.keys.clear();
        self.pvp.editor = Some(HudEditor {
            from_options,
            ..HudEditor::default()
        });
        self.capture(false);
    }
    /// The options are saved, and the active profile follows them.
    fn save_modules(&mut self) {
        self.read_play();
        self.settings.save(&Self::options_path());
        if let Some(e) = &mut self.pvp.editor
            && let Some(menu) = e.menu.as_mut().or(e.behind.as_mut())
        {
            menu.saved(&self.settings.extras.pvp);
        }
    }
    /// The module menu's copy of the settings kept elsewhere, as they are now.
    fn read_play(&mut self) {
        self.settings.extras.pvp.play = Play::of(&self.settings);
    }
    /// What the menu changed in that copy goes to the settings themselves, applied as on the
    /// options pages.
    fn write_play(&mut self) {
        let play = self.settings.extras.pvp.play;
        if play.put(&mut self.settings)
            && let Err(e) = self.handle_option_events(vec![Event::Changed])
        {
            log::warn!("Blossom: a module's setting is not applied: {e}");
        }
    }
    /// The module menu, while it is open.
    fn module_menu(&mut self) -> Option<&mut ModuleMenu> {
        if self.screen != Screen::HudEditor {
            return None;
        }
        self.pvp.editor.as_mut()?.menu.as_mut()
    }
    /// Characters for the module menu's search or a profile's name; false when it has no text.
    pub(super) fn module_menu_type(&mut self, text: &str) -> bool {
        self.module_menu().is_some_and(|menu| menu.type_text(text))
    }
    /// A key press while the module menu is open, with the characters it types; true: the menu
    /// took it. The menu's own key closes it unless a text was begun.
    pub(super) fn module_menu_key(&mut self, key: KeyCode, text: Option<&str>) -> bool {
        let own = horizon_client::keybinds::key_name(key)
            .is_some_and(|name| name == self.settings.extras.pvp.editor_key);
        let whole = self.modifiers.control_key();
        let Some(menu) = self.module_menu() else {
            return false;
        };
        match key {
            KeyCode::Backspace => menu.erase(whole),
            KeyCode::Enter | KeyCode::NumpadEnter => menu.enter(),
            _ if own && !menu.typing() => false,
            _ if whole => false,
            _ => text.is_some_and(|text| menu.type_text(text)),
        }
    }
    /// Joined a server: the profile that names its address loads.
    pub(super) fn load_server_profile(&mut self) {
        let Some(address) = self.last_server.address().map(str::to_owned) else {
            return;
        };
        let mut store = module_menu::profiles::Store::open(&Self::options_path());
        let Some(slot) = store.for_server(&address).filter(|s| store.active != Some(*s)) else {
            return;
        };
        self.read_play();
        if store.load(slot, &mut self.settings.extras.pvp) {
            self.write_play();
            self.settings.save(&Self::options_path());
            let name = store.get(slot).map_or("", |p| &p.name);
            let line = horizon_client::lang::tr("blossom.profiles.loaded", &[&name]);
            self.show_action_bar(horizon_client::text::Text::literal(line));
        }
    }
    pub(super) fn close_hud_editor(&mut self) {
        self.save_modules();
        if let Some(e) = &mut self.pvp.editor {
            if let Some(menu) = e.behind.take() {
                e.menu = Some(menu);
                e.drag = None;
                e.guides = (None, None);
                return;
            }
            if e.menu.as_mut().is_some_and(ModuleMenu::back) {
                return;
            }
        }
        self.leave_hud_editor();
    }
    /// Closes the editor and the menu, wherever they are.
    fn leave_hud_editor(&mut self) {
        if self.pvp.editor.as_ref().is_some_and(|e| e.from_options) {
            self.open_options_at(false, horizon_client::options_ui::Page::Pvp);
        } else {
            self.set_screen(Screen::Playing);
        }
        if self.screen == Screen::HudEditor {
            // A mod's `screen_opening` kept the editor.
            return;
        }
        self.pvp.editor = None;
        if self.screen == Screen::Playing {
            self.capture(true);
        }
    }
    /// The editor key, from the game.
    pub(super) fn hud_editor_key_press(&mut self, name: &str) -> bool {
        if self.settings.extras.pvp.editor_key != name || name == "key.keyboard.unknown" {
            return false;
        }
        // Blossom: the module menu; the HUD editor is one of its buttons. The key closes it too.
        match self.screen {
            Screen::Playing => {
                self.open_hud_editor(false);
                if let Some(e) = &mut self.pvp.editor {
                    e.menu = Some(ModuleMenu::open(&Self::options_path()));
                }
                self.screen == Screen::HudEditor
            }
            Screen::HudEditor => {
                self.save_modules();
                self.leave_hud_editor();
                true
            }
            _ => false,
        }
    }
    /// Whether the HUD draws the editor's stand-ins for widgets that have nothing to show.
    pub(super) fn hud_editing(&self) -> bool {
        self.screen == Screen::HudEditor
            && self.pvp.editor.as_ref().is_none_or(|e| e.menu.is_none())
    }
    /// The topmost widget under the cursor.
    fn widget_under_cursor(&self) -> Option<(WidgetId, [f32; 4])> {
        let (cx, cy) = self.cursor.input();
        self.pvp
            .boxes
            .iter()
            .rev()
            .copied()
            .find(|(_, [x, y, w, h])| cx >= *x && cx < x + w && cy >= *y && cy < y + h)
    }
    pub(super) fn draw_hud_editor(&mut self, batch: &mut HudBatch) {
        self.draw_screen_phase(batch, horizon_client::screen_draw::RenderPhase::Background);
        let cursor = self.cursor.pixel();
        self.read_play();
        if let Some(menu) = self.pvp.editor.as_mut().and_then(|e| e.menu.as_mut()) {
            let mut ui = horizon_client::ui_theme::Ui::new(&self.gui.atlas, batch, cursor);
            menu.draw(&mut ui, &self.settings.extras.pvp);
            ui.finish();
            self.draw_screen_phase(batch, horizon_client::screen_draw::RenderPhase::Foreground);
            return;
        }
        let held = self.pvp.editor.as_ref().and_then(|e| e.drag).map(|d| d.0);
        let hot = held.or(self.widget_under_cursor().map(|(id, _)| id));
        let boxes = self.pvp.boxes.iter();
        let widgets: Vec<_> = boxes.map(|&(id, at)| (at, Some(id) == hot)).collect();
        let guides = self.pvp.editor.as_ref().map_or((None, None), |e| e.guides);
        let mut ui = horizon_client::ui_theme::Ui::new(&self.gui.atlas, batch, cursor);
        let buttons = module_menu::draw_editor(&mut ui, &widgets, guides);
        ui.finish();
        if let Some(e) = &mut self.pvp.editor {
            e.buttons = buttons;
        }
        self.draw_screen_phase(batch, horizon_client::screen_draw::RenderPhase::Foreground);
    }
    /// A press: a button, else the widget under the cursor (right button: back to its corner).
    pub(super) fn hud_editor_press(&mut self, right: bool) {
        let cursor = self.cursor.input();
        self.read_play();
        if let Some(e) = &mut self.pvp.editor
            && let Some(menu) = &mut e.menu
        {
            let outcome = menu.press(cursor, right, &mut self.settings.extras.pvp);
            if outcome == Outcome::MoveHud {
                e.behind = e.menu.take();
            }
            if outcome != Outcome::Nothing {
                self.audio.play_button_click();
            }
            match outcome {
                Outcome::Changed => {
                    self.write_play();
                    self.save_modules();
                }
                Outcome::Close => {
                    self.save_modules();
                    self.leave_hud_editor();
                }
                _ => {}
            }
            return;
        }
        let buttons = self.pvp.editor.as_ref().map_or([[0.0; 4]; 2], |e| e.buttons);
        let on = buttons.iter().position(|[x, y, w, h]| ui::hovered(cursor, *x, *y, *w, *h));
        if let Some(i) = on.filter(|_| !right) {
            self.audio.play_button_click();
            if i == 0 {
                self.settings.extras.pvp.layout = Layout::default();
                self.settings.save(&Self::options_path());
            } else {
                self.close_hud_editor();
            }
            return;
        }
        let Some((id, [x, y, _, _])) = self.widget_under_cursor() else {
            return;
        };
        if right {
            *self.settings.extras.pvp.layout.get_mut(id) = Place::default();
            self.settings.save(&Self::options_path());
        } else if let Some(e) = &mut self.pvp.editor {
            e.drag = Some((id, cursor.0 - x, cursor.1 - y));
        }
    }
    /// The cursor moved: the held widget follows, snapping to edges near it.
    pub(super) fn hud_editor_drag(&mut self) {
        let cursor = self.cursor.input();
        self.read_play();
        if let Some(menu) = self.pvp.editor.as_mut().and_then(|e| e.menu.as_mut()) {
            menu.drag(cursor, &mut self.settings.extras.pvp);
            self.write_play();
            return;
        }
        let Some((id, dx, dy)) = self.pvp.editor.as_ref().and_then(|e| e.drag) else {
            return;
        };
        let Some(&(_, [_, _, w, h])) = self.pvp.boxes.iter().find(|(b, _)| *b == id) else {
            return;
        };
        let screen = self.gui_size();
        let others = || self.pvp.boxes.iter().filter(|(b, _)| *b != id);
        let xs: Vec<(f32, f32)> = others().map(|(_, r)| (r[0], r[2])).collect();
        let ys: Vec<(f32, f32)> = others().map(|(_, r)| (r[1], r[3])).collect();
        let (x, gx) = pvp_hud::snap(cursor.0 - dx, w, screen.0, &xs);
        let (y, gy) = pvp_hud::snap(cursor.1 - dy, h, screen.1, &ys);
        let at = pvp_hud::to_fractions((x, y), (w, h), screen);
        self.settings.extras.pvp.layout.get_mut(id).at = Some(at);
        if let Some(e) = &mut self.pvp.editor {
            e.guides = (gx, gy);
        }
    }
    pub(super) fn hud_editor_release(&mut self) {
        if let Some(menu) = self.pvp.editor.as_mut().and_then(|e| e.menu.as_mut()) {
            if menu.release() {
                self.save_modules();
            }
            return;
        }
        if let Some(e) = &mut self.pvp.editor
            && e.drag.take().is_some()
        {
            e.guides = (None, None);
            self.settings.save(&Self::options_path());
        }
    }
    /// The wheel over a widget resizes it by 10%.
    pub(super) fn hud_editor_scroll(&mut self, amount: f64) {
        if let Some(menu) = self.pvp.editor.as_mut().and_then(|e| e.menu.as_mut()) {
            menu.scroll(amount as f32);
            return;
        }
        let Some((id, _)) = self.widget_under_cursor() else {
            return;
        };
        let place = self.settings.extras.pvp.layout.get_mut(id);
        let (lo, hi) = pvp_hud::SCALES;
        place.scale = if amount > 0.0 {
            place.scale.saturating_add(10).min(hi)
        } else {
            place.scale.saturating_sub(10).max(lo)
        };
        self.settings.save(&Self::options_path());
    }
}
