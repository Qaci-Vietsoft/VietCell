"""Release evidence, retries and artifact tampering must fail before publication."""
import base64
import copy
import hashlib
import io
import json
from pathlib import Path
import tempfile
import unittest
import zipfile

from release_package import verify
from release_policy import marker, names, published, resolve, version

REPO = "Qaci-Vietsoft/VietCell"
SHA = "a" * 40
TAG = "v0.1.0-rc.1"


class Evidence:
    def __init__(self):
        self.sha = SHA
        self.status = "ahead"  # Main has advanced beyond this valid release commit.
        self.package_version = "0.1.0"
        self.run = {"id": 7, "conclusion": "success", "status": "completed", "head_sha": SHA,
                    "head_branch": "main", "event": "push", "head_repository": {"full_name": REPO},
                    "path": ".github/workflows/ci.yml"}
        self.jobs = [{"name": "ci-gate", "status": "completed", "conclusion": "success"}]
        self.tag_reads = 0
        self.move_tag = False
        self.annotated = False

    def __call__(self, endpoint, **kwargs):
        if "/git/ref/tags/" in endpoint:
            self.tag_reads += 1
            sha = "b" * 40 if self.move_tag and self.tag_reads > 1 else self.sha
            return {"object": {"type": "tag" if self.annotated else "commit", "sha": sha}} if sha else None
        if "/git/tags/" in endpoint:
            return {"object": {"type": "commit", "sha": SHA}}
        if endpoint.endswith("/branches/main"):
            return {"commit": {"sha": SHA}}
        if "/compare/" in endpoint:
            return {"status": self.status}
        if "/contents/" in endpoint:
            cargo = f'[package]\nversion = "{self.package_version}"\n'.encode()
            return {"content": base64.b64encode(cargo).decode()}
        if "/workflows/ci.yml/runs?" in endpoint:
            return {"workflow_runs": [{"id": 7}]}
        if "/jobs?" in endpoint:
            return {"jobs": copy.deepcopy(self.jobs)}
        if "/actions/runs/" in endpoint:
            return copy.deepcopy(self.run)
        if "/releases/tags/" in endpoint:
            return None
        raise AssertionError("Unexpected API call: " + endpoint)


class ReleaseEvidence(unittest.TestCase):
    def test_stable_and_prerelease_tags(self):
        self.assertEqual(version("v0.1.0"), ("0.1.0", False))
        self.assertEqual(version(TAG), ("0.1.0", True))
        for tag in ("main", "v01.1.0", "v1.0", "v1.0.0-rc.01", "v1.0.0+build", "v1.0.0\n", "v1.0.0;echo"):
            with self.subTest(tag=tag), self.assertRaises(ValueError):
                version(tag)

    def test_older_verified_main_commit_and_annotated_tags_are_supported(self):
        evidence = Evidence()
        for annotated in (False, True):
            evidence.annotated = annotated
            plan = resolve(REPO, TAG, False, evidence)
            self.assertEqual(plan["revision"], SHA)
            self.assertEqual(plan["ci_run_id"], 7)
            self.assertTrue(plan["prerelease"])

    def test_missing_tag_is_allowed_only_for_read_only_dry_run(self):
        evidence = Evidence()
        evidence.sha = None
        self.assertFalse(resolve(REPO, TAG, True, evidence)["tag_exists"])
        with self.assertRaises(ValueError):
            resolve(REPO, TAG, False, evidence)

    def test_unmerged_or_diverged_commits_cannot_release(self):
        for status in ("behind", "diverged"):
            evidence = Evidence()
            evidence.status = status
            with self.subTest(status=status), self.assertRaises(ValueError):
                resolve(REPO, TAG, False, evidence)

    def test_tag_must_match_the_versions_in_both_apps(self):
        evidence = Evidence()
        evidence.package_version = "9.0.0"
        with self.assertRaises(ValueError):
            resolve(REPO, TAG, False, evidence)

    def test_unrelated_pr_fork_failed_or_wrong_sha_ci_cannot_release(self):
        for key, value in (("path", ".github/workflows/other.yml"), ("event", "pull_request"),
                           ("head_sha", "b" * 40), ("conclusion", "failure"),
                           ("head_repository", {"full_name": "fork/repo"})):
            evidence = Evidence()
            evidence.run[key] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                resolve(REPO, TAG, False, evidence)

    def test_skipped_gate_and_moving_tag_cannot_release(self):
        evidence = Evidence()
        evidence.jobs[0]["conclusion"] = "skipped"
        with self.assertRaises(ValueError):
            resolve(REPO, TAG, False, evidence)
        evidence = Evidence()
        evidence.move_tag = True
        with self.assertRaises(ValueError):
            resolve(REPO, TAG, False, evidence)

    def test_published_versions_require_complete_matching_evidence(self):
        release = {"draft": False, "tag_name": TAG, "prerelease": True, "body": marker(SHA),
                   "assets": [{"name": name, "state": "uploaded", "digest": "sha256:" + "c" * 64, "size": 10}
                              for name in names(TAG)]}
        self.assertTrue(published(release, TAG, SHA))
        for field, value in (("body", marker("b" * 40)), ("assets", []), ("prerelease", False)):
            candidate = copy.deepcopy(release)
            candidate[field] = value
            with self.subTest(field=field), self.assertRaises(ValueError):
                published(candidate, TAG, SHA)


def fixture(directory, change=None, corrupt_checksum=False, unsafe=False):
    binaries = {"vietcell.exe": b"desktop fixture", "vietcell-cli.exe": b"cli fixture"}
    info = {"commit": SHA, "version": TAG, "channel": "windows-release", "build_profile": "release",
            "dirty_worktree": False, "mvp_complete": False, "demo_cli_scenario_passed": True,
            "binaries": {name: hashlib.sha256(data).hexdigest() for name, data in binaries.items()}}
    if change:
        change(info)
    workbook = io.BytesIO()
    with zipfile.ZipFile(workbook, "w") as package:
        package.writestr("[Content_Types].xml", "<Types/>")
        package.writestr("xl/workbook.xml", "<workbook/>")
    archive, checksum, _ = names(TAG)
    path = directory / archive
    with zipfile.ZipFile(path, "w") as package:
        for name, data in binaries.items():
            package.writestr("VietCell/" + name, data)
        package.writestr("VietCell/BUILD-INFO.json", json.dumps(info))
        package.writestr("VietCell/Demo.xlsx", workbook.getvalue())
        for name in ("ATTRIBUTION.md", "Cargo.lock", "licences.toml", "README.md", "demo-progress.md", "third_party/be-vietnam-pro/OFL.txt"):
            package.writestr("VietCell/" + name, "notice fixture")
        if unsafe:
            package.writestr("VietCell/../../outside", "unsafe fixture")
    digest = "0" * 64 if corrupt_checksum else hashlib.sha256(path.read_bytes()).hexdigest()
    (directory / checksum).write_text(f"{digest}  {archive}\n", encoding="utf-8")


class ReleaseArtifact(unittest.TestCase):
    def test_verified_package_produces_a_source_and_ci_manifest(self):
        with tempfile.TemporaryDirectory() as root:
            directory = Path(root)
            fixture(directory)
            manifest = verify(directory, TAG, SHA, 7)
            self.assertEqual(manifest["source_revision"], SHA)
            self.assertEqual(manifest["ci_run_id"], 7)
            self.assertFalse(manifest["mvp_complete"])

    def test_checksum_tampering_and_archive_traversal_are_rejected(self):
        for kwargs in ({"corrupt_checksum": True}, {"unsafe": True}):
            with tempfile.TemporaryDirectory() as root:
                directory = Path(root)
                fixture(directory, **kwargs)
                with self.subTest(kwargs=kwargs), self.assertRaises(ValueError):
                    verify(directory, TAG, SHA, 7)

    def test_source_version_profile_dirty_worktree_and_demo_evidence_are_required(self):
        for field, value in (("commit", "b" * 40), ("version", "v9.0.0"), ("build_profile", "dev"),
                             ("dirty_worktree", True), ("demo_cli_scenario_passed", False), ("mvp_complete", True)):
            with tempfile.TemporaryDirectory() as root:
                directory = Path(root)
                fixture(directory, lambda info: info.update({field: value}))
                with self.subTest(field=field), self.assertRaises(ValueError):
                    verify(directory, TAG, SHA, 7)

    def test_binary_tampering_fails_even_when_zip_checksum_is_valid(self):
        with tempfile.TemporaryDirectory() as root:
            directory = Path(root)
            fixture(directory, lambda info: info["binaries"].update({"vietcell.exe": "0" * 64}))
            with self.assertRaises(ValueError):
                verify(directory, TAG, SHA, 7)


if __name__ == "__main__":
    unittest.main()
