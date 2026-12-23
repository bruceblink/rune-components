# G3.3 — Paired immutable candidate integration

Date: 2026-12-23. Status: G3.3 development probe; not production release.

本页记录对应以下固定快照。后续产品提交不自动继承这些结果。新旧来源差异和复核步骤见 [当前源码基线](../integration/README.md#当前源码基线)。

## Source receipts
- Siftivra: efebfc344ae18397d2c218ee18735858fd86b619, clean checkout. Its desktop manifest actually pins Rune 32ca207562f0f043d00773373f914f389ac7dc34; no shared kit dependency. U2 remains NOT_APPLICABLE until independently demonstrated benefit. Source: [desktop adapter](https://github.com/bruceblink/Siftivra/blob/efebfc344ae18397d2c218ee18735858fd86b619/apps/desktop/src/ui_kit/mod.rs), [U2 decision](https://github.com/bruceblink/Siftivra/blob/efebfc344ae18397d2c218ee18735858fd86b619/docs/ui/13-u2-adapter-decision.md).
- RoamSend: main 2a050cf6dfde11746c296f049b369288ab31b37d; [PR #9](https://github.com/bruceblink/roamsend/pull/9) head a073c577be17219466dcbe7ea9cb049457611735. Rune migration remains design/R0 planning, not an implemented Rune client. Probe reads real phase/progress model and CSS; the ticket UI is synthetic.
- Shared upstream Rune and Kit Core: 080b6271e3f0d3e15b2d7c0a718265217a6a8084 (0.0.1).
- Shared component and contracts candidate: d6cbe264d1fae5b2d55b3f8d2134270f02bbd930 (0.1.0, unreleased). This is the actual merged G3.2 main commit, not a local commit or floating branch. Its Git tree is 0d1a258483f0046f22e3fa85096c5f47b635f45d, identical to PR #2 head 4fd1b564d5aea3b904a299b97d7ef8255b524ce8.
- [G3.2 hosted CI](https://github.com/bruceblink/rune-components/actions/runs/51275847877): Linux, Windows and macOS success after macOS rerun (job 158488750560). Original macOS attempt was cancelled. No real OS-window/device acceptance inferred.

## Actual execution
- Linux, Rust 1.99.1: 12 Siftivra tests and 3 RoamSend tests from independent candidate Git manifests, repeated with --locked --offline. No failures on final runs. Both independent Cargo.lock files resolve identical immutable sources, including components/contracts, and pass the candidate gate. Production gate rejects the unreleased candidate.
- Siftivra actual adapter + theme: headless Button dispatch at most once while busy; search TextEdit synthetic IME preedit/commit, light/dark. Source adapter tests also cover focus/selection/pressed/loading. Shared busy node supplies structured busy semantics; source adapter now announces loading in label. No native IME acceptance.
- RoamSend real model: headless Button starts a synthetic receive once; ticket becomes read-only while active. Measured full progress is not verified. Explicit domain verification, completed phase and matching measurement must coincide in this probe. Stale flag cannot override failed/stopping/finalizing or invalid measurement. This is a probe projection, not a transfer protocol or product behavior change.
- Full Siftivra desktop export: Rust 1.100.1 (product baseline), Linux cargo check of actual desktop binary with same immutable Rune/Components dependencies succeeded, including locked offline repeat. An isolated export substituted only the enabled local-fixture refresh Button with shared Button and direct Kit palette mapping; retained the workspace guard, original key, label and domain callback. History and other branches untouched. Two existing unused-import warnings remain. This is compile evidence, not full application test, visual comparison or approved U2 replacement. No product repository was edited or pushed.
- Workspace: cargo fmt, clippy -D warnings, 31 Rust tests (including Gallery tests), local source graph gate and 12 Python tests passed. Native devices not run this stage.

## Theme result — migration remains gated
The strict semantic theme expects opaque control outline tokens with at least 3:1 contrast. A decorative separator is not necessarily a control outline.
- Siftivra actual separator alpha: light 0.13, dark 0.055. Direct opaque mapping is not possible without choosing background/compositing and control-outline semantics. First attempted direct conversion rejected alpha; final negative test records this difference rather than silently discarding alpha.
- RoamSend prototype line/surface ratio: light 1.477:1, dark 1.435:1 (computed from exact CSS tokens). These are decorative lines, not approved control outlines. Prototype also lacks distinct success/offline roles. No product palette was changed; the Kit-based probe bypasses the strict semantic-theme constructor and does not certify theme compliance.
- Decision: keep existing direct Kit compatibility for experiments. Require explicit product-owned control-outline roles and visual approval before a strict SemanticTheme migration. Do not weaken accessibility validation or redesign U2.

## Reproduction
See integration/README.md. The two candidate locks are versioned separately from the workspace and production release policy. Local source probe workspaces share test sources with the candidate workspaces. CI checks both candidate manifests and locks without requiring product source access. Run source probes with exact clean sibling product checkouts; production release remains blocked until actual product lockfiles, real integration and release approvals are available.

## Exit / next steps
G3.3 probe gate: PASS. Production integration: NOT_RUN for RoamSend; Siftivra compile experiment only, theme migration BLOCKED. Native device and OS input acceptance: NOT_RUN. Keep one approved Git candidate for both products; do not update only one product. G4 can prioritize real remaining feedback/control gaps independently without forcing UI rewrites; full release remains G5.

## 2026-12-23 来源快照说明

只读复核发现 Siftivra `main` 已前进到 `1a95f062e023ca492dc94dd7a23aff787d917b86`，比本页探针快照多 18 个提交。RoamSend PR #9 第 9 节仍描述 R0 规划。当前源码差异和下一步探针更新方式见[当前源码基线](../integration/README.md#当前源码基线)。本页原探针结果继续只适用于所记录的历史快照。G4.2 阶段顺序见[设计与开发计划](01-design-development-plan.md)。
