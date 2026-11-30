//! What light_md remembers between runs: settings, recent documents, open tabs, and a recovery
//! copy of unsaved changes in case the app or the computer crashes.

use crate::i18n::Lang;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

pub const MAX_RECENT: usize = 10;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ThemeKind {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub theme: ThemeKind,
    /// `None` follows the system language.
    pub language: Option<Lang>,
    pub show_buttons: bool,
    pub reader_mode: bool,
    pub show_outline: bool,
    pub sync_scroll: bool,
    pub zoom: f32,
    pub recent: Vec<PathBuf>,
    pub open_tabs: Vec<PathBuf>,
    pub active_tab: usize,
    /// Cursor position (in characters) of each document, to reopen it where you left off.
    pub cursor: BTreeMap<PathBuf, usize>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: ThemeKind::System,
            language: None,
            show_buttons: true,
            reader_mode: false,
            show_outline: true,
            sync_scroll: true,
            zoom: 1.0,
            recent: Vec::new(),
            open_tabs: Vec::new(),
            active_tab: 0,
            cursor: BTreeMap::new(),
        }
    }
}

impl Settings {
    /// Puts `path` first in the recent list (without repeats, at most `MAX_RECENT`).
    pub fn push_recent(&mut self, path: &Path) {
        self.recent.retain(|p| p != path);
        self.recent.insert(0, path.to_path_buf());
        self.recent.truncate(MAX_RECENT);
    }

    /// Forgets recent documents that no longer exist, and cursor positions of documents that
    /// are neither recent nor open.
    pub fn tidy(&mut self) {
        self.recent.retain(|p| p.is_file());
        let keep: Vec<PathBuf> = self.recent.iter().chain(&self.open_tabs).cloned().collect();
        self.cursor.retain(|p, _| keep.contains(p));
    }
}

/// A document with unsaved changes, as kept in the recovery copy.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct RecoveredTab {
    pub path: Option<PathBuf>,
    pub text: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Recovery {
    pub tabs: Vec<RecoveredTab>,
}

/// Where light_md keeps its files (for example `~/.config/light_md_rs` on Linux).
pub fn config_dir() -> Option<PathBuf> {
    directories::ProjectDirs::from("io.github", "josel120", "light_md_rs")
        .map(|d| d.config_dir().to_path_buf())
}

fn settings_path() -> Option<PathBuf> {
    config_dir().map(|d| d.join("settings.json"))
}

fn recovery_path() -> Option<PathBuf> {
    config_dir().map(|d| d.join("recovery.json"))
}

pub fn load_settings() -> Settings {
    settings_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_settings(settings: &Settings) -> io::Result<()> {
    let path = settings_path().ok_or_else(|| io::Error::other("no config folder"))?;
    let json = serde_json::to_string_pretty(settings).map_err(io::Error::other)?;
    write_atomic(&path, json.as_bytes())
}

/// The recovery copy left by a run that did not close properly, if any.
pub fn load_recovery() -> Option<Recovery> {
    let text = std::fs::read_to_string(recovery_path()?).ok()?;
    serde_json::from_str::<Recovery>(&text)
        .ok()
        .filter(|r| !r.tabs.is_empty())
}

pub fn save_recovery(recovery: &Recovery) -> io::Result<()> {
    let path = recovery_path().ok_or_else(|| io::Error::other("no config folder"))?;
    let json = serde_json::to_string(recovery).map_err(io::Error::other)?;
    write_atomic(&path, json.as_bytes())
}

pub fn clear_recovery() {
    if let Some(path) = recovery_path() {
        let _ = std::fs::remove_file(path);
    }
}

/// Writes to a temporary file next to `path` and then puts it in place, so the original is
/// kept if writing fails halfway.
pub fn write_atomic(path: &Path, contents: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "document".into());
    let tmp = path.with_file_name(format!(".{name}.light_md.tmp"));
    std::fs::write(&tmp, contents)?;
    std::fs::rename(&tmp, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_or_partial_settings_load_with_defaults() {
        let s: Settings = serde_json::from_str(r#"{"theme":"Dark","zoom":1.5}"#).unwrap();
        assert_eq!(s.theme, ThemeKind::Dark);
        assert_eq!(s.zoom, 1.5);
        assert!(s.show_buttons);
        assert!(s.show_outline);
    }

    #[test]
    fn settings_round_trip() {
        let mut s = Settings::default();
        s.language = Some(Lang::Es);
        s.cursor.insert(PathBuf::from("/tmp/a.md"), 42);
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(serde_json::from_str::<Settings>(&json).unwrap(), s);
    }

    #[test]
    fn recent_list_has_no_repeats_and_a_limit() {
        let mut s = Settings::default();
        for i in 0..15 {
            s.push_recent(Path::new(&format!("/d/{i}.md")));
        }
        s.push_recent(Path::new("/d/3.md"));
        assert_eq!(s.recent.len(), MAX_RECENT);
        assert_eq!(s.recent[0], PathBuf::from("/d/3.md"));
        assert_eq!(s.recent.iter().filter(|p| p.ends_with("3.md")).count(), 1);
    }

    #[test]
    fn atomic_write_replaces_the_file() {
        let path =
            std::env::temp_dir().join(format!("light_md_rs_atomic_{}.md", std::process::id()));
        write_atomic(&path, b"one").unwrap();
        write_atomic(&path, b"two").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "two");
        std::fs::remove_file(&path).unwrap();
    }
}
