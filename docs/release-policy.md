# Release policy
Development 0.1.0, unpublished (publish=false). GPL-3.0-or-later, preserve MIT notices and all third-party licenses. Never reuse a publicly released version for different bytes. At release freeze approved Git commit, version, Rune revision, lock/artifact digests, toolchain, compatibility and platform matrix. Record API changes, migration, known limitations, and rollback.
1. Pass pinned dependency graph, format, lint, contracts, visual and native/device gates.
2. Complete both actual product integrations and validate actual locks at same revision. Probe evidence alone insufficient.
3. Review licenses/assets and provenance. User authorization needed for release tags, registry or binary publishing. Git source releases remain possible without crates.io.
4. Publish immutable manifest and checksums, update products via independent reviewed changes; coordinated rollback on failure.
