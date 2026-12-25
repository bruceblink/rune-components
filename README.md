# Rune Components
A Rust component library built on Rune and Rune Kit Core, with explicit state contracts, semantic themes, and a runnable Gallery. Consumer targets: Siftivra, RoamSend, and Personal Agent Platform (PAP).

**Development status:** 0.1.0, unreleased. Components: Button, TextInput, Progress, Notice, StatusBadge (candidate). Native/device acceptance ongoing; not production-ready.

## Build and run
Rust 1.99.1 (rust-toolchain.toml). Cargo fetches Rune at the exact Git revision in Cargo.toml and Cargo.lock. No sibling Rune checkout is required.
```sh
cargo test --locked --workspace --features rune-components-gallery/visual
cargo clippy --locked --workspace --all-targets --features rune-components-gallery/visual --no-deps -- -D warnings
python scripts/verify_baseline.py
cargo run --locked -p rune-components-gallery --features visual -- --native
```
Headless screenshot reference (Python 3.11+, Pillow):
```sh
cargo build --locked -p rune-components-gallery --features visual
python scripts/run_localized_visual.py target/debug/rune-components-gallery
python scripts/check_localized_visual.py
```
Windows: append .exe to binary path. Native GUI needs a desktop/compositor; see docs/native-platform.md. CPU snapshots are not native window acceptance.

## Layout
- crates/contracts: pure Rust state and semantic theme contracts.
- crates/components: public wrappers and theme adapter. Stable facade for initial components; no UI renderer fork.
- apps/gallery: isolated development and test app.
- integration/: read-only product-source probes; optional and not part of the default workspace.
- scripts/: lock checks, visual evidence, native diagnostics.
- docs/: product, architecture, roadmap, release/acceptance.

See examples/README.md, benchmarks/README.md, CONTRIBUTING.md and docs/compatibility-policy.md. Source is GPL-3.0-or-later; Rune is an external MIT dependency (NOTICE). No public release or consumer migration yet.

当前设计边界、阶段状态和开发顺序见[设计与开发计划](docs/01-design-development-plan.md)。

## Compact status badge (G4.3)

Use `status_badge` or `status_badge_with_locale` for a static compact label; domain status and localized text remain host-owned. Use Notice when an announcement is required. For the synthetic three-consumer story, run the Gallery with `GALLERY_STORY=status-badge`; see [G4.3 extraction and compatibility](docs/g43-triad-status-badge.md). No consumer pins or production integrations are changed.

## Semantic theme profiles (G3.2)
Existing `theme_kit(theme)` preserves the initial reference styling. Use `themed_kit(theme, preferences, environment)` for deterministic profiles or `view_theme_kit(theme, preferences, cx)` once at the application root to follow system accessibility preferences. See [G3.2 design](docs/g32-theme-gallery.md).

The interactive Gallery supports density, text size, increased contrast, reduced motion and language switching. To run the additional CPU theme matrix after building the Gallery:
```sh
python scripts/run_theme_visual.py target/debug/rune-components-gallery
```

## Persistent feedback (G4.1)
Use `notice` or `notice_with_locale` with a host-provided nonblank message and explicit `NoticeState`. Visual tone does not choose an announcement policy. See [G4.1 design](docs/g41-status-notice.md). Run the opt-in CPU matrix with `python scripts/run_notice_visual.py target/debug/rune-components-gallery`.
