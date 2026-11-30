# light_md_rs

**English** | [Español](README.es.md)

A lightweight Markdown editor with live preview, written in Rust. It is a port of
[light_md](https://github.com/josel120/light_md) (C++ / Qt 6) to Rust with
[egui](https://github.com/emilk/egui): one small native binary, no Qt to install.

Write on the left, see the formatted result on the right. Format with the buttons at the top,
no Markdown required. Prefer a quieter layout? Hide the buttons with **Ctrl+Shift+B**, or use
**Options** (every action has a shortcut).

> **Status: early (0.1).** The core editor works; some features of the Qt version are still on
> the [roadmap](ROADMAP.md). Contributions are very welcome.

## What it does

- **Two panes**: writing on the left, instant preview on the right (tables, checklists,
  pictures, code blocks).
- **Formatting buttons in everyday words**: Big title, Subtitle, Bold, Italic, Link, lists,
  checklist, quote, table, code block, picture. Each one has a shortcut.
- **Syntax highlighting** in the writing pane: bigger titles, emphasis, links and code stand out,
  quotes are dimmed; the Markdown symbols stay visible in a quieter color.
- **Tabs**: several documents open at once, each with its own undo history. They come back the
  next time you start the app, with the cursor where you left it.
- **Outline** panel: every title and subtitle, nested. Click one to jump to it; it marks the
  section you are in. **Ctrl+Shift+O** hides it.
- **Reader** mode (**Ctrl+R** / **Ctrl+E**) and **distraction-free** mode (**F11**: full screen,
  only your text in a centered column).
- **Find and replace** (Ctrl+F, Ctrl+H, F3 / Shift+F3, match case, replace all).
- Open and save `.md` files, also by **dragging them onto the window** or with "Open with"
  (the file path as an argument). Saving is safe: the original is kept if writing fails.
- **Recent documents** menu.
- **Export to HTML**: one self-contained page, with the pictures next to the document embedded.
- **Never lose your work**: a few seconds after each change, a recovery copy is kept. If the app
  or the computer crashes, light_md offers to restore your unsaved changes.
- **Themes**: System, Light and Dark. **Bigger or smaller text** with Ctrl+Plus / Ctrl+Minus /
  Ctrl+0 or Ctrl + mouse wheel. Both are remembered.
- Interface in **English and Spanish**; it follows your system language, and
  **Options → Language** changes it.
- Synchronized scrolling between the panes, word count and line number, unsaved-changes
  warning (also when closing the window).

## Download

Prebuilt binaries for Windows, macOS and Linux are attached to each
[release](https://github.com/josel120/light_md_rs/releases). Every push also builds them as
artifacts of the [CI workflow](https://github.com/josel120/light_md_rs/actions).

## Build from source

You need [Rust](https://rustup.rs/) 1.80 or later.

```bash
git clone https://github.com/josel120/light_md_rs
cd light_md_rs
cargo run --release
```

The binary is `target/release/light_md` (`light_md.exe` on Windows). Open a file directly with
`light_md notes.md`.

On Linux you may need a few system libraries first (Debian / Ubuntu):

```bash
sudo apt-get install libxkbcommon-dev libgl1-mesa-dev libwayland-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
```

On Arch / Omarchy: `sudo pacman -S --needed base-devel libxkbcommon wayland mesa`.

To install for your user on Linux, copy `target/release/light_md` to `~/.local/bin`,
`packaging/linux/light_md.desktop` to `~/.local/share/applications` and
`packaging/linux/light_md.svg` to `~/.local/share/icons/hicolor/scalable/apps`.

## Keyboard shortcuts

| Action | Shortcut |
| --- | --- |
| Show / hide buttons | Ctrl+Shift+B |
| Edit document / Read only | Ctrl+E / Ctrl+R or Esc |
| Distraction-free (full screen, only the text) | F11 (Esc leaves) |
| Show / hide the outline | Ctrl+Shift+O |
| New tab / Open / Save / Save as | Ctrl+N / Ctrl+O / Ctrl+S / Ctrl+Shift+S |
| Close tab / Next tab / Previous tab | Ctrl+W / Ctrl+Tab / Ctrl+Shift+Tab |
| Export to HTML | Ctrl+Shift+E |
| Undo / Redo | Ctrl+Z / Ctrl+Shift+Z |
| Bold / Italic / Strikethrough / Link | Ctrl+B / Ctrl+I / Ctrl+Shift+X / Ctrl+K |
| Big title / Subtitle / Title 3 | Ctrl+1 / Ctrl+2 / Ctrl+3 |
| Bullet / Numbered / Checklist / Quote | Ctrl+Shift+8 / Ctrl+Shift+7 / Ctrl+Shift+9 / Ctrl+Shift+. |
| Insert picture / table / code block / separator line | Ctrl+Shift+P / Ctrl+Shift+T / Ctrl+Shift+C / Ctrl+Shift+L |
| Bigger / smaller / normal text | Ctrl++ / Ctrl+- / Ctrl+0, or Ctrl + mouse wheel |
| Find / Replace | Ctrl+F / Ctrl+H (Esc closes the find bar) |
| Next / previous match | F3 / Shift+F3 |
| Theme System / Light / Dark | Ctrl+Shift+1 / Ctrl+Shift+2 / Ctrl+Shift+4 |
| Help | F1 |

On macOS, use **Cmd** instead of Ctrl.

## Project layout

| File | What it does |
| --- | --- |
| `src/main.rs` | Starts the window |
| `src/app.rs` | The window: menus, buttons, tabs, panes, outline, find bar, dialogs |
| `src/formatting.rs` | The formatting buttons, as pure functions on text + selection |
| `src/highlight.rs` | Syntax highlighting of the writing pane |
| `src/outline.rs` | Titles for the outline panel |
| `src/find.rs` | Find and replace |
| `src/export.rs` | Export to HTML (pictures embedded) |
| `src/session.rs` | Settings, recent documents, open tabs, crash recovery, safe saving |
| `src/i18n.rs` | Interface texts (English, Spanish) |

## Run the tests

```bash
cargo test
```

The formatting functions, find and replace, the outline, the syntax highlighting, the HTML
export and the settings have unit tests. CI runs them on Windows, macOS and Linux for every push,
together with `cargo fmt` and `cargo clippy`.

## Contributing

Issues and pull requests are welcome, in English or Spanish. See [CONTRIBUTING.md](CONTRIBUTING.md)
and pick something from the [roadmap](ROADMAP.md). A new interface language is a good first
contribution: add a `Tr` in `src/i18n.rs` and the compiler tells you every text that is missing.

## License

MIT. See [LICENSE](LICENSE).
