# Roadmap

What light_md_rs already does, and what is left to reach the Qt version of
[light_md](https://github.com/josel120/light_md) (and beyond).
Tick a box (`[x]`) and move the line to **Done** when a feature is finished. Open an issue (or
comment on one) before starting something big, so two people don't do the same work.

## Next (to match light_md 1.4)

- [ ] Export to PDF and print
- [ ] Spell checking (for example with the pure-Rust `spellbook` crate and Hunspell dictionaries)
- [ ] Paste pictures from the clipboard (saved in an `images` folder next to the document)
- [ ] Export to `.odt` (Word, LibreOffice, Google Docs)
- [ ] Interface in Portuguese, French and German
- [ ] Scroll the reading pane exactly to the clicked title (today it is proportional)
- [ ] Click checkboxes in the reading pane to tick them in the text
- [ ] Check for updates (GitHub releases)
- [ ] Windows installer that registers `.md` files; macOS `.app` bundle with the `.md` association
- [ ] Omarchy theme (follow the desktop theme live) and a "Minimal" theme
- [ ] Bold font in the writing pane (egui's default fonts have no bold variant)

## Ideas for later

- [ ] Arch `PKGBUILD`, Flatpak and Homebrew packages
- [ ] Web version (egui runs in the browser with WebAssembly)
- [ ] Syntax highlighting inside code blocks in the preview (`egui_commonmark`'s
      `better_syntax_highlighting` feature)

## Done

### Version 0.1
- [x] Two panes: writing on the left, live preview on the right
- [x] Formatting buttons and shortcuts (titles, bold, italic, strikethrough, link, lists,
      checklist, quote, picture, table, code block, separator line)
- [x] Syntax highlighting in the writing pane, following the theme
- [x] Tabs, each with its own undo history; reopened on the next start
- [x] Reopen each document at the cursor position where you left it
- [x] Outline panel that follows the cursor
- [x] Reader mode and distraction-free mode
- [x] Find and replace
- [x] Open, save, save as; drag and drop; "Open with" (path argument); safe saving
- [x] Recent documents
- [x] Export to HTML with embedded pictures
- [x] Crash recovery of unsaved changes
- [x] Themes (System, Light, Dark) and text size, remembered
- [x] Interface in English and Spanish
- [x] Unit tests and CI on Windows, macOS and Linux; binaries attached to releases
