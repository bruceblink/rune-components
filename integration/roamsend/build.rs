// Extract exact, dependency-free product source slice into build OUT_DIR only.
// The source remains in the pinned product checkout, not in the component distribution.
use std::{fs, path::PathBuf};
fn main() {
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../source/roamsend-pr9/src/app_model.rs");
    println!("cargo:rerun-if-changed={}", src.display());
    let s = fs::read_to_string(&src).expect("pinned RoamSend source");
    let phase_start = s
        .find("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub(crate) enum TransferPhase")
        .unwrap();
    let phase_end = s[phase_start..]
        .find("// Keep the diagnostic contract")
        .unwrap()
        + phase_start;
    let impl_start = s.find("impl TransferPhase {").unwrap();
    let impl_end = s[impl_start..].find("pub(crate) fn state_label").unwrap() + impl_start;
    let start = s
        .find("#[derive(Clone, Debug, Default)]\npub(crate) struct Progress")
        .unwrap();
    let end = s[start..]
        .find("#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]")
        .unwrap()
        + start;
    let content = format!(
        "{}\n{}\n{}",
        &s[phase_start..phase_end],
        &s[impl_start..impl_end],
        &s[start..end]
    );
    fs::write(
        PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("product_slice.rs"),
        content,
    )
    .unwrap();
}
