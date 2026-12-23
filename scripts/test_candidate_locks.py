import copy
import json
import tomllib
import unittest

from check_candidate_locks import ROOT, check_candidate


class CandidateGate(unittest.TestCase):
    def setUp(self):
        self.policy = json.loads((ROOT / "compatibility-policy.json").read_text())
        self.candidate = json.loads((ROOT / "integration/candidate-policy.json").read_text())
        root = ROOT / "integration/candidate-siftivra"
        self.lock = tomllib.loads((root / "Cargo.lock").read_text())
        self.manifest = tomllib.loads((root / "Cargo.toml").read_text())

    def check(self):
        return check_candidate(self.lock, self.manifest, self.policy, self.candidate)

    def test_actual_lock(self):
        self.check()

    def test_manifest_path_override(self):
        self.manifest["dependencies"]["rune-components"]["path"] = "../local"
        with self.assertRaises(ValueError):
            self.check()

    def test_transitive_git_drift(self):
        self.lock["package"].append({"name": "rune-other", "source": "git+https://example.invalid"})
        with self.assertRaises(ValueError):
            self.check()

    def test_duplicate_contracts(self):
        package = next(p for p in self.lock["package"] if p["name"] == "rune-component-contracts")
        self.lock["package"].append(copy.deepcopy(package))
        with self.assertRaises(ValueError):
            self.check()

    def test_never_production_eligible(self):
        self.candidate["production_eligible"] = True
        with self.assertRaises(ValueError):
            self.check()
