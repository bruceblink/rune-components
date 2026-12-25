# Rune Components engineering rules

## Authority and scope
- This project provides Rune components, not product business logic or a replacement renderer.
- Read docs/product-design.md, docs/architecture.md, docs/roadmap.md and compatibility-policy.json before changing code.
- Siftivra, RoamSend and PAP are the consumer requirements (only verified candidate/production status may be claimed). Never modify their repositories as part of component work without separate explicit authorization.
- Use Rust 1.99.1 as the tested baseline. Pin Rune and Rune Kit Core to the exact same full Git revision. No branch, path, or registry substitution in committed manifests for upstream Rune.
- Never silently move only one consumer to a new release. Use one exact component version and immutable published source across all three. No release claims based on development probes.

## Design
- Prefer Rune APIs and Rune Kit Core before wrappers, and wrappers before new components.
- Host owns business state, authorization, async I/O and persistence. Components return Rune El, do not duplicate the editor or render stack, and avoid frame-loop I/O.
- Pure contracts remain dependency-free. Keep the theme adapter in the facade until independent reuse justifies a separate crate.
- Preserve public APIs within a release candidate unless the change is explicit, tested, documented and reviewed. Maintain disabled/busy/readonly/verified/invalid semantics and locale/RTL boundaries.
- No product implementation, credentials, user data, proprietary assets or generated artifacts in git. Use synthetic cases. Keep upstream notices.

## Required work
- For a component change: source-gap review, public API/state tests, Gallery scenario, accessibility semantics, paired consumer evidence when applicable.
- Run cargo fmt --all --check; cargo clippy --locked --workspace --all-targets --features rune-components-gallery/visual --no-deps -- -D warnings; cargo test --locked --workspace --features rune-components-gallery/visual; python scripts/verify_baseline.py.
- Test lock gate: python -m unittest discover -s scripts -p 'test_*.py'.
- GitHub-hosted jobs establish platform-specific compile, headless and CPU visual evidence. Native smoke, actual IME, accessibility, display/GPU and device performance are distinct and must retain BLOCKED/NOT_RUN if unavailable.
- Do not weaken tests, skip failures, force-push, create release tags or publish without authorization. No secrets in logs. Do not equate a hosted runner with a physical desktop.
- Keep scoped commits, record decisions, update changelog and release notes. No generated artifacts in Git.
