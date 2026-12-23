# Product design
Rune Components serves independent Rust native UI products. It reduces duplicate UI behavior, theme adaptation and acceptance costs by offering stable contracts above Rune and Rune Kit Core. Siftivra (information reading) and RoamSend (file transfer) are the first consumers. Each retains approved visual identity, routes, business state and data.
- Initial scope: Button (intent/disabled/busy/toggle), TextInput (editable/readonly/disabled/validation/locale/direction), Progress (unknown/measured/verified; 100% is not verified).
- G4.1: persistent Notice feedback (Info, Success, Warning, Error, Offline), separately typed static/polite/assertive announcements; host owns message and domain state.
- Shared theme roles: surface, text, accent, focus, semantic status, contrast, metrics. Product owns its palette. Gallery demonstrates sample mappings, not final brand approval.
- Non-goals: reinventing layout, GPU renderer, input editor or protocol, shipping pages or product navigation, cloning proprietary UI.
- A new component needs evidence from both consumers, or one clearly general use case and upstream gap, plus independent tests and Gallery stories.
- Success: measurable reuse, no regressions in approved product UI, one exact dependency baseline, reproducible release evidence.
