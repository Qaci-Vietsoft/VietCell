"""CI changes must not publish PR/stale/failed builds or prune useful active caches."""
import copy
import unittest

from cache_maintenance import deletion_plan
from resolve_preview import eligible, resolve

SHA = "a" * 40
REPO = "Qaci-Vietsoft/VietCell"


def run():
    return {"conclusion": "success", "status": "completed", "head_sha": SHA,
            "head_branch": "main", "event": "push", "head_repository": {"full_name": REPO},
            "path": ".github/workflows/ci.yml"}


GATE = [{"name": "ci-gate", "status": "completed", "conclusion": "success"}]


class PreviewPolicy(unittest.TestCase):
    def test_successful_current_main_can_publish(self):
        self.assertTrue(eligible(run(), SHA, REPO, GATE))

    def test_stale_failed_pending_pr_and_fork_runs_cannot_publish(self):
        for key, value in [("head_sha", "b" * 40), ("conclusion", "failure"),
                           ("status", "in_progress"), ("head_branch", "feature"),
                           ("event", "pull_request"), ("head_repository", {"full_name": "fork/repo"})]:
            candidate = run()
            candidate[key] = value
            with self.subTest(key=key):
                self.assertFalse(eligible(candidate, SHA, REPO, GATE))

    def test_missing_skipped_or_failed_gate_is_never_success(self):
        for conclusion in ("skipped", "failure", "cancelled", None):
            self.assertFalse(eligible(run(), SHA, REPO, [{"name": "ci-gate", "status": "completed", "conclusion": conclusion}]))
        self.assertFalse(eligible(run(), SHA, REPO, []))

    def test_unrelated_workflow_cannot_claim_the_same_successful_sha(self):
        candidate = run()
        candidate["path"] = ".github/workflows/other.yml"
        data = {f"repos/{REPO}/branches/main": {"commit": {"sha": SHA}},
                f"repos/{REPO}/actions/runs/7": candidate}
        self.assertIsNone(resolve(REPO, "workflow_run", {"workflow_run": {"id": 7}}, data.__getitem__))

    def test_manual_preview_resolves_evidence_before_selecting_a_revision(self):
        def api(endpoint):
            if endpoint.endswith("/branches/main"):
                return {"commit": {"sha": SHA}}
            if "/workflows/ci.yml/runs?" in endpoint:
                return {"workflow_runs": [{"id": 7}]}
            if "/jobs?" in endpoint:
                return {"jobs": copy.deepcopy(GATE)}
            return run()
        self.assertEqual(resolve(REPO, "workflow_dispatch", {}, api), SHA)

    def test_main_advancing_during_verification_does_not_publish_the_stale_run(self):
        branch_reads = 0
        def api(endpoint):
            nonlocal branch_reads
            if endpoint.endswith("/branches/main"):
                branch_reads += 1
                return {"commit": {"sha": SHA if branch_reads == 1 else "b" * 40}}
            if "/jobs?" in endpoint:
                return {"jobs": copy.deepcopy(GATE)}
            return run()
        self.assertIsNone(resolve(REPO, "workflow_run", {"workflow_run": {"id": 7}}, api))


def cache(cache_id, key, ref="refs/heads/main"):
    return {"id": cache_id, "key": key, "ref": ref, "created_at": f"2026-12-{cache_id:02d}T00:00:00Z"}


class CachePolicy(unittest.TestCase):
    def test_active_pr_and_unknown_branch_caches_are_preserved(self):
        caches = [cache(1, "legacy", "refs/pull/12/merge"), cache(2, "legacy", "refs/pull/13/merge"),
                  cache(3, "custom", "refs/heads/feature")]
        self.assertEqual(deletion_plan(caches, {13}), [1])

    def test_each_native_os_keeps_two_recent_snapshots(self):
        caches = [cache(i, f"ci-v4-native-Windows-X64-rust-1.100.1-{i}") for i in range(1, 5)]
        caches += [cache(5, "ci-v4-native-Linux-X64-rust-1.100.1-5")]
        self.assertEqual(deletion_plan(caches, set()), [1, 2])

    def test_wasm_retention_is_separate_from_native(self):
        caches = [cache(1, "ci-v4-wasm-Linux-X64-rust-1.100.1-1"),
                  cache(2, "ci-v4-wasm-Linux-X64-rust-1.100.1-2"),
                  cache(3, "ci-v4-native-Linux-X64-rust-1.100.1-3")]
        self.assertEqual(deletion_plan(caches, set()), [1])

    def test_legacy_main_cache_waits_for_replacement_on_the_same_os(self):
        caches = [cache(1, "Windows-rust-1.100.1-cargo-v3-old"),
                  cache(2, "Linux-cargo-v1-old"), cache(3, "ci-v4-native-Linux-X64-rust-1.100.1-new")]
        self.assertEqual(deletion_plan(caches, set()), [2])

    def test_release_cache_keeps_one_snapshot_without_pruning_native(self):
        caches = [cache(1, "ci-v4-release-Windows-X64-rust-1.100.1-old"),
                  cache(2, "ci-v4-release-Windows-X64-rust-1.100.1-new"),
                  cache(3, "ci-v4-native-Windows-X64-rust-1.100.1-current")]
        self.assertEqual(deletion_plan(caches, set()), [1])


if __name__ == "__main__":
    unittest.main()
