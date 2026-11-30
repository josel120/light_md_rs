# Contributing to light_md_rs

Thanks for wanting to help! Issues and pull requests are welcome in English or Spanish.

## Getting started

1. Install [Rust](https://rustup.rs/) (1.80 or later).
2. Fork the repository and clone your fork.
3. `cargo run` to start the app, `cargo test` to run the tests.

## Before opening a pull request

- `cargo fmt` and `cargo clippy --all-targets` should be clean (CI checks formatting).
- `cargo test` passes. New logic that does not need a window (like the functions in
  `src/formatting.rs`, `src/find.rs` or `src/outline.rs`) should come with tests.
- Keep the interface texts in everyday words, and add them to every language in `src/i18n.rs`.
- One feature or fix per pull request. Write "Closes #N" to close its issue when it is merged.
- Tick the item in [ROADMAP.md](ROADMAP.md) when you finish one.

## Where things are

See the "Project layout" table in the [README](README.md#project-layout). The window code
(`src/app.rs`) turns menus, buttons and shortcuts into `Action`s and runs them in one place
(`LightMd::run`), so a new feature usually means: a new `Action`, a menu item, a shortcut, and a
pure function that does the work.

## Releases

Push a tag like `v0.2.0`: CI builds Windows, macOS and Linux binaries and attaches them to a draft
release, ready for the maintainer to publish.
