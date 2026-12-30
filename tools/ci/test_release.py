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

from release_package import verify, verify_platform
from release_policy import (PLATFORMS, archive_name, manifest_name, marker, names, published,
                            resolve, reusable_package, version)
from publish_release import deliver, expected_assets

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
        if "/workflows/release.yml/runs?" in endpoint:
            return {"workflow_runs": []}
        if "/jobs?" in endpoint:
            return {"jobs": copy.deepcopy(self.jobs)}
        if "/actions/runs/" in endpoint:
            return copy.deepcopy(self.run)
        if "/releases/tags/" in endpoint:
            return None
        raise AssertionError("Unexpected API call: " + endpoint)


class ReleaseEvidence(unittest.TestCase):
    def test_asset_names_follow_the_devops_contract(self):
        self.assertEqual(names("v1.2.0"), [
            "vietcell-1.2.0-windows-x64.zip", "vietcell-1.2.0-windows-x64.zip.sha256",
            "vietcell-1.2.0-macos-arm64.zip", "vietcell-1.2.0-macos-arm64.zip.sha256",
            "vietcell-1.2.0-linux-x64.zip", "vietcell-1.2.0-linux-x64.zip.sha256",
            "vietcell-1.2.0-manifest.json"])
        self.assertEqual(archive_name(TAG, "windows-x64"), "vietcell-0.1.0-rc.1-windows-x64.zip")
        with self.assertRaises(ValueError):
            archive_name("v1.2.0", "windows-arm64")
        with self.assertRaises(ValueError):
            names("1.2.0")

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

    def test_main_advancing_during_a_rehearsal_does_not_change_the_selected_source(self):
        evidence = Evidence()
        evidence.sha = None
        def advanced_main(endpoint, **kwargs):
            if endpoint.endswith("/branches/main"):
                return {"commit": {"sha": "b" * 40}}
            return evidence(endpoint, **kwargs)
        plan = resolve(REPO, TAG, True, advanced_main, candidate_revision=SHA)
        self.assertEqual(plan["revision"], SHA)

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

    def test_only_verified_unexpired_same_tag_and_source_rehearsal_can_be_promoted(self):
        run = {"path": ".github/workflows/release.yml", "head_sha": SHA, "event": "workflow_dispatch",
               "head_branch": "main", "head_repository": {"full_name": REPO}, "status": "completed", "conclusion": "success"}
        artifact = {"id": 9, "name": f"VietCell-release-{TAG}-{SHA}-1", "expired": False, "digest": "sha256:" + "c" * 64}
        gate = {"name": "deliver", "status": "completed", "conclusion": "success"}
        def request(endpoint):
            if "/workflows/" in endpoint:
                return {"workflow_runs": [{"id": 8}]}
            if "/jobs?" in endpoint:
                return {"jobs": [gate]}
            if "/artifacts?" in endpoint:
                return {"artifacts": [artifact]}
            return run
        self.assertEqual(reusable_package(REPO, TAG, SHA, request), ("9", "8"))
        for obj, field, value in ((artifact, "expired", True), (artifact, "name", "wrong-version"),
                                  (run, "head_sha", "b" * 40), (gate, "conclusion", "skipped"),
                                  (run, "head_repository", {"full_name": "fork/repo"})):
            original = obj[field]
            obj[field] = value
            with self.subTest(field=field):
                self.assertEqual(reusable_package(REPO, TAG, SHA, request), ("", ""))
            obj[field] = original


def fixture(directory, change=None, corrupt_checksum=False, unsafe=False, executable=True, skip=()):
    for platform in PLATFORMS:
        if platform not in skip:
            package_fixture(directory, platform, change, corrupt_checksum, unsafe, executable)


def package_fixture(directory, platform, change, corrupt_checksum, unsafe, executable):
    suffix = ".exe" if platform.startswith("windows-") else ""
    binaries = {"vietcell" + suffix: b"desktop fixture " + platform.encode(),
                "vietcell-cli" + suffix: b"cli fixture " + platform.encode()}
    info = {"commit": SHA, "version": TAG, "channel": "release", "platform": platform,
            "build_profile": "release", "dirty_worktree": False, "mvp_complete": False,
            "demo_cli_scenario_passed": True,
            "binaries": {name: hashlib.sha256(data).hexdigest() for name, data in binaries.items()}}
    if change:
        change(info)
    workbook = io.BytesIO()
    with zipfile.ZipFile(workbook, "w") as package:
        package.writestr("[Content_Types].xml", "<Types/>")
        package.writestr("xl/workbook.xml", "<workbook/>")
    archive = archive_name(TAG, platform)
    path = directory / archive
    with zipfile.ZipFile(path, "w") as package:
        for name, data in binaries.items():
            entry = zipfile.ZipInfo("VietCell/" + name)
            entry.external_attr = (0o100755 if executable else 0o100644) << 16
            package.writestr(entry, data)
        package.writestr("VietCell/BUILD-INFO.json", json.dumps(info))
        package.writestr("VietCell/Demo.xlsx", workbook.getvalue())
        for name in ("ATTRIBUTION.md", "Cargo.lock", "licences.toml", "README.md", "demo-progress.md", "third_party/be-vietnam-pro/OFL.txt"):
            package.writestr("VietCell/" + name, "notice fixture")
        if unsafe:
            package.writestr("VietCell/../../outside", "unsafe fixture")
    digest = "0" * 64 if corrupt_checksum else hashlib.sha256(path.read_bytes()).hexdigest()
    (directory / (archive + ".sha256")).write_text(f"{digest}  {archive}\n", encoding="utf-8")


class ReleaseArtifact(unittest.TestCase):
    def test_verified_package_produces_a_source_and_ci_manifest(self):
        with tempfile.TemporaryDirectory() as root:
            directory = Path(root)
            fixture(directory)
            manifest = verify(directory, TAG, SHA, 7)
            self.assertEqual(manifest["source_revision"], SHA)
            self.assertEqual(manifest["ci_run_id"], 7)
            self.assertFalse(manifest["mvp_complete"])
            self.assertEqual([package["archive"] for package in manifest["packages"]],
                             [archive_name(TAG, platform) for platform in PLATFORMS])
            self.assertEqual(set(manifest["packages"][2]["binaries"]), {"vietcell", "vietcell-cli"})

    def test_every_default_platform_is_required(self):
        for platform in PLATFORMS:
            with tempfile.TemporaryDirectory() as root:
                directory = Path(root)
                fixture(directory, skip=(platform,))
                with self.subTest(platform=platform), self.assertRaises(FileNotFoundError):
                    verify(directory, TAG, SHA, 7)

    def test_unix_binaries_must_stay_executable(self):
        with tempfile.TemporaryDirectory() as root:
            directory = Path(root)
            fixture(directory, executable=False)
            verify_platform(directory, TAG, SHA, "windows-x64")
            for platform in ("macos-arm64", "linux-x64"):
                with self.subTest(platform=platform), self.assertRaises(ValueError):
                    verify_platform(directory, TAG, SHA, platform)

    def test_archive_must_declare_its_own_platform(self):
        with tempfile.TemporaryDirectory() as root:
            directory = Path(root)
            fixture(directory, lambda info: info.update({"platform": "windows-x64"}))
            with self.assertRaises(ValueError):
                verify_platform(directory, TAG, SHA, "linux-x64")

    def test_checksum_tampering_and_archive_traversal_are_rejected(self):
        for kwargs in ({"corrupt_checksum": True}, {"unsafe": True}):
            with tempfile.TemporaryDirectory() as root:
                directory = Path(root)
                fixture(directory, **kwargs)
                with self.subTest(kwargs=kwargs), self.assertRaises(ValueError):
                    verify(directory, TAG, SHA, 7)

    def test_source_version_profile_dirty_worktree_and_demo_evidence_are_required(self):
        for field, value in (("commit", "b" * 40), ("version", "v9.0.0"), ("build_profile", "dev"),
                             ("dirty_worktree", True), ("demo_cli_scenario_passed", False), ("mvp_complete", True),
                             ("channel", "windows-release")):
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


class ReleaseServer:
    def __init__(self, directory):
        self.evidence = Evidence()
        self.release = None
        self.mutations = []
        self.directory = directory

    def request(self, endpoint, method="GET", data=None, **kwargs):
        if method == "POST":
            self.mutations.append("POST")
            self.release = {**data, "id": 17, "html_url": "https://example.test/release", "assets": []}
            return copy.deepcopy(self.release)
        if method == "PATCH":
            self.mutations.append("PATCH")
            if len(self.release["assets"]) != len(names(TAG)):
                raise AssertionError("Publishing before every asset is uploaded")
            self.release.update(data)
            return copy.deepcopy(self.release)
        if "/releases/" in endpoint:
            return copy.deepcopy(self.release)
        return self.evidence(endpoint, **kwargs)

    def upload(self, arguments):
        self.mutations.append("upload")
        self.assert_upload(arguments)
        name = Path(arguments[4]).name
        metadata = expected_assets(self.directory, TAG)[name]
        self.release["assets"].append({"name": name, "state": "uploaded", **metadata})

    @staticmethod
    def assert_upload(arguments):
        if arguments[:4] != ["gh", "release", "upload", TAG] or "--clobber" in arguments:
            raise AssertionError("Unexpected upload or overwrite")


class ReleaseDelivery(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.directory = Path(self.temp.name)
        fixture(self.directory)
        manifest = verify(self.directory, TAG, SHA, 7)
        (self.directory / manifest_name(TAG)).write_text(json.dumps(manifest), encoding="utf-8")
        self.server = ReleaseServer(self.directory)

    def deliver(self, dry_run=False, upload=None):
        return deliver(REPO, self.directory, TAG, SHA, dry_run, self.server.request, upload or self.server.upload)

    def test_dry_run_verifies_everything_without_tag_release_or_asset_writes(self):
        self.server.evidence.sha = None
        self.assertTrue(self.deliver(dry_run=True)["dry_run"])
        self.assertEqual(self.server.mutations, [])
        self.assertIsNone(self.server.release)
        self.assertIsNone(self.server.evidence.sha)

    def test_release_publishes_only_after_all_assets_and_repeat_is_read_only(self):
        self.assertFalse(self.deliver()["already_published"])
        self.assertEqual(self.server.mutations, ["POST", *["upload"] * len(names(TAG)), "PATCH"])
        self.assertTrue(self.server.release["prerelease"])
        self.assertEqual(self.server.release["make_latest"], "false")
        self.server.mutations.clear()
        self.assertTrue(self.deliver()["already_published"])
        self.assertEqual(self.server.mutations, [])

    def test_partial_upload_retries_use_the_same_artifact_and_keep_the_existing_asset(self):
        def interrupted(arguments):
            self.server.upload(arguments)
            raise RuntimeError("Simulated interrupted upload")
        with self.assertRaises(RuntimeError):
            self.deliver(upload=interrupted)
        self.assertTrue(self.server.release["draft"])
        self.assertEqual(len(self.server.release["assets"]), 1)
        self.deliver()
        self.assertEqual(self.server.mutations.count("POST"), 1)
        self.assertEqual(self.server.mutations.count("upload"), len(names(TAG)))
        self.assertFalse(self.server.release["draft"])

    def test_conflicting_asset_or_moving_tag_never_publishes(self):
        self.server.release = {"id": 17, "draft": True, "body": marker(SHA), "assets": [
            {"name": names(TAG)[0], "state": "uploaded", "digest": "sha256:" + "0" * 64, "size": 1}]}
        with self.assertRaises(ValueError):
            self.deliver()
        self.assertEqual(self.server.mutations, [])
        self.server.release = None
        def moved(arguments):
            self.server.upload(arguments)
            self.server.evidence.sha = "b" * 40
        with self.assertRaises(ValueError):
            self.deliver(upload=moved)
        self.assertNotIn("PATCH", self.server.mutations)
        self.assertTrue(self.server.release["draft"])


if __name__ == "__main__":
    unittest.main()
