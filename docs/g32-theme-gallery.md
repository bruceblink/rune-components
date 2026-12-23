# G3.2 — semantic theme and Gallery

## Upstream source basis (Rune 080b6271e3f0d3e15b2d7c0a718265217a6a8084)
- Kit tokens/kit.rs and metrics.rs provide typography, radii and per-ControlSize geometry. FieldMetrics uses a line-height floor; buttons and fields use Kit touch target floors.
- tokens/text_scale.rs provides Kit::with_text_scale; use it instead of duplicating font or glyph scaling. tokens/contrast.rs provides increased_contrast, legible_text and text_short_of_floor. tokens/legible.rs provides legible_on_all. The increased-contrast floor is 7:1 on evaluated body/semantic text and 4.5:1 on faint text; it does not certify every pixel, alpha overlay or accent-button state.
- Rune Cx system preferences supply text scale, increased contrast, reduced motion, and coarse touch controls. Cx::reduced_motion sets window-level policy for that commit. Invoke view_theme_kit once at the root view; a nested component must not override application-owned motion policy. System forced-colors, OS screen readers and actual IME remain native gates.
- Keep product's base canvas and accent unchanged, validate the supplied SemanticTheme before adaptation. Increased contrast adapts foregrounds and focus using upstream methods; preserve product authority. An impossible evaluated text combination returns ThemeError instead of suppressing the error. The offline token remains a pure role; no new offline component is introduced.

## Public API
- ThemePreferences, ThemeEnvironment, EffectivePreferences, Density and Spacing in dependency-free contracts; existing ThemeSpec/SemanticTheme remain unchanged.
- Density Reference preserves legacy output. Compact and Comfortable provide opt-in spacing, ordered button size metrics, field padding/height and progress height; the legacy nonmonotonic size table is deliberately retained under Reference for compatibility.
- Larger text is at least 125% of base (not 125% of system scale). The host's larger setting wins. Rune Kit owns the final text scaling limits and touch floors. Increased contrast and reduced motion are logical OR with system settings; they cannot opt out of system preferences.
- themed_kit is the deterministic pure-input adapter producing a Kit; it does not apply window motion. view_theme_kit reads Cx host preferences and applies the effective motion at root. The original theme_kit and kit functions remain unchanged. App chooses light/dark from its own policy; Gallery explicitly toggles appearance.
- No new crate, component or dependency. No product UI changes.

## Gallery evidence
- The interactive view places the three existing components first, then localized theme controls, locale and state controls, and implementation comparison. Stable keys and actual pressed-state metadata on toggles. Raw comparison remains raw, not promised to follow all Kit profile metrics.
- Original 32 reference scenes remain intact; clear ambient opt-in variables before running them.
- 32 additional CPU-rendered profile cases: four locales x two products x two appearances x two profiles. Compact is full measurement (not verified), 320 x 300 at 1x; Comfortable is verified with larger text, higher contrast and reduced motion, 390 x 340 at 2x. Check exact matrix, pixels, bounds, width, changed geometry, reduced-motion metadata and localized progress text.
- Test policy resolution, metric mapping, actual coarse-touch layout, state/focus preservation through theme/locale/system changes and interactive Gallery actions.
- Headless Runtime/CPU snapshots and hosted runner builds do not establish physical device, native visual/IME or OS accessibility acceptance.
