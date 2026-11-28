# PanelOS German UI Implementation Plan

**Goal:** The panel's own interface (not the HA dashboard) in German, through Slint's bundled translations and a matching catalogue for Rust-side messages.

**Architecture:** `.slint` strings are wrapped in `@tr()`; `build.rs` bundles the catalogues from `app/ui/i18n` and generates a lookup table for Rust messages. A `language` setting on the panel picks the catalogue; empty follows the system locale, then English.

**Tech Stack:** Rust, Slint 1.19, Buildroot cross build (`tools/build_app.sh`, `tools/build_ui_bundle.sh`).

## Tasks

- [x] Branch `feat/i18n-german`; bundle translations in `build.rs`; add `language` to `Settings`; `i18n` module with `init`, `pick`, `t`.
- [x] Wrap user-visible `.slint` literals (`text`, `title`, `label`, `placeholder-text`, `accessible-label`, `tooltip`) in `@tr()`; 299 places, 193 unique strings.
- [x] German catalogue `app/ui/i18n/de/LC_MESSAGES/nspanel-app.po` with 159 translations; the rest falls back to English.
- [ ] Build the GPU app and check the Slint compile + Rust build.
- [ ] Build the UI bundle, install it on the panel, set `language: de`, screenshot the German pages.
- [ ] Commit, push to the fork, open the PR.
