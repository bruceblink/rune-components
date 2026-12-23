# Development roadmap
- G0–G2: prior source audit, reuse experiments, initial contracts, local Gallery, source probes. Prior native failures remain evidence, not completed gates.
- G3.0: independent skeleton, formal project license, Git-pinned Workspace, three hosted CI jobs, public docs, base tests. Native platform acceptance does not block this stage.
- G3.1: organize and stabilize initial component modules, additional state contract tests, public API compatibility and usability; no unnecessary duplicate Rune functionality.
- G3.2: semantic theme and Gallery stories, interactive states, typography/density/contrast/reduced motion, locale and accessibility.
- G3.3: pair real product integrations, preserve Siftivra U2 and RoamSend PR #9 phased plan. No silent UI rework.
- G4: prioritize new components by actual consumer needs: feedback/controls, navigation/layout, data views, overlays, mobile, streaming. Each has source-gap review and paired evidence.
- G4.1: typed persistent Status Notice, with explicit announcement policy, source review, Gallery and paired local probes (see docs/g41-status-notice.md). Do not introduce toast scheduling or product-specific workflow.
- G5: formal release gates, native window/IME/visual/device profiles, paired actual product builds and lock validation, license/asset review, approved release and rollback.
Native tests run throughout on GitHub-hosted or authorized dedicated device runners; actual devices needed for native acceptance. G3 development proceeds despite unavailable devices.
