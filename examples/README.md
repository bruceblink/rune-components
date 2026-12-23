# Examples
The runnable initial examples live in apps/gallery; pick product, theme and locale with GALLERY_PRODUCT, GALLERY_THEME and GALLERY_LOCALE. Do not create duplicate UI implementations simply for examples. New standalone examples should consume rune-components public API, not private product modules.

## G3.1 component API (host-owned state)

```rust
use rune_components::{ButtonState, ButtonPresentation, ControlSize, Intent, button_with_presentation};
fn render(kit: &rune_kit_core::Kit) -> rune::El {
button_with_presentation(
    "refresh", "Refresh", ButtonState::new(true),
    ButtonPresentation { intent: Intent::Primary, size: ControlSize::Regular, help: Some("Refresh feed") },
    kit, |_: &mut ()| {},
)
}
```

Real hosts must recheck domain authorization and update busy state atomically with their action. For fields use InputConfig with InputWidth::Fill to follow the parent; keep the existing InputPresentation for locale/direction. Construct progress with ProgressState::measured(done,total) and use is_fully_measured only for measured completion, not verification. See docs/g31-component-engineering.md.

Gallery wrapped mode exposes size, intent, toggle, width, validation, and locale fixtures. Set GALLERY_BUTTON_SIZE=mini|small|regular|large|extra-large and GALLERY_INPUT_WIDTH=fill for explicit snapshots; regular and kit-default remain the reference matrix.
