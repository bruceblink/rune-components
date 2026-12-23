# Acceptance standard
Record source, compile, headless Runtime, actual CPU visual, OS-native window, real device and real product evidence separately. PASS/FAIL/BLOCKED/NOT_RUN; no substitution.
G3.0 engineering gate: independent Git-pinned Workspace, GPL license, lock invariants, compile/test/format/lint, Gallery, CI definition and actual run evidence when available. Native hardware absence is not an initialization blocker.
G5 release gate: all three desktop platform native window, keyboard/mouse, physical IME, visual, accessibility and actual performance, plus paired actual product regression and release lock. No silent exclusions. Native CI hosted smoke covers virtual infrastructure only; physical device evidence must use appropriate dedicated runners. Mobile targets not validated.
