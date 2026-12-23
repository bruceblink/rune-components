# G4.1 — Typed persistent status feedback

## Scope and source evidence

- Rune and Rune Kit Core remain pinned to 080b6271e3f0d3e15b2d7c0a718265217a6a8084. The existing `crates/rune-kit-core/src/containers/callout.rs` supplies the banner, wrapping, colors, icons, and roles. Rune's `crates/rune-el/src/a11y/roles/catalog.rs` supplies the status/polite and alert/assertive relationship. Do not duplicate either implementation.
- Siftivra efebfc344ae18397d2c218ee18735858fd86b619: `apps/desktop/src/ui_kit/mod.rs` defines NoticeTone::{Info, Error, Success, Warning, Offline}, status_notice, and a persistent status role for all five tones. Its UI Gallery exercises all five. This is a real reusable semantic requirement, not a request to replace its existing UI.
- RoamSend a073c577be17219466dcbe7ea9cb049457611735 (PR #9): `src/app_model.rs` defines TransferPhase including Finalizing, Completed and Failed; `prototypes/native-transfer-workspace/index.html` explicitly distinguishes role=status/polite and role=alert (ticket validation). Its Rune client remains a design, not an actual implementation.
- Gap: consumers can otherwise choose inconsistent live roles, color alone, blank messages, and confuse offline or transfer completion with verified success. A narrow typed contract addresses the gap; Kit's raw Callout stays available for arbitrary children/actions and structural variants.

## Component contract

- `rune_component_contracts::notice::{NoticeTone, NoticeAnnouncement, NoticeState, NoticeError}` is dependency-free. Tone is independent of the live announcement policy. Static is the conservative default; Polite is for status updates; Assertive is for urgent alerts only. An error is not automatically assertive.
- `rune_components::notice::{notice, notice_with_locale}` returns a Rune El or a typed error if the stable key or message is blank. The host owns the visible, already-localized message and must convey meaning in text. The wrapper maps to Callout with wrapped description and an accessible message, stable key, and reference locale metadata.
- Offline uses Kit neutral visuals, not an invented failure color. This is an explicit interim design; product visual review must approve its palette. No change is made to existing SemanticTheme tokens or earlier component APIs. Custom colors, actual app accessibility announcements and full RTL validation remain separate acceptance questions.
- No toast timer, queue, dismiss/retry callbacks, polling, I/O, domain validation, or persistence. Host owns these decisions. Notice success does not mark ProgressState::Verified or perform domain transitions.

## Acceptance and reproduction

- Workspace contract, headless, strict Clippy, formatting and locked source graph tests; check stable node identity and live role changes under an existing key.
- Gallery has five labeled notice cases in four reference locales, light and dark, and narrow width. Its opt-in CPU renderer script verifies 16 images, exact messages, geometry without overflow, and keeps the previous 64 visual cases unchanged. Dark stories additionally exercise larger text/high contrast/reduced motion at 2x scale.
- Separate local source probes in integration/siftivra/tests/notice.rs and integration/roamsend/tests/notice.rs use the pinned, clean consumer checkouts. Siftivra compares actual status_notice with the new facade; RoamSend reads prototype roles and projects real phase types into synthetic status messages. These tests do not mutate consumer repositories or claim production behavior or visual parity.
- Candidate G3.3 locks remain immutable and still point to G3.2; do not change one independently. G4.1 probes use both local development crates. A new paired immutable candidate is possible after merge and approval.

```sh
cargo test --locked --workspace --features rune-components-gallery/visual
cargo clippy --locked --workspace --all-targets --features rune-components-gallery/visual --no-deps -- -D warnings
python scripts/verify_baseline.py --consumers
cargo test --locked --manifest-path integration/siftivra/Cargo.toml
cargo test --locked --manifest-path integration/roamsend/Cargo.toml
cargo build --locked -p rune-components-gallery --features visual
python scripts/run_notice_visual.py target/debug/rune-components-gallery
```

G4.1 engineering exit requires all three hosted desktop CI jobs for the exact PR head, in addition to local evidence. Native OS accessibility and production integration remain separately unaccepted. No release or tag is authorized.

## Local evidence recorded 2026-12-23

Linux / Rust 1.99.1: 34 workspace Rust tests, strict Clippy and format check, exact source graph (including both local consumer checkouts), candidate lock gate, and 12 Python gate tests passed. Siftivra: 12 baseline tests plus 11 tests in the separate notice target (10 upstream tests repeated, 1 new integration test). RoamSend: 3 baseline tests plus 1 new integration test. Existing 32 localized and 32 theme CPU visual cases passed; all 16 new notice CPU visual cases passed. No physical device or native screen reader was exercised. CI is required independently.
