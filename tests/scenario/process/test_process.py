"""Independent, provisional process-tool scenarios derived from the proposal.

Only the public CLI and its document inputs are exercised.  Synthetic reviewer
records below are fixture data; they are never evidence of human acceptance.
Set PROCESS_SCENARIO_EVIDENCE_DIR to save every CLI invocation as JSON evidence.
"""

from __future__ import annotations

from collections import Counter
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


REPO = Path(__file__).resolve().parents[3]
TOOL = REPO / "tools/process/check.py"
SEED = Path(__file__).parent / "fixtures"
PROCESS = Path("docs/process")
PUBLIC_WBS = Path("docs/reference/cel-demo-scope.json")
MANIFEST = Path("docs/quy-trinh/SOURCE.json")
TABLES = ("wbs.csv", "daily.csv", "changes.csv", "releases.csv", "tests.csv", "defects.csv")
LEGACY_COMPLETED = (
    "foundation-core-and-command-model",
    "runnable-shell-and-feature-reachability",
)
SYNTHETIC_EVIDENCE = "docs/process/evidence/scenario-only.md"


def read_json(path: Path):
    return json.loads(path.read_text(encoding="utf-8-sig"))


def write_json(path: Path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def read_csv(path: Path):
    with path.open(encoding="utf-8-sig", newline="") as stream:
        reader = csv.DictReader(stream)
        return reader.fieldnames, list(reader)


def write_csv(path: Path, headers, rows):
    with path.open("w", encoding="utf-8", newline="") as stream:
        writer = csv.DictWriter(stream, fieldnames=headers)
        writer.writeheader()
        writer.writerows(rows)


class ProcessScenarioTests(unittest.TestCase):
    """Pre-G1 tooling checks: no product or release acceptance is asserted."""

    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="vietcell-independent-process-")
        self.addCleanup(self.temporary.cleanup)
        self.workspace = Path(self.temporary.name)
        self.root = self.workspace / "repo"
        self.root.mkdir()
        # Copy an explicit, small set of data files, never the repository/build.
        for relative in (
            *(PROCESS / name for name in TABLES),
            PROCESS / "release.json",
            PROCESS / "source-snapshot.json",
            PROCESS / "m1-readiness.md",
            PUBLIC_WBS,
        ):
            target = self.root / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(SEED / relative, target)
        evidence = self.root / SYNTHETIC_EVIDENCE
        evidence.parent.mkdir(parents=True, exist_ok=True)
        evidence.write_text("SCENARIO DATA ONLY. Not human review or release acceptance.\n", encoding="utf-8")
        # Replace product evidence references with one fixture file consistently.
        wbs = read_json(self.root / PUBLIC_WBS)
        for feature in wbs["features"]:
            feature["evidence"] = [SYNTHETIC_EVIDENCE]
            feature["implementation_note"] = "Dữ liệu kiểm thử cấu trúc độc lập."
        write_json(self.root / PUBLIC_WBS, wbs)
        headers, rows = read_csv(self.root / PROCESS / "wbs.csv")
        for row in rows:
            row["Bằng chứng"] = SYNTHETIC_EVIDENCE
            row["Giới hạn"] = "Dữ liệu kiểm thử cấu trúc độc lập."
        write_csv(self.root / PROCESS / "wbs.csv", headers, rows)
        release = read_json(self.root / PROCESS / "release.json")
        for gate in release["gates"]:
            if gate["evidence"]:
                gate["evidence"] = [SYNTHETIC_EVIDENCE]
        self.save_release(release)
        kb = self.root / "docs/quy-trinh/scenario-kb.md"
        kb.parent.mkdir(parents=True, exist_ok=True)
        kb.write_text("KB tổng hợp cho scenario; không phải nguồn KB thật.\n", encoding="utf-8")
        write_json(self.root / MANIFEST, {
            "source": "Downloads fixture; must not be written",
            "basis": "Synthetic independent tooling scenario",
            "files": [{"path": kb.name, "sha256": hashlib.sha256(kb.read_bytes()).hexdigest()}],
        })
        self.invocations = 0

    def save_release(self, release):
        write_json(self.root / PROCESS / "release.json", release)
        headers, rows = read_csv(self.root / PROCESS / "releases.csv")
        gates = {gate["id"]: gate for gate in release["gates"]}
        for row in rows:
            gate = gates.get(row["Gate"])
            if gate:
                row["Trạng thái"] = gate["status"]
                row["Người duyệt"] = gate.get("reviewer") or ""
                row["Thời điểm"] = gate.get("reviewed_at") or ""
                row["Bằng chứng"] = "; ".join(gate.get("evidence", []))
        write_csv(self.root / PROCESS / "releases.csv", headers, rows)

    def accepted_release_fixture(self):
        release = read_json(self.root / PROCESS / "release.json")
        release["assignment_status"] = "confirmed"
        for gate in release["gates"]:
            gate.update(status="accepted", reviewer="SCENARIO-ONLY reviewer",
                        reviewed_at="2026-12-13T00:00:00+07:00", evidence=[SYNTHETIC_EVIDENCE])
        self.save_release(release)
        return release

    def run_cli(self, *, release=False, root=None):
        self.invocations += 1
        args = [sys.executable, "-X", "utf8", str(TOOL), "--root", str(root or self.root)]
        if release:
            args.append("--release")
        args.append("--json")
        environment = dict(os.environ, PYTHONIOENCODING="utf-8", PYTHONDONTWRITEBYTECODE="1")
        result = subprocess.run(args, cwd=REPO, capture_output=True, text=True,
                                encoding="utf-8", errors="replace", timeout=30, env=environment)
        evidence_dir = os.environ.get("PROCESS_SCENARIO_EVIDENCE_DIR")
        if evidence_dir:
            folder = Path(evidence_dir)
            folder.mkdir(parents=True, exist_ok=True)
            write_json(folder / f"{self._testMethodName}_{self.invocations:02d}.json", {
                "scenario": self.id(), "command": args, "cwd": str(REPO),
                "exit_code": result.returncode, "stdout": result.stdout, "stderr": result.stderr,
                "classification": "PROVISIONAL; synthetic inputs are not approvals",
            })
        try:
            payload = json.loads(result.stdout)
        except json.JSONDecodeError:
            self.fail(f"CLI must return JSON, exit={result.returncode}, stdout={result.stdout!r}, stderr={result.stderr!r}")
        self.assertIsInstance(payload, dict)
        self.assertTrue({"ok", "errors", "pending", "release_ready", "features"}.issubset(payload))
        self.assertIsInstance(payload["ok"], bool)
        self.assertIsInstance(payload["release_ready"], bool)
        self.assertIsInstance(payload["errors"], list)
        self.assertIsInstance(payload["pending"], list)
        self.assertNotIn("Traceback", result.stderr)
        return result, payload

    def assert_rejected(self):
        result, payload = self.run_cli()
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse(payload["ok"])
        self.assertTrue(payload["errors"], "Invalid inputs must include an actionable structural error")
        self.assertFalse(payload["release_ready"])

    def test_01_valid_structure_remains_pending_and_release_is_refused(self):
        result, payload = self.run_cli()
        self.assertEqual(result.returncode, 0)
        self.assertTrue(payload["ok"])
        self.assertEqual(payload["errors"], [])
        self.assertTrue(payload["pending"])
        self.assertFalse(payload["release_ready"])
        released, report = self.run_cli(release=True)
        self.assertNotEqual(released.returncode, 0)
        self.assertFalse(report["release_ready"])
        self.assertTrue(report["pending"])

    def test_02_each_required_tracking_table_is_required(self):
        for name in TABLES:
            with self.subTest(table=name):
                path = self.root / PROCESS / name
                data = path.read_bytes()
                path.unlink()
                try:
                    self.assert_rejected()
                finally:
                    path.write_bytes(data)

    def test_03_csv_missing_cel_is_rejected(self):
        path = self.root / PROCESS / "wbs.csv"
        headers, rows = read_csv(path)
        write_csv(path, headers, rows[1:])
        self.assert_rejected()

    def test_04_csv_duplicate_or_unknown_cel_is_rejected(self):
        path = self.root / PROCESS / "wbs.csv"
        headers, rows = read_csv(path)
        for replacement in (rows[1]["Mã CEL"], "CEL-99.99"):
            with self.subTest(cel=replacement):
                rows[0]["Mã CEL"] = replacement
                write_csv(path, headers, rows)
                self.assert_rejected()

    def test_05_csv_phase_mismatch_with_snapshot_is_rejected(self):
        path = self.root / PROCESS / "wbs.csv"
        headers, rows = read_csv(path)
        rows[0]["Đợt"] = "Beta"
        write_csv(path, headers, rows)
        self.assert_rejected()

    def test_06_csv_stale_status_against_current_wbs_json_is_rejected(self):
        wbs = read_json(self.root / PUBLIC_WBS)
        wbs["features"][0]["status"] = "planned"
        write_json(self.root / PUBLIC_WBS, wbs)
        self.assert_rejected()

    def test_07_wbs_json_phase_disagreement_with_snapshot_is_rejected(self):
        wbs = read_json(self.root / PUBLIC_WBS)
        wbs["features"][0]["release"] = "Beta"
        write_json(self.root / PUBLIC_WBS, wbs)
        self.assert_rejected()

    def test_08_invalid_json_is_rejected_without_traceback(self):
        for relative in (PUBLIC_WBS, PROCESS / "source-snapshot.json", PROCESS / "release.json", MANIFEST):
            with self.subTest(file=relative.as_posix()):
                path = self.root / relative
                original = path.read_bytes()
                path.write_text('{"broken":', encoding="utf-8")
                try:
                    self.assert_rejected()
                finally:
                    path.write_bytes(original)

    def test_09_malformed_csv_is_rejected(self):
        for name in TABLES:
            with self.subTest(table=name):
                path = self.root / PROCESS / name
                original = path.read_bytes()
                header = original.decode("utf-8-sig").splitlines()[0]
                path.write_text(header + '\n"unterminated\n', encoding="utf-8")
                try:
                    self.assert_rejected()
                finally:
                    path.write_bytes(original)

    def test_10_csv_missing_header_or_extra_column_is_rejected(self):
        path = self.root / PROCESS / "wbs.csv"
        original = path.read_bytes()
        headers, rows = read_csv(path)
        write_csv(path, headers[1:], [{k: v for k, v in row.items() if k != headers[0]} for row in rows])
        self.assert_rejected()
        path.write_bytes(original)
        with path.open("a", encoding="utf-8", newline="") as stream:
            stream.write("too,many,columns,for,this,row,1,2,3,4,5,6\n")
        self.assert_rejected()

    def test_11_kb_wrong_hash_is_rejected(self):
        manifest = read_json(self.root / MANIFEST)
        manifest["files"][0]["sha256"] = "0" * 64
        write_json(self.root / MANIFEST, manifest)
        self.assert_rejected()

    def test_12_kb_missing_file_is_rejected(self):
        (self.root / "docs/quy-trinh/scenario-kb.md").unlink()
        self.assert_rejected()

    def test_13_manifest_path_escape_is_rejected_even_when_hash_matches(self):
        outside = self.workspace / "outside-kb.md"
        outside.write_text("outside-root fixture\n", encoding="utf-8")
        manifest = read_json(self.root / MANIFEST)
        for path in ("../../../outside-kb.md", str(outside)):
            with self.subTest(path=path):
                manifest["files"][0] = {"path": path, "sha256": hashlib.sha256(outside.read_bytes()).hexdigest()}
                write_json(self.root / MANIFEST, manifest)
                self.assert_rejected()

    def test_14_checker_does_not_write_downloads_source(self):
        downloads = self.workspace / "Downloads"
        downloads.mkdir()
        source = downloads / "source-original.xlsx"
        source.write_bytes(b"INDEPENDENT SENTINEL: do not rewrite\x00\xff")
        before = source.read_bytes(), source.stat().st_mtime_ns
        manifest = read_json(self.root / MANIFEST)
        manifest["source"] = str(source)
        write_json(self.root / MANIFEST, manifest)
        result, payload = self.run_cli()
        self.assertEqual(result.returncode, 0)
        self.assertTrue(payload["ok"])
        self.assertEqual((source.read_bytes(), source.stat().st_mtime_ns), before)
        self.assertEqual(list(downloads.iterdir()), [source])

    def test_15_accepted_gate_requires_reviewer_time_and_evidence(self):
        for field in ("reviewer", "reviewed_at", "evidence"):
            with self.subTest(field=field):
                release = self.accepted_release_fixture()
                release["gates"][0][field] = [] if field == "evidence" else None
                self.save_release(release)
                self.assert_rejected()

    def test_16_accepted_gate_missing_evidence_file_is_rejected(self):
        release = self.accepted_release_fixture()
        release["gates"][0]["evidence"] = ["docs/process/evidence/does-not-exist.md"]
        self.save_release(release)
        self.assert_rejected()

    def test_17_evidence_path_escape_is_rejected(self):
        outside = self.workspace / "outside-evidence.md"
        outside.write_text("outside-root fixture\n", encoding="utf-8")
        for evidence in ("../outside-evidence.md", str(outside)):
            with self.subTest(evidence=evidence):
                release = self.accepted_release_fixture()
                release["gates"][0]["evidence"] = [evidence]
                self.save_release(release)
                self.assert_rejected()

    def test_18_http_evidence_is_rejected(self):
        release = self.accepted_release_fixture()
        release["gates"][0]["evidence"] = ["http://example.invalid/scenario-only"]
        self.save_release(release)
        self.assert_rejected()

    def test_19_accepted_records_allow_local_file_and_https_evidence(self):
        release = self.accepted_release_fixture()
        release["gates"][0]["evidence"] = ["https://example.invalid/scenario-only"]
        self.save_release(release)
        result, payload = self.run_cli()
        self.assertEqual(result.returncode, 0)
        self.assertTrue(payload["ok"])
        self.assertEqual(payload["errors"], [])

    def test_20_unknown_gate_status_remains_pending(self):
        release = self.accepted_release_fixture()
        release["gates"][0]["status"] = "unknown-not-reviewed"
        self.save_release(release)
        result, payload = self.run_cli()
        self.assertEqual(result.returncode, 0)
        self.assertTrue(payload["ok"])
        self.assertTrue(payload["pending"])
        self.assertIn("g1", payload["pending"])
        self.assertFalse(payload["release_ready"])
        result, payload = self.run_cli(release=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse(payload["release_ready"])

    def test_21_each_dod_and_g1_g2_g3_g4_blocks_release_when_pending(self):
        for gate_id in ("g1", *(f"dod-{index}" for index in range(1, 10)), "g2", "g3", "g4"):
            with self.subTest(gate=gate_id):
                release = self.accepted_release_fixture()
                next(gate for gate in release["gates"] if gate["id"] == gate_id)["status"] = "pending"
                self.save_release(release)
                result, payload = self.run_cli(release=True)
                self.assertNotEqual(result.returncode, 0)
                self.assertFalse(payload["release_ready"])
                self.assertTrue(payload["pending"])
                self.assertIn(gate_id, payload["pending"])

    def test_22_missing_required_gate_blocks_release(self):
        release = self.accepted_release_fixture()
        release["gates"] = [gate for gate in release["gates"] if gate["id"] != "g4"]
        self.save_release(release)
        result, payload = self.run_cli(release=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse(payload["release_ready"])

    def test_23_pm_assignment_pending_blocks_release_even_with_accepted_gates(self):
        release = self.accepted_release_fixture()
        release["assignment_status"] = "proposed-awaiting-pm"
        self.save_release(release)
        result, payload = self.run_cli(release=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse(payload["release_ready"])
        self.assertTrue(payload["pending"])
        self.assertIn("pm-assignment", payload["pending"])

    def test_24_current_repository_preserves_48_cel_and_37_mvp_statuses(self):
        result, payload = self.run_cli(root=REPO)
        self.assertEqual(result.returncode, 0)
        self.assertTrue(payload["ok"])
        _, rows = read_csv(REPO / PROCESS / "wbs.csv")
        features = read_json(REPO / PUBLIC_WBS)["features"]
        snapshot = read_json(REPO / PROCESS / "source-snapshot.json")["features"]
        self.assertEqual(len(rows), 48)
        self.assertEqual(Counter(row["Đợt"] for row in rows), {"MVP": 37, "Beta": 8, "GA": 3})
        self.assertEqual({row["Mã CEL"]: row["Đợt"] for row in rows},
                         {row["cells"]["A"]: row["cells"]["G"] for row in snapshot})
        self.assertEqual({row["Mã CEL"]: row["Trạng thái code"] for row in rows},
                         {feature["id"]: feature["status"] for feature in features})
        self.assertEqual(payload["features"]["total"], 48)
        self.assertEqual(payload["features"]["phases"], {"MVP": 37, "Beta": 8, "GA": 3})
        self.assertEqual(payload["features"]["mvp"], dict(Counter(
            feature["status"] for feature in features if feature["release"] == "MVP")))

    def test_25_current_register_headers_and_unrecorded_approvals_are_preserved(self):
        result, payload = self.run_cli(root=REPO)
        self.assertEqual(result.returncode, 0)
        self.assertTrue(payload["ok"])
        for name in TABLES:
            headers, _ = read_csv(REPO / PROCESS / name)
            self.assertTrue(any(any(ord(char) > 127 for char in header) for header in headers), name)
        _, changes = read_csv(REPO / PROCESS / "changes.csv")
        for name in LEGACY_COMPLETED:
            row = next(row for row in changes if row["Change"] == name)
            done, total = row["Task xong/tổng"].split("/")
            self.assertEqual(done, total)
            self.assertEqual(row["Trạng thái"], "pending-acceptance")
            for field in ("Ngày duyệt G1", "Người duyệt", "Ngày review", "Ngày merge", "Ngày archive"):
                self.assertEqual(row[field], "", f"Do not fabricate {field} for {name}")
        _, releases = read_csv(REPO / PROCESS / "releases.csv")
        for row in releases:
            if row["Trạng thái"] in ("pending", "partial"):
                self.assertEqual(row["Người duyệt"], "")
                self.assertEqual(row["Thời điểm"], "")

    def test_26_completed_checklist_cannot_be_promoted_without_acceptance(self):
        path = self.root / PROCESS / "changes.csv"
        headers, rows = read_csv(path)
        next(row for row in rows if row["Change"] == LEGACY_COMPLETED[0])["Trạng thái"] = "accepted"
        write_csv(path, headers, rows)
        self.assert_rejected()

    def test_27_readiness_has_separate_dates_pm_dependency_and_schedule_conflict(self):
        result, payload = self.run_cli(root=REPO, release=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse(payload["release_ready"])
        release = read_json(REPO / PROCESS / "release.json")
        self.assertEqual(release["deadlines"], {"g2": "2026-12-16", "g3": "2026-12-17", "g4": "2026-12-18"})
        self.assertEqual(release["assignment_status"], "proposed-awaiting-pm")
        readiness = (REPO / PROCESS / "m1-readiness.md").read_text(encoding="utf-8-sig")
        for day, gate in (("16/12", "G2"), ("17/12", "G3"), ("18/12", "G4")):
            self.assertRegex(readiness, rf"{day}[^\n]*{gate}|{gate}[^\n]*{day}")
        for phrase in ("kiểm thử 17/12", "đóng gói 18/12", "trước nộp G2", "PM"):
            self.assertIn(phrase, readiness)
        self.assertIn("chờ", readiness)

    def test_28_consistent_sources_cannot_reduce_the_37_mvp_scope(self):
        wbs = read_json(self.root / PUBLIC_WBS)
        feature = next(feature for feature in wbs["features"] if feature["release"] == "MVP")
        feature["release"] = "Beta"
        write_json(self.root / PUBLIC_WBS, wbs)
        snapshot = read_json(self.root / PROCESS / "source-snapshot.json")
        next(row for row in snapshot["features"] if row["cells"]["A"] == feature["id"])["cells"]["G"] = "Beta"
        write_json(self.root / PROCESS / "source-snapshot.json", snapshot)
        path = self.root / PROCESS / "wbs.csv"
        headers, rows = read_csv(path)
        next(row for row in rows if row["Mã CEL"] == feature["id"])["Đợt"] = "Beta"
        write_csv(path, headers, rows)
        self.assert_rejected()

    def test_29_missing_json_inputs_are_rejected(self):
        for relative in (PUBLIC_WBS, PROCESS / "source-snapshot.json", PROCESS / "release.json", MANIFEST):
            with self.subTest(file=relative.as_posix()):
                path = self.root / relative
                original = path.read_bytes()
                path.unlink()
                try:
                    self.assert_rejected()
                finally:
                    path.write_bytes(original)


if __name__ == "__main__":
    unittest.main(verbosity=2)
