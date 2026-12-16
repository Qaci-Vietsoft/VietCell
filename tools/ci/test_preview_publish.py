"""The rolling preview release must skip stale builds and replace, not duplicate, itself."""
import tempfile
import unittest
from pathlib import Path

from publish_preview import TAG, deliver

REPO = "Qaci-Vietsoft/VietCell"
SHA = "a" * 40


class FakeApi:
    def __init__(self, main_sha=SHA, release_exists=False):
        self.main_sha = main_sha
        self.release_exists = release_exists
        self.calls = []

    def __call__(self, endpoint, missing=False):
        self.calls.append(endpoint)
        if endpoint.endswith("/branches/main"):
            return {"commit": {"sha": self.main_sha}}
        if endpoint.endswith(f"/releases/tags/{TAG}"):
            if self.release_exists or not missing:
                return {"html_url": f"https://github.com/{REPO}/releases/tag/{TAG}"}
            return None
        raise AssertionError(f"unexpected endpoint: {endpoint}")


class PublishPreview(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.directory = Path(self.tmp.name)
        (self.directory / "VietCell-preview.zip").write_bytes(b"zip")
        (self.directory / "VietCell-preview.zip.sha256").write_text("deadbeef", encoding="utf-8")

    def tearDown(self):
        self.tmp.cleanup()

    def test_a_build_that_lost_the_race_to_a_newer_main_commit_is_not_published(self):
        api = FakeApi(main_sha="b" * 40)
        commands = []
        result = deliver(REPO, self.directory, SHA, request=api, run_command=commands.append)
        self.assertEqual(result, {"published": False, "reason": "main advanced past this build"})
        self.assertEqual(commands, [])

    def test_first_publish_creates_without_deleting_anything(self):
        api = FakeApi(release_exists=False)
        commands = []
        result = deliver(REPO, self.directory, SHA, request=api, run_command=commands.append)
        self.assertTrue(result["published"])
        self.assertEqual(result["url"], f"https://github.com/{REPO}/releases/tag/{TAG}")
        self.assertEqual(len(commands), 1)
        self.assertEqual(commands[0][:3], ["gh", "release", "create"])
        self.assertIn(str(self.directory / "VietCell-preview.zip"), commands[0])

    def test_a_later_build_deletes_the_previous_rolling_release_first(self):
        api = FakeApi(release_exists=True)
        commands = []
        deliver(REPO, self.directory, SHA, request=api, run_command=commands.append)
        self.assertEqual(len(commands), 2)
        self.assertEqual(commands[0], ["gh", "release", "delete", TAG, "--yes", "--cleanup-tag", "--repo", REPO])
        self.assertEqual(commands[1][:3], ["gh", "release", "create"])

    def test_no_files_to_publish_is_refused(self):
        empty = Path(tempfile.mkdtemp())
        api = FakeApi()
        with self.assertRaises(ValueError):
            deliver(REPO, empty, SHA, request=api, run_command=lambda *_: None)


if __name__ == "__main__":
    unittest.main()
