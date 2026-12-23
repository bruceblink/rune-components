# G3.1 — initial component engineering

## Source boundaries
- At the existing Rune revision, rune-kit-core controls/actions.rs exposes ControlSize, control_size, help and pressed; reuse them instead of making a second size system or tooltip. The new optional presentation does not change the host authorization contract. Original default remains Secondary/Regular.
- controls/text_input/input.rs exposes width(None), with the kit's default width otherwise. InputConfig and InputWidth are additive; InputOptions and InputPresentation remain constructible as before. Do not clone the editor or own the app's text buffer. Fill follows the parent layout; layout transitions need to settle before measuring the presented bounds.
- ProgressState::measured validates integer counts; is_fully_measured means valid measured work is complete, never verified. Fraction is only a display projection and may round up (including u64::MAX-1 out of u64::MAX). Verification remains explicit.
- Public module paths organize the existing facade and pure contracts without another crate. Root exports remain source-compatible. The theme adapter stays where it is until G3.2 or a demonstrated dependency need.

## Public entry points
- rune_components::button: ButtonPresentation, ControlSize, button_with_presentation; old button and button_with_intent remain.
- rune_components::text_input: InputConfig, InputWidth, input_with_config; all old input functions remain.
- rune_components::progress and rune_components::theme; old root exports remain.
- rune_component_contracts::{button,text_input,progress,theme,locale}; constructors and exact completion predicate are additive.

Gallery wrapped mode offers intent, size, toggle and input-width controls. The raw/kit modes remain reference comparisons, not alternative implementations of new component options. The original 32 locale/theme/product screenshots retain their defaults and verify the same requirements. Direct Runtime tests verify new size/width layout, toggle semantics, duplicate activation and text state across presentation updates.

## Evidence and gate
G3.0 Windows reference visual verification failed after all Rust tests/build succeeded: Python read UTF-8 JSON as CP1252. Explicit UTF-8 decoding and UTF-8 pipe output are required, tested with a non-UTF8 subprocess. Keep all 32 checks; exact case names must match. This fix requires real Windows CI, not just Linux simulation.
- Workspace format, strict Clippy, all contract and headless tests; new API and exact integer edge cases.
- Paired product source probes and unchanged dependency pins (not production migrations).
- Actual 32 CPU renderer stories across hosted CI. No OS-native or physical-device acceptance inferred.
- No new complex components, dependency upgrade, release, or product repository changes.
