//! The window: menus and buttons, tabs, the writing and reading panes, the outline, the find
//! bar, and the dialogs.

use crate::find;
use crate::formatting::{self, Edit};
use crate::i18n::{self, Lang, Tr};
use crate::outline;
use crate::session::{self, RecoveredTab, Recovery, Settings, ThemeKind};
use eframe::egui::{
    self,
    text::{CCursor, CCursorRange},
    Key, KeyboardShortcut, Modifiers,
};
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};
use std::path::{Path, PathBuf};

/// Seconds between recovery copies of unsaved changes.
const AUTOSAVE_SECS: f64 = 3.0;
/// Size of the body text in the writing pane.
const EDITOR_FONT_SIZE: f32 = 15.0;
/// Width of the text column in distraction-free mode.
const FOCUS_COLUMN: f32 = 760.0;

/// Everything the menus, buttons and shortcuts can do.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    New,
    Open,
    Save,
    SaveAs,
    CloseTab(usize),
    SwitchTab(usize),
    NextTab,
    PrevTab,
    ExportHtml,
    OpenRecent(PathBuf),
    ClearRecent,
    Quit,
    Heading(usize),
    Bold,
    Italic,
    Strike,
    Link,
    Bullet,
    Numbered,
    Checklist,
    Quote,
    Picture,
    Table,
    CodeBlock,
    Separator,
    ToggleButtons,
    EditMode,
    ReaderMode,
    ToggleOutline,
    ToggleDistraction,
    ToggleSync,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    Find,
    Replace,
    FindNext,
    FindPrev,
    ReplaceOne,
    ReplaceAll,
    Escape,
    SetTheme(ThemeKind),
    SetLang(Lang),
    Help,
    JumpToLine(usize),
}

/// One open document.
pub struct Tab {
    /// Stable for the life of the tab: the editor's undo history and scroll position hang on it.
    pub id: u64,
    pub path: Option<PathBuf>,
    pub text: String,
    /// The text as it is on disk, to know whether there are unsaved changes.
    pub saved: String,
}

impl Tab {
    pub fn dirty(&self) -> bool {
        self.text != self.saved
    }

    pub fn name(&self, t: &Tr) -> String {
        self.path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| t.untitled.to_owned())
    }

    pub fn folder(&self) -> Option<&Path> {
        self.path.as_deref().and_then(Path::parent)
    }
}

#[derive(Default)]
struct FindBar {
    open: bool,
    replace: bool,
    needle: String,
    replacement: String,
    match_case: bool,
    focus: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Pending {
    CloseTab(usize),
    Quit,
}

fn editor_id(tab_id: u64) -> egui::Id {
    egui::Id::new(("light_md_editor", tab_id))
}

pub struct LightMd {
    tabs: Vec<Tab>,
    active: usize,
    next_id: u64,
    settings: Settings,
    lang: Lang,
    md_cache: CommonMarkCache,
    actions: Vec<Action>,
    find: FindBar,
    pending: Option<Pending>,
    link_dialog: Option<String>,
    help_open: bool,
    distraction_free: bool,
    recovery_offer: Option<Recovery>,
    error: Option<String>,
    status: Option<(String, f64)>,
    /// Selection to put in the active editor on the next frame (character range).
    pending_selection: Option<(usize, usize)>,
    scroll_to_cursor: bool,
    /// Focus the active editor the next time it is drawn. Asking for focus while the editor is
    /// not on screen (reading mode) points accessibility at a missing widget and crashes.
    focus_editor: bool,
    allow_close: bool,
    title: String,
    // Synchronized scrolling: where the editor is (0..1), and the reading pane's last sizes.
    editor_fraction: f32,
    editor_scrolled: bool,
    preview_content_height: f32,
    preview_view_height: f32,
    preview_target: Option<f32>,
    // Recovery copy and settings, written only when they changed.
    last_autosave: f64,
    last_recovery: Option<Recovery>,
    last_settings: Option<Settings>,
}

impl LightMd {
    pub fn new(cc: &eframe::CreationContext<'_>, files: Vec<PathBuf>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let settings = session::load_settings();
        let lang = settings.language.unwrap_or_else(i18n::system_lang);
        let mut app = LightMd {
            tabs: Vec::new(),
            active: 0,
            next_id: 1,
            lang,
            md_cache: CommonMarkCache::default(),
            actions: Vec::new(),
            find: FindBar::default(),
            pending: None,
            link_dialog: None,
            help_open: false,
            distraction_free: false,
            recovery_offer: session::load_recovery(),
            error: None,
            status: None,
            pending_selection: None,
            scroll_to_cursor: false,
            focus_editor: false,
            allow_close: false,
            title: String::new(),
            editor_fraction: 0.0,
            editor_scrolled: false,
            preview_content_height: 0.0,
            preview_view_height: 0.0,
            preview_target: None,
            last_autosave: 0.0,
            last_recovery: None,
            last_settings: None,
            settings,
        };
        let ctx = &cc.egui_ctx;
        app.apply_theme(ctx);
        ctx.set_zoom_factor(app.settings.zoom.clamp(0.5, 3.0));

        // The tabs from last time, then the files given on the command line ("Open with").
        let restore: Vec<PathBuf> = app.settings.open_tabs.clone();
        for path in restore.iter().filter(|p| p.is_file()) {
            app.open_path(ctx, path, false);
        }
        if !app.tabs.is_empty() {
            app.active = app.settings.active_tab.min(app.tabs.len() - 1);
        }
        for path in &files {
            app.open_path(ctx, path, true);
        }
        if app.tabs.is_empty() {
            app.new_tab();
        }
        // Back where you left off in the active document.
        let tab = &app.tabs[app.active];
        if let Some(&pos) = tab.path.as_ref().and_then(|p| app.settings.cursor.get(p)) {
            app.pending_selection = Some((pos, pos));
        }
        app
    }

    fn t(&self) -> &'static Tr {
        i18n::tr(self.lang)
    }

    fn tab(&self) -> &Tab {
        &self.tabs[self.active]
    }

    fn new_tab(&mut self) {
        self.tabs.push(Tab {
            id: self.next_id,
            path: None,
            text: String::new(),
            saved: String::new(),
        });
        self.next_id += 1;
        self.active = self.tabs.len() - 1;
    }

    fn apply_theme(&self, ctx: &egui::Context) {
        ctx.set_theme(match self.settings.theme {
            ThemeKind::System => egui::ThemePreference::System,
            ThemeKind::Light => egui::ThemePreference::Light,
            ThemeKind::Dark => egui::ThemePreference::Dark,
        });
    }

    fn set_status(&mut self, ctx: &egui::Context, text: String) {
        self.status = Some((text, ctx.input(|i| i.time)));
    }

    // ----- Files -------------------------------------------------------------------------

    /// Opens `path` in a tab (or switches to it when it is already open).
    fn open_path(&mut self, ctx: &egui::Context, path: &Path, restore_cursor: bool) {
        let path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        if let Some(i) = self
            .tabs
            .iter()
            .position(|t| t.path.as_deref() == Some(&*path))
        {
            self.active = i;
            return;
        }
        let text = match std::fs::read(&path) {
            Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
            Err(e) => {
                self.error = Some(format!(
                    "{} {}\n{e}",
                    self.t().could_not_open,
                    path.display()
                ));
                return;
            }
        };
        // An empty, untouched "Untitled" tab is replaced instead of kept around.
        let reuse = self
            .tabs
            .get(self.active)
            .is_some_and(|t| t.path.is_none() && t.text.is_empty());
        if !reuse {
            self.new_tab();
        }
        let tab = &mut self.tabs[self.active];
        tab.path = Some(path.clone());
        tab.text = text.clone();
        tab.saved = text;
        let id = tab.id;
        self.settings.push_recent(&path);
        if let Some(&pos) = self.settings.cursor.get(&path) {
            if restore_cursor {
                self.pending_selection = Some((pos, pos));
            } else {
                set_cursor(ctx, id, pos);
            }
        }
    }

    fn open_dialog(&mut self, ctx: &egui::Context) {
        let t = self.t();
        let mut dialog = rfd::FileDialog::new()
            .add_filter(t.markdown_files, &["md", "markdown", "mdown", "txt"]);
        if let Some(folder) = self.dialog_folder() {
            dialog = dialog.set_directory(folder);
        }
        if let Some(paths) = dialog.pick_files() {
            for path in paths {
                self.open_path(ctx, &path, true);
            }
        }
    }

    fn dialog_folder(&self) -> Option<PathBuf> {
        self.tab().folder().map(Path::to_path_buf).or_else(|| {
            self.settings
                .recent
                .first()
                .and_then(|p| p.parent())
                .map(Path::to_path_buf)
        })
    }

    /// Saves tab `index`, asking for a name when it has none. Returns whether it was saved.
    fn save_tab(&mut self, ctx: &egui::Context, index: usize, ask_name: bool) -> bool {
        let t = self.t();
        let path = match (&self.tabs[index].path, ask_name) {
            (Some(p), false) => p.clone(),
            _ => {
                let name = format!("{}.md", self.tabs[index].name(t).trim_end_matches(".md"));
                let mut dialog = rfd::FileDialog::new()
                    .add_filter(t.markdown_files, &["md", "markdown", "txt"])
                    .set_file_name(&name);
                if let Some(folder) = self.dialog_folder() {
                    dialog = dialog.set_directory(folder);
                }
                match dialog.save_file() {
                    Some(p) => p,
                    None => return false,
                }
            }
        };
        let tab = &mut self.tabs[index];
        match session::write_atomic(&path, tab.text.as_bytes()) {
            Ok(()) => {
                tab.saved = tab.text.clone();
                tab.path = Some(path.clone());
                self.settings.push_recent(&path);
                self.set_status(ctx, format!("{} {}", t.saved, path.display()));
                true
            }
            Err(e) => {
                self.error = Some(format!("{} {}\n{e}", t.could_not_save, path.display()));
                false
            }
        }
    }

    fn export_html(&mut self, ctx: &egui::Context) {
        let t = self.t();
        let tab = self.tab();
        let stem = tab.name(t).trim_end_matches(".md").to_owned();
        let mut dialog = rfd::FileDialog::new()
            .add_filter(t.html_files, &["html", "htm"])
            .set_file_name(format!("{stem}.html"));
        if let Some(folder) = self.dialog_folder() {
            dialog = dialog.set_directory(folder);
        }
        let Some(target) = dialog.save_file() else {
            return;
        };
        let html = crate::export::full_html(&tab.text, &stem, tab.folder());
        match session::write_atomic(&target, html.as_bytes()) {
            Ok(()) => self.set_status(ctx, format!("{} {}", t.exported, target.display())),
            Err(e) => self.error = Some(format!("{} {}\n{e}", t.could_not_save, target.display())),
        }
    }

    /// Closes tab `index`, asking first when it has unsaved changes.
    fn close_tab(&mut self, ctx: &egui::Context, index: usize, force: bool) {
        if index >= self.tabs.len() {
            return;
        }
        if !force && self.tabs[index].dirty() {
            self.active = index;
            self.pending = Some(Pending::CloseTab(index));
            return;
        }
        self.remember_cursor(ctx, index);
        self.tabs.remove(index);
        if self.tabs.is_empty() {
            self.new_tab();
        }
        if self.active >= index && self.active > 0 {
            self.active -= 1;
        }
        self.active = self.active.min(self.tabs.len() - 1);
    }

    fn remember_cursor(&mut self, ctx: &egui::Context, index: usize) {
        let tab = &self.tabs[index];
        if let (Some(path), Some(pos)) = (tab.path.clone(), cursor_of(ctx, tab.id)) {
            self.settings.cursor.insert(path, pos);
        }
    }

    // ----- Formatting --------------------------------------------------------------------

    /// The active editor's selection as a character range.
    fn selection(&self, ctx: &egui::Context) -> (usize, usize) {
        let tab = self.tab();
        egui::TextEdit::load_state(ctx, editor_id(tab.id))
            .and_then(|s| s.cursor.char_range())
            .map(|r| {
                let (a, b) = (r.primary.index, r.secondary.index);
                (a.min(b), a.max(b))
            })
            .unwrap_or_else(|| {
                let end = tab.text.chars().count();
                (end, end)
            })
    }

    fn apply(&mut self, edit: Edit) {
        self.tabs[self.active].text = edit.text;
        self.pending_selection = Some(edit.sel);
        // Formatting needs the writing pane.
        self.settings.reader_mode = false;
    }

    fn insert_picture(&mut self, ctx: &egui::Context) {
        let t = self.t();
        let mut dialog = rfd::FileDialog::new().add_filter(
            t.picture_files,
            &["png", "jpg", "jpeg", "gif", "bmp", "svg", "webp"],
        );
        if let Some(folder) = self.dialog_folder() {
            dialog = dialog.set_directory(folder);
        }
        let Some(image) = dialog.pick_file() else {
            return;
        };
        // Next to a saved document the path is relative, so the folder can be moved as a whole.
        let relative = self
            .tab()
            .folder()
            .and_then(|f| image.strip_prefix(f).ok())
            .map(|r| r.to_string_lossy().replace('\\', "/"));
        let mut target = relative.unwrap_or_else(|| image.to_string_lossy().replace('\\', "/"));
        if target.contains(' ') {
            target = format!("<{target}>");
        }
        let description = image
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let sel = self.selection(ctx);
        let block = format!("![{description}]({target})");
        let edit = formatting::insert_block(&self.tab().text, sel, &block, Some(&description));
        self.apply(edit);
    }

    // ----- Find --------------------------------------------------------------------------

    fn find_step(&mut self, ctx: &egui::Context, forward: bool) {
        let matches = find::find_all(&self.tab().text, &self.find.needle, self.find.match_case);
        let sel = self.selection(ctx);
        let found = if forward {
            find::next_match(&matches, sel.1)
        } else {
            find::prev_match(&matches, sel.0)
        };
        match found {
            Some(m) => {
                self.pending_selection = Some(m);
            }
            None if !self.find.needle.is_empty() => {
                let msg = self.t().no_matches.to_owned();
                self.set_status(ctx, msg);
            }
            None => {}
        }
    }

    // ----- Actions -----------------------------------------------------------------------

    fn process_actions(&mut self, ctx: &egui::Context) {
        let actions = std::mem::take(&mut self.actions);
        for action in actions {
            self.run(ctx, action);
        }
    }

    fn run(&mut self, ctx: &egui::Context, action: Action) {
        let t = self.t();
        let sel = self.selection(ctx);
        let text = self.tab().text.clone();
        match action {
            Action::New => self.new_tab(),
            Action::Open => self.open_dialog(ctx),
            Action::Save => {
                self.save_tab(ctx, self.active, false);
            }
            Action::SaveAs => {
                self.save_tab(ctx, self.active, true);
            }
            Action::CloseTab(i) => self.close_tab(ctx, i, false),
            Action::SwitchTab(i) => self.active = i.min(self.tabs.len() - 1),
            Action::NextTab => self.active = (self.active + 1) % self.tabs.len(),
            Action::PrevTab => self.active = (self.active + self.tabs.len() - 1) % self.tabs.len(),
            Action::ExportHtml => self.export_html(ctx),
            Action::OpenRecent(path) => {
                if path.is_file() {
                    self.open_path(ctx, &path, true);
                } else {
                    self.settings.recent.retain(|p| p != &path);
                    self.error = Some(format!("{} {}", t.could_not_open, path.display()));
                }
            }
            Action::ClearRecent => self.settings.recent.clear(),
            Action::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),

            Action::Heading(level) => self.apply(formatting::set_heading(
                &text,
                sel,
                &format!("{} ", "#".repeat(level)),
            )),
            Action::Bold => self.apply(formatting::wrap_selection(&text, sel, "**", t.sample_text)),
            Action::Italic => {
                self.apply(formatting::wrap_selection(&text, sel, "*", t.sample_text))
            }
            Action::Strike => {
                self.apply(formatting::wrap_selection(&text, sel, "~~", t.sample_text))
            }
            Action::Link => self.link_dialog = Some("https://".to_owned()),
            Action::Bullet => self.apply(formatting::prefix_lines(&text, sel, |_| "- ".into())),
            Action::Numbered => {
                self.apply(formatting::prefix_lines(&text, sel, |n| format!("{n}. ")))
            }
            Action::Checklist => {
                self.apply(formatting::prefix_lines(&text, sel, |_| "- [ ] ".into()))
            }
            Action::Quote => self.apply(formatting::prefix_lines(&text, sel, |_| "> ".into())),
            Action::Picture => self.insert_picture(ctx),
            Action::Table => self.apply(formatting::insert_block(
                &text,
                sel,
                t.table_template,
                Some(t.table_select),
            )),
            Action::CodeBlock => {
                self.apply(formatting::insert_code_block(&text, sel, t.sample_code))
            }
            Action::Separator => self.apply(formatting::insert_block(&text, sel, "---", None)),

            Action::ToggleButtons => self.settings.show_buttons = !self.settings.show_buttons,
            Action::EditMode => {
                self.settings.reader_mode = false;
                self.focus_editor = true;
            }
            Action::ReaderMode => self.settings.reader_mode = true,
            Action::ToggleOutline => self.settings.show_outline = !self.settings.show_outline,
            Action::ToggleDistraction => {
                self.distraction_free = !self.distraction_free;
                if self.distraction_free {
                    self.settings.reader_mode = false;
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.distraction_free));
            }
            Action::ToggleSync => self.settings.sync_scroll = !self.settings.sync_scroll,
            Action::ZoomIn => ctx.set_zoom_factor((ctx.zoom_factor() + 0.1).min(3.0)),
            Action::ZoomOut => ctx.set_zoom_factor((ctx.zoom_factor() - 0.1).max(0.5)),
            Action::ZoomReset => ctx.set_zoom_factor(1.0),

            Action::Find | Action::Replace => {
                self.find.open = true;
                self.find.replace = action == Action::Replace;
                self.find.focus = true;
                // Start from the selected word, if any.
                if sel.0 < sel.1 {
                    let selected: String = text.chars().skip(sel.0).take(sel.1 - sel.0).collect();
                    if !selected.contains('\n') {
                        self.find.needle = selected;
                    }
                }
            }
            Action::FindNext => self.find_step(ctx, true),
            Action::FindPrev => self.find_step(ctx, false),
            Action::ReplaceOne => {
                if find::is_match(&text, sel, &self.find.needle, self.find.match_case) {
                    let (new, range) = find::replace_range(&text, sel, &self.find.replacement);
                    self.tabs[self.active].text = new;
                    self.pending_selection = Some((range.1, range.1));
                    // Then go to the next one.
                    self.actions.push(Action::FindNext);
                } else {
                    self.find_step(ctx, true);
                }
            }
            Action::ReplaceAll => {
                let (new, n) = find::replace_all(
                    &text,
                    &self.find.needle,
                    &self.find.replacement,
                    self.find.match_case,
                );
                if n > 0 {
                    self.tabs[self.active].text = new;
                }
                self.set_status(ctx, t.replaced.replace("{n}", &n.to_string()));
            }
            Action::Escape => {
                if self.distraction_free {
                    self.run(ctx, Action::ToggleDistraction);
                } else if self.find.open {
                    self.find.open = false;
                    self.focus_editor = true;
                } else {
                    self.settings.reader_mode = true;
                }
            }
            Action::SetTheme(kind) => {
                self.settings.theme = kind;
                self.apply_theme(ctx);
            }
            Action::SetLang(lang) => {
                self.lang = lang;
                self.settings.language = Some(lang);
            }
            Action::Help => self.help_open = true,
            Action::JumpToLine(line) => {
                let pos = formatting::line_start_char(&text, line);
                self.pending_selection = Some((pos, pos));
                // The reading pane goes to the same place, roughly.
                let lines = text.lines().count().max(1) as f32;
                let max = (self.preview_content_height - self.preview_view_height).max(0.0);
                self.preview_target = Some(max * line as f32 / lines);
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        use Action::*;
        let cmd = Modifiers::COMMAND;
        let cmd_shift = Modifiers {
            shift: true,
            ..Modifiers::COMMAND
        };
        let none = Modifiers::NONE;
        // The ones with Shift first, so Ctrl+S does not swallow Ctrl+Shift+S.
        let table: Vec<(Modifiers, Key, Action)> = vec![
            (cmd_shift, Key::S, SaveAs),
            (cmd_shift, Key::B, ToggleButtons),
            (cmd_shift, Key::O, ToggleOutline),
            (cmd_shift, Key::E, ExportHtml),
            (cmd_shift, Key::Tab, PrevTab),
            (cmd_shift, Key::Num8, Bullet),
            (cmd_shift, Key::Num7, Numbered),
            (cmd_shift, Key::Num9, Checklist),
            (cmd_shift, Key::Period, Quote),
            (cmd_shift, Key::P, Picture),
            (cmd_shift, Key::T, Table),
            (cmd_shift, Key::C, CodeBlock),
            (cmd_shift, Key::L, Separator),
            (cmd_shift, Key::X, Strike),
            (cmd_shift, Key::Num1, SetTheme(ThemeKind::System)),
            (cmd_shift, Key::Num2, SetTheme(ThemeKind::Light)),
            (cmd_shift, Key::Num4, SetTheme(ThemeKind::Dark)),
            (Modifiers::SHIFT, Key::F3, FindPrev),
            (cmd, Key::N, New),
            (cmd, Key::O, Open),
            (cmd, Key::S, Save),
            (cmd, Key::W, CloseTab(self.active)),
            (cmd, Key::Tab, NextTab),
            (cmd, Key::E, EditMode),
            (cmd, Key::R, ReaderMode),
            (cmd, Key::B, Bold),
            (cmd, Key::I, Italic),
            (cmd, Key::K, Link),
            (cmd, Key::Num1, Heading(1)),
            (cmd, Key::Num2, Heading(2)),
            (cmd, Key::Num3, Heading(3)),
            (cmd, Key::F, Find),
            (cmd, Key::H, Replace),
            (cmd, Key::Q, Quit),
            (none, Key::F3, FindNext),
            (none, Key::F11, ToggleDistraction),
            (none, Key::F1, Help),
            (none, Key::Escape, Escape),
        ];
        // While a dialog is open, its own keys come first.
        if self.pending.is_some() || self.link_dialog.is_some() || self.recovery_offer.is_some() {
            return;
        }
        for (modifiers, key, action) in table {
            if ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(modifiers, key))) {
                self.actions.push(action);
            }
        }
        // Ctrl + mouse wheel: bigger or smaller text.
        let zoom = ctx.input(|i| i.zoom_delta());
        if zoom != 1.0 {
            ctx.set_zoom_factor((ctx.zoom_factor() * zoom).clamp(0.5, 3.0));
        }
    }

    // ----- Panels ------------------------------------------------------------------------

    fn menu(&mut self, ui: &mut egui::Ui) {
        let t = self.t();
        let recent = self.settings.recent.clone();
        let active = self.active;
        let mut chosen: Vec<Action> = Vec::new();
        ui.menu_button(t.options, |ui| {
            let mut item = |ui: &mut egui::Ui, label: &str, shortcut: &str, action: Action| {
                if ui
                    .add(egui::Button::new(label).shortcut_text(shortcut))
                    .clicked()
                {
                    chosen.push(action);
                    ui.close_menu();
                }
            };
            item(ui, t.new, "Ctrl+N", Action::New);
            item(ui, t.open, "Ctrl+O", Action::Open);
            ui.menu_button(t.recent, |ui| {
                if recent.is_empty() {
                    ui.label(t.no_recent);
                }
                for path in &recent {
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    item(ui, &name, "", Action::OpenRecent(path.clone()));
                }
                if !recent.is_empty() {
                    ui.separator();
                    item(ui, t.clear_recent, "", Action::ClearRecent);
                }
            });
            item(ui, t.save, "Ctrl+S", Action::Save);
            item(ui, t.save_as, "Ctrl+Shift+S", Action::SaveAs);
            item(ui, t.export_html, "Ctrl+Shift+E", Action::ExportHtml);
            item(ui, t.close_tab, "Ctrl+W", Action::CloseTab(active));
            ui.separator();
            ui.menu_button(t.format, |ui| {
                item(ui, t.big_title, "Ctrl+1", Action::Heading(1));
                item(ui, t.subtitle, "Ctrl+2", Action::Heading(2));
                item(ui, t.bold, "Ctrl+B", Action::Bold);
                item(ui, t.italic, "Ctrl+I", Action::Italic);
                item(ui, t.strikethrough, "Ctrl+Shift+X", Action::Strike);
                item(ui, t.link, "Ctrl+K", Action::Link);
                item(ui, t.bullet_list, "Ctrl+Shift+8", Action::Bullet);
                item(ui, t.numbered_list, "Ctrl+Shift+7", Action::Numbered);
                item(ui, t.checklist, "Ctrl+Shift+9", Action::Checklist);
                item(ui, t.quote, "Ctrl+Shift+.", Action::Quote);
            });
            ui.menu_button(t.insert, |ui| {
                item(ui, t.picture, "Ctrl+Shift+P", Action::Picture);
                item(ui, t.table, "Ctrl+Shift+T", Action::Table);
                item(ui, t.code_block, "Ctrl+Shift+C", Action::CodeBlock);
                item(ui, t.separator, "Ctrl+Shift+L", Action::Separator);
            });
            ui.menu_button(t.find, |ui| {
                item(ui, t.find, "Ctrl+F", Action::Find);
                item(ui, t.replace, "Ctrl+H", Action::Replace);
                item(ui, t.next, "F3", Action::FindNext);
                item(ui, t.previous, "Shift+F3", Action::FindPrev);
            });
            ui.menu_button(t.view, |ui| {
                item(ui, t.edit, "Ctrl+E", Action::EditMode);
                item(ui, t.read, "Ctrl+R", Action::ReaderMode);
                item(ui, t.show_buttons, "Ctrl+Shift+B", Action::ToggleButtons);
                item(ui, t.outline, "Ctrl+Shift+O", Action::ToggleOutline);
                item(ui, t.distraction_free, "F11", Action::ToggleDistraction);
                item(ui, t.sync_scroll, "", Action::ToggleSync);
                ui.separator();
                item(ui, t.bigger_text, "Ctrl++", Action::ZoomIn);
                item(ui, t.smaller_text, "Ctrl+-", Action::ZoomOut);
                item(ui, t.normal_text, "Ctrl+0", Action::ZoomReset);
            });
            ui.menu_button(t.theme, |ui| {
                item(
                    ui,
                    t.theme_system,
                    "Ctrl+Shift+1",
                    Action::SetTheme(ThemeKind::System),
                );
                item(
                    ui,
                    t.theme_light,
                    "Ctrl+Shift+2",
                    Action::SetTheme(ThemeKind::Light),
                );
                item(
                    ui,
                    t.theme_dark,
                    "Ctrl+Shift+4",
                    Action::SetTheme(ThemeKind::Dark),
                );
            });
            ui.menu_button(t.language, |ui| {
                for lang in Lang::ALL {
                    item(ui, lang.native_name(), "", Action::SetLang(lang));
                }
            });
            item(ui, t.help, "F1", Action::Help);
            ui.separator();
            item(ui, t.quit, "Ctrl+Q", Action::Quit);
        });
        self.actions.extend(chosen);
    }

    fn top_panels(&mut self, ctx: &egui::Context) {
        let t = self.t();
        egui::TopBottomPanel::top("light_md_top").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                self.menu(ui);
                if self.settings.show_buttons {
                    ui.separator();
                    let buttons = [
                        (t.new, Action::New),
                        (t.open, Action::Open),
                        (t.save, Action::Save),
                    ];
                    for (label, action) in buttons {
                        if ui.button(label.trim_end_matches('…')).clicked() {
                            self.actions.push(action);
                        }
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let reader = self.settings.reader_mode;
                    if ui.selectable_label(reader, t.read).clicked() {
                        self.actions.push(Action::ReaderMode);
                    }
                    if ui.selectable_label(!reader, t.edit).clicked() {
                        self.actions.push(Action::EditMode);
                    }
                });
            });
            if self.settings.show_buttons {
                ui.horizontal_wrapped(|ui| {
                    let buttons = [
                        (t.big_title, Action::Heading(1)),
                        (t.subtitle, Action::Heading(2)),
                        (t.bold, Action::Bold),
                        (t.italic, Action::Italic),
                        (t.link, Action::Link),
                        (t.bullet_list, Action::Bullet),
                        (t.numbered_list, Action::Numbered),
                        (t.checklist, Action::Checklist),
                        (t.quote, Action::Quote),
                        (t.table, Action::Table),
                        (t.code_block, Action::CodeBlock),
                        (t.picture, Action::Picture),
                    ];
                    for (label, action) in buttons {
                        if ui.button(label.trim_end_matches('…')).clicked() {
                            self.actions.push(action);
                        }
                    }
                });
            }
            // Tabs.
            egui::ScrollArea::horizontal()
                .id_salt("light_md_tabs")
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for (i, tab) in self.tabs.iter().enumerate() {
                            let mut label = tab.name(t);
                            if tab.dirty() {
                                label.push_str(" ●");
                            }
                            let response = ui.selectable_label(i == self.active, label);
                            let response = match &tab.path {
                                Some(p) => response.on_hover_text(p.display().to_string()),
                                None => response,
                            };
                            if response.clicked() {
                                self.actions.push(Action::SwitchTab(i));
                            }
                            if response.middle_clicked() {
                                self.actions.push(Action::CloseTab(i));
                            }
                            if ui.small_button("×").on_hover_text(t.close_tab).clicked() {
                                self.actions.push(Action::CloseTab(i));
                            }
                            ui.add_space(6.0);
                        }
                        if ui.small_button("+").on_hover_text(t.new).clicked() {
                            self.actions.push(Action::New);
                        }
                    });
                });
        });

        if self.find.open {
            self.find_bar(ctx);
        }
    }

    fn find_bar(&mut self, ctx: &egui::Context) {
        let t = self.t();
        egui::TopBottomPanel::top("light_md_find").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(t.find);
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.find.needle)
                        .id(egui::Id::new("light_md_find_needle"))
                        .desired_width(200.0),
                );
                if std::mem::take(&mut self.find.focus) {
                    response.request_focus();
                }
                if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    let back = ui.input(|i| i.modifiers.shift);
                    self.actions.push(if back {
                        Action::FindPrev
                    } else {
                        Action::FindNext
                    });
                    response.request_focus();
                }
                if ui.button(t.previous).clicked() {
                    self.actions.push(Action::FindPrev);
                }
                if ui.button(t.next).clicked() {
                    self.actions.push(Action::FindNext);
                }
                ui.checkbox(&mut self.find.match_case, t.match_case);
                if !self.find.needle.is_empty() {
                    let n =
                        find::find_all(&self.tab().text, &self.find.needle, self.find.match_case)
                            .len();
                    if n == 0 {
                        ui.colored_label(ui.visuals().warn_fg_color, t.no_matches);
                    } else {
                        ui.weak(t.matches.replace("{n}", &n.to_string()));
                    }
                }
                if self.find.replace {
                    ui.separator();
                    ui.label(t.replace_with);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.find.replacement).desired_width(160.0),
                    );
                    if ui.button(t.replace_one).clicked() {
                        self.actions.push(Action::ReplaceOne);
                    }
                    if ui.button(t.replace_all).clicked() {
                        self.actions.push(Action::ReplaceAll);
                    }
                }
                if ui.button("×").on_hover_text(t.close).clicked() {
                    self.find.open = false;
                }
            });
        });
    }

    fn status_bar(&mut self, ctx: &egui::Context) {
        let t = self.t();
        let now = ctx.input(|i| i.time);
        if self.status.as_ref().is_some_and(|(_, at)| now - at > 4.0) {
            self.status = None;
        }
        let sel = self.selection(ctx);
        egui::TopBottomPanel::bottom("light_md_status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let tab = self.tab();
                let words = tab.text.split_whitespace().count();
                ui.label(format!("{words} {}", t.words));
                ui.separator();
                let line =
                    formatting::line_of(&tab.text, formatting::byte_index(&tab.text, sel.1)) + 1;
                ui.label(format!("{} {line}", t.line));
                if tab.dirty() {
                    ui.separator();
                    ui.label(t.unsaved_changes);
                }
                if let Some((msg, _)) = &self.status {
                    ui.separator();
                    ui.weak(msg);
                }
            });
        });
    }

    fn outline_panel(&mut self, ctx: &egui::Context) {
        let t = self.t();
        let headings = outline::headings(&self.tab().text);
        let sel = self.selection(ctx);
        let text = &self.tab().text;
        let line = formatting::line_of(text, formatting::byte_index(text, sel.1));
        let current = outline::current(&headings, line);
        egui::SidePanel::left("light_md_outline")
            .resizable(true)
            .default_width(200.0)
            .show(ctx, |ui| {
                ui.strong(t.outline);
                ui.separator();
                egui::ScrollArea::vertical()
                    .id_salt("light_md_outline_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if headings.is_empty() {
                            ui.weak(t.no_titles);
                        }
                        for (i, h) in headings.iter().enumerate() {
                            ui.horizontal(|ui| {
                                ui.add_space((h.level.saturating_sub(1) * 12) as f32);
                                let label = if h.text.is_empty() { "…" } else { &h.text };
                                let mut text = egui::RichText::new(label);
                                if h.level == 1 {
                                    text = text.strong();
                                }
                                if ui.selectable_label(current == Some(i), text).clicked() {
                                    self.actions.push(Action::JumpToLine(h.line));
                                }
                            });
                        }
                    });
            });
    }

    fn editor(&mut self, ui: &mut egui::Ui) {
        let dark = ui.visuals().dark_mode;
        let tab_id = self.tab().id;
        let id = editor_id(tab_id);
        if let Some((a, b)) = self.pending_selection.take() {
            let mut state = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
            state
                .cursor
                .set_char_range(Some(CCursorRange::two(CCursor::new(a), CCursor::new(b))));
            state.store(ui.ctx(), id);
            self.focus_editor = true;
            self.scroll_to_cursor = true;
        }
        if std::mem::take(&mut self.focus_editor) {
            ui.ctx().memory_mut(|m| m.request_focus(id));
        }
        let scroll_to_cursor = std::mem::take(&mut self.scroll_to_cursor);
        let mut layouter = |ui: &egui::Ui, text: &str, wrap_width: f32| {
            let mut job = crate::highlight::highlight(text, dark, EDITOR_FONT_SIZE);
            job.wrap.max_width = wrap_width;
            ui.fonts(|f| f.layout_job(job))
        };
        let tab = &mut self.tabs[self.active];
        let out = egui::ScrollArea::vertical()
            .id_salt(("light_md_editor_scroll", tab_id))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Frame::none()
                    .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                    .show(ui, |ui| {
                        let output = egui::TextEdit::multiline(&mut tab.text)
                            .id(id)
                            .frame(false)
                            .lock_focus(true)
                            .desired_width(f32::INFINITY)
                            .desired_rows(24)
                            .layouter(&mut layouter)
                            .show(ui);
                        if scroll_to_cursor {
                            if let Some(range) = output.cursor_range {
                                let rect = output
                                    .galley
                                    .pos_from_cursor(&range.primary)
                                    .translate(output.galley_pos.to_vec2());
                                ui.scroll_to_rect(rect.expand(24.0), Some(egui::Align::Center));
                            }
                        }
                    });
            });
        let max = (out.content_size.y - out.inner_rect.height()).max(1.0);
        let fraction = (out.state.offset.y / max).clamp(0.0, 1.0);
        if (fraction - self.editor_fraction).abs() > 0.0005 {
            self.editor_fraction = fraction;
            self.editor_scrolled = true;
        }
    }

    fn preview(&mut self, ui: &mut egui::Ui) {
        let tab = &self.tabs[self.active];
        let mut area = egui::ScrollArea::vertical()
            .id_salt(("light_md_preview_scroll", tab.id))
            .auto_shrink([false, false]);
        if let Some(y) = self.preview_target.take() {
            area = area.vertical_scroll_offset(y);
        } else if self.settings.sync_scroll && self.editor_scrolled {
            let max = (self.preview_content_height - self.preview_view_height).max(0.0);
            area = area.vertical_scroll_offset(self.editor_fraction * max);
        }
        self.editor_scrolled = false;
        // Pictures next to the document show up too.
        let scheme = tab
            .folder()
            .map(|f| format!("file://{}/", f.display()))
            .unwrap_or_else(|| "file://".to_owned());
        let cache = &mut self.md_cache;
        let out = area.show(ui, |ui| {
            egui::Frame::none()
                .inner_margin(egui::Margin::symmetric(16.0, 10.0))
                .show(ui, |ui| {
                    CommonMarkViewer::new()
                        .default_implicit_uri_scheme(&scheme)
                        .show(ui, cache, &tab.text);
                });
        });
        self.preview_content_height = out.content_size.y;
        self.preview_view_height = out.inner_rect.height();
    }

    fn central(&mut self, ctx: &egui::Context) {
        let frame = egui::Frame::central_panel(&ctx.style()).inner_margin(0.0);
        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            if self.distraction_free {
                let margin = ((ui.available_width() - FOCUS_COLUMN) / 2.0).max(0.0);
                egui::Frame::none()
                    .inner_margin(egui::Margin::symmetric(margin, 24.0))
                    .show(ui, |ui| self.editor(ui));
            } else if self.settings.reader_mode {
                self.preview(ui);
            } else {
                ui.columns(2, |cols| {
                    self.editor(&mut cols[0]);
                    self.preview(&mut cols[1]);
                });
            }
        });
    }

    // ----- Dialogs -----------------------------------------------------------------------

    fn dialogs(&mut self, ctx: &egui::Context) {
        let t = self.t();
        let center = |title: &str| {
            egui::Window::new(title.to_owned())
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        };

        if let Some(pending) = self.pending {
            let body = match pending {
                Pending::CloseTab(i) => t.unsaved_tab.replace("{name}", &self.tabs[i].name(t)),
                Pending::Quit => t.unsaved_quit.to_owned(),
            };
            let mut choice = None;
            center(t.unsaved_title).show(ctx, |ui| {
                ui.label(body);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(t.save).clicked() || ui.input(|i| i.key_pressed(Key::Enter)) {
                        choice = Some(0);
                    }
                    if ui.button(t.dont_save).clicked() {
                        choice = Some(1);
                    }
                    if ui.button(t.cancel).clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                        choice = Some(2);
                    }
                });
            });
            if let Some(choice) = choice {
                self.pending = None;
                match (pending, choice) {
                    (Pending::CloseTab(i), 0) => {
                        if self.save_tab(ctx, i, false) {
                            self.close_tab(ctx, i, true);
                        }
                    }
                    (Pending::CloseTab(i), 1) => self.close_tab(ctx, i, true),
                    (Pending::Quit, 0) => {
                        let dirty: Vec<usize> = (0..self.tabs.len())
                            .filter(|&i| self.tabs[i].dirty())
                            .collect();
                        if dirty.into_iter().all(|i| self.save_tab(ctx, i, false)) {
                            self.allow_close = true;
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    }
                    (Pending::Quit, 1) => {
                        self.allow_close = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    _ => {}
                }
            }
        }

        if let Some(mut typed) = self.link_dialog.take() {
            let mut keep = true;
            let mut accept = false;
            center(t.link_title).show(ctx, |ui| {
                ui.label(t.link_prompt);
                let response = ui.add(egui::TextEdit::singleline(&mut typed).desired_width(320.0));
                response.request_focus();
                if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    accept = true;
                }
                ui.horizontal(|ui| {
                    if ui.button(t.ok).clicked() {
                        accept = true;
                    }
                    if ui.button(t.cancel).clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                        keep = false;
                    }
                });
            });
            if accept {
                keep = false;
                if let Some(address) = formatting::link_address(&typed) {
                    let sel = self.selection(ctx);
                    let edit =
                        formatting::insert_link(&self.tab().text, sel, &address, t.sample_link);
                    self.apply(edit);
                }
            }
            if keep {
                self.link_dialog = Some(typed);
            }
        }

        if let Some(recovery) = self.recovery_offer.clone() {
            let mut choice = None;
            center(t.recover_title).show(ctx, |ui| {
                ui.label(t.recover_body);
                for tab in &recovery.tabs {
                    let name = tab
                        .path
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| t.untitled.to_owned());
                    ui.weak(format!("• {name}"));
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(t.restore).clicked() {
                        choice = Some(true);
                    }
                    if ui.button(t.discard).clicked() {
                        choice = Some(false);
                    }
                });
            });
            match choice {
                Some(true) => {
                    self.recovery_offer = None;
                    self.restore(recovery);
                }
                Some(false) => {
                    self.recovery_offer = None;
                    session::clear_recovery();
                }
                None => {}
            }
        }

        if self.help_open {
            let mut open = true;
            egui::Window::new(t.help)
                .open(&mut open)
                .collapsible(false)
                .default_width(520.0)
                .show(ctx, |ui| {
                    ui.label(t.help_body);
                    ui.add_space(6.0);
                    ui.hyperlink_to(
                        "github.com/josel120/light_md_rs",
                        "https://github.com/josel120/light_md_rs",
                    );
                    ui.weak(format!("light_md_rs {}", env!("CARGO_PKG_VERSION")));
                });
            self.help_open = open;
        }

        if let Some(message) = self.error.clone() {
            let mut close = false;
            center(t.error).show(ctx, |ui| {
                ui.label(message);
                if ui.button(t.ok).clicked() || ui.input(|i| i.key_pressed(Key::Enter)) {
                    close = true;
                }
            });
            if close {
                self.error = None;
            }
        }
    }

    /// Puts the recovered changes back, in their documents' tabs when those are open.
    fn restore(&mut self, recovery: Recovery) {
        for RecoveredTab { path, text } in recovery.tabs {
            if let Some(tab) = path
                .as_ref()
                .and_then(|p| self.tabs.iter_mut().find(|t| t.path.as_ref() == Some(p)))
            {
                tab.text = text;
                continue;
            }
            let reuse = self.tab().path.is_none() && self.tab().text.is_empty();
            if !reuse {
                self.new_tab();
            }
            let saved = path
                .as_ref()
                .and_then(|p| std::fs::read_to_string(p).ok())
                .unwrap_or_default();
            let tab = &mut self.tabs[self.active];
            tab.path = path;
            tab.text = text;
            tab.saved = saved;
        }
    }

    // ----- Keeping things safe -------------------------------------------------------------

    fn handle_close(&mut self, ctx: &egui::Context) {
        if !ctx.input(|i| i.viewport().close_requested()) {
            return;
        }
        if self.allow_close || !self.tabs.iter().any(Tab::dirty) {
            self.persist(ctx);
            session::clear_recovery();
        } else {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.pending = Some(Pending::Quit);
        }
    }

    fn sync_settings(&mut self, ctx: &egui::Context) {
        for i in 0..self.tabs.len() {
            self.remember_cursor(ctx, i);
        }
        let with_path: Vec<(usize, PathBuf)> = self
            .tabs
            .iter()
            .enumerate()
            .filter_map(|(i, t)| t.path.clone().map(|p| (i, p)))
            .collect();
        self.settings.active_tab = with_path
            .iter()
            .position(|(i, _)| *i == self.active)
            .unwrap_or(0);
        self.settings.open_tabs = with_path.into_iter().map(|(_, p)| p).collect();
        self.settings.zoom = ctx.zoom_factor();
        self.settings.language = Some(self.lang);
    }

    fn persist(&mut self, ctx: &egui::Context) {
        self.sync_settings(ctx);
        self.settings.tidy();
        if self.last_settings.as_ref() != Some(&self.settings) {
            if session::save_settings(&self.settings).is_ok() {
                self.last_settings = Some(self.settings.clone());
            }
        }
    }

    /// Every few seconds: a recovery copy of unsaved changes, and the settings.
    fn autosave(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        let any_dirty = self.tabs.iter().any(Tab::dirty);
        if any_dirty {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(AUTOSAVE_SECS));
        }
        // While the recovery offer is on screen, the old copy must not be overwritten.
        if now - self.last_autosave < AUTOSAVE_SECS || self.recovery_offer.is_some() {
            return;
        }
        self.last_autosave = now;
        let recovery = Recovery {
            tabs: self
                .tabs
                .iter()
                .filter(|t| t.dirty())
                .map(|t| RecoveredTab {
                    path: t.path.clone(),
                    text: t.text.clone(),
                })
                .collect(),
        };
        if self.last_recovery.as_ref() != Some(&recovery) {
            if recovery.tabs.is_empty() {
                session::clear_recovery();
            } else {
                let _ = session::save_recovery(&recovery);
            }
            self.last_recovery = Some(recovery);
        }
        self.persist(ctx);
    }

    fn update_title(&mut self, ctx: &egui::Context) {
        let tab = self.tab();
        let title = format!(
            "{}{} — light_md",
            if tab.dirty() { "● " } else { "" },
            tab.name(self.t())
        );
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        for path in dropped {
            self.open_path(ctx, &path, true);
        }
    }
}

/// The cursor position (in characters) of a tab's editor.
fn cursor_of(ctx: &egui::Context, tab_id: u64) -> Option<usize> {
    egui::TextEdit::load_state(ctx, editor_id(tab_id))
        .and_then(|s| s.cursor.char_range())
        .map(|r| r.primary.index)
}

/// Puts the cursor of a tab's editor at `pos` (for tabs that are not on screen yet).
fn set_cursor(ctx: &egui::Context, tab_id: u64, pos: usize) {
    let id = editor_id(tab_id);
    let mut state = egui::TextEdit::load_state(ctx, id).unwrap_or_default();
    state
        .cursor
        .set_char_range(Some(CCursorRange::one(CCursor::new(pos))));
    state.store(ctx, id);
}

impl eframe::App for LightMd {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_dropped_files(ctx);
        self.handle_shortcuts(ctx);
        self.update_title(ctx);
        if !self.distraction_free {
            self.top_panels(ctx);
            self.status_bar(ctx);
            if self.settings.show_outline {
                self.outline_panel(ctx);
            }
        }
        self.central(ctx);
        self.dialogs(ctx);
        self.process_actions(ctx);
        self.handle_close(ctx);
        self.autosave(ctx);
    }
}
