# Architecture
Application -> rune-components (facade returning Rune El) -> Rune Kit Core / Rune.
Application and facade consume rune-component-contracts (dependency-free). Gallery/probes are consumers, never dependencies of production library.
- Keep semantic state, validation and reference theme data in contracts; palette/metrics mapping in facade. No separate theme crate at initialization: it would not yet own an independent dependency boundary. Split only after real reuse proves value.
- Preserve verified G2.2 API and state behavior: host rechecks Button authorization, host owns TextEdit and domain Progress verification. Never treat a visual disabled flag as authorization. No duplicate editors.
- Reuse Rune i18n negotiation, direction, event loop, render and window platform features. Locale is four reference languages, not a full locale engine. Keep full RTL/accessibility/IME native validation separate.
- Exact Git revision for both upstream crates; local sibling workspace dependencies for our two crates with exact version. Cargo.lock checked in. Product releases use exact Git rev for both Rune Components crates, not floating branches.
- Keep native device workload isolated to Gallery; default component library must not pull test-hooks or frame-profile.
