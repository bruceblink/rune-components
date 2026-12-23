"""Paired G3.3 candidate gate; deliberately distinct from release validation."""
import json
import pathlib
import tomllib

from check_consumer_locks import validate, validate_sources

ROOT = pathlib.Path(__file__).resolve().parents[1]


def check_candidate(lock, manifest, policy, candidate):
    if candidate.get("status") != "unreleased-candidate" or candidate.get("production_eligible") is not False:
        raise ValueError("expected an unreleased, non-production candidate")
    rune_source, component_source = validate_sources(lock, policy, candidate["component_commit"])
    for name in ("rune", "rune-kit-core", "rune-components", "rune-component-contracts"):
        dep = manifest["dependencies"][name]
        upstream = name in ("rune", "rune-kit-core")
        expected = (policy["rune_git_url"], policy["rune_commit"]) if upstream else (
            policy["rune_components_git_url"], candidate["component_commit"])
        if (dep.get("git"), dep.get("rev")) != expected or any(k in dep for k in ("path", "branch", "tag")):
            raise ValueError(f"{name}: manifest is not an exact Git pin")
        if not upstream and dep.get("version") != "=" + policy["rune_components_version"]:
            raise ValueError(f"{name}: manifest needs exact component version")
    for package in lock["package"]:
        source = package.get("source", "")
        if source.startswith("git+") and source not in (rune_source, component_source):
            raise ValueError(f"unexpected Git package: {package['name']}")
    # Probes must never be counted as a production lock acceptance.
    try:
        validate(lock, policy)
    except ValueError as err:
        if str(err) != "component is not formally released":
            raise
    else:
        raise ValueError("candidate passed production gate")
    return rune_source, component_source


def main():
    policy = json.loads((ROOT / "compatibility-policy.json").read_text())
    candidate = json.loads((ROOT / "integration/candidate-policy.json").read_text())
    results = []
    for name in ("siftivra", "roamsend"):
        directory = ROOT / "integration" / ("candidate-" + name)
        results.append(check_candidate(
            tomllib.loads((directory / "Cargo.lock").read_text()),
            tomllib.loads((directory / "Cargo.toml").read_text()), policy, candidate))
        print(f"{name}: PASS exact unreleased candidate pins; production gate rejected")
    if results[0] != results[1]:
        raise SystemExit("candidate sources differ")
    print("PASS: candidate locks agree; no production release")


if __name__ == "__main__":
    main()
