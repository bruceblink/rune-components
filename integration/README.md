# Real consumer source probes
These are isolated experimental consumers, not the actual production builds. For local/source-probe tests, prepare sibling checkouts at ../source/siftivra and ../source/roamsend-pr9 relative to the project root (exact revisions in compatibility-policy.json). No upstream product code is vendored. Run python scripts/verify_baseline.py --consumers and cargo test --locked --manifest-path integration/<name>/Cargo.toml. Default hosted CI does not require access to these external product repositories; paired probes become a release gate and must be run against actual source. Do not claim that these probes modify or replace the products.

## G3.3 immutable candidate
Use the exact same clean sibling checkouts as above. The independent manifests in candidate-siftivra and candidate-roamsend resolve the same immutable remote component and Rune sources; they deliberately reuse the same test source files rather than copy product code. Run:

```sh
python scripts/verify_baseline.py --consumers
python scripts/check_candidate_locks.py
cargo test --locked --manifest-path integration/candidate-siftivra/Cargo.toml -- --nocapture
cargo test --locked --manifest-path integration/candidate-roamsend/Cargo.toml -- --nocapture
```

The candidate policy is not a release policy. Candidate locks must not be submitted as actual product lockfiles; update both together after a new candidate is approved and regenerate both locks. See [G3.3 results](../docs/g33-paired-consumers.md).
