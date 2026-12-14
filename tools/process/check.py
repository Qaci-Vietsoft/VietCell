"""Check recorded VietSoft evidence; structural validity is not release acceptance."""
import argparse
import collections
import csv
import datetime as dt
import hashlib
import json
from pathlib import Path, PureWindowsPath
import re
import sys
from urllib.parse import urlsplit


CSV_HEADERS = {
    "wbs.csv": ["Mã CEL", "Nhóm WBS", "Tính năng", "Đợt", "Trạng thái code", "PIC",
                "Nguồn WBS", "Bằng chứng", "Giới hạn"],
    "daily.csv": ["Ngày", "Change", "Bước", "Task xong/tổng", "Đã làm", "Vướng mắc",
                  "Cần hỗ trợ", "Kế hoạch"],
    "changes.csv": ["Change", "PIC", "Task xong/tổng", "Trạng thái", "Ngày propose",
                    "Ngày duyệt G1", "Người duyệt", "Ngày code", "Ngày review",
                    "Ngày merge", "Ngày archive", "Ghi chú"],
    "releases.csv": ["Bản", "Gate", "Tiêu chí", "Trạng thái", "Chủ việc", "Người duyệt",
                     "Thời điểm", "Bằng chứng"],
    "tests.csv": ["Change", "Requirement", "Scenario", "Tầng", "Test/lệnh", "Commit",
                  "OS", "Kết quả", "Người/agent", "Bằng chứng", "Mã lỗi"],
    "defects.csv": ["Mã lỗi", "Change", "Mức đề nghị", "Mô tả", "Bước tái hiện",
                    "Trạng thái", "Test tái hiện", "Người xác nhận", "Bằng chứng"],
}
REQUIRED_GATES = {"g1", "g2", "g3", "g4"} | {f"dod-{i}" for i in range(1, 10)}
LEGACY_COMPLETED = {"foundation-core-and-command-model", "runnable-shell-and-feature-reachability"}


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate JSON key: {key}")
        result[key] = value
    return result


def file_within(root, relative):
    if not isinstance(relative, str) or not relative.strip():
        raise ValueError("empty file reference")
    portable = relative.replace("\\", "/")
    path = Path(portable)
    if path.is_absolute() or PureWindowsPath(relative).drive or ".." in path.parts:
        raise ValueError(f"file reference escapes its root: {relative}")
    resolved = (root / path).resolve(strict=True)
    if not resolved.is_relative_to(root) or not resolved.is_file():
        raise ValueError(f"not a regular file inside its root: {relative}")
    return resolved


def read_json(root, path):
    value = json.loads(file_within(root, path).read_text(encoding="utf-8-sig"),
                       object_pairs_hook=unique_object)
    if not isinstance(value, dict):
        raise ValueError(f"{path}: expected a JSON object")
    return value


def read_csv(root, name):
    with file_within(root, f"docs/process/{name}").open(encoding="utf-8-sig", newline="") as stream:
        reader = csv.DictReader(stream, strict=True)
        if reader.fieldnames != CSV_HEADERS[name]:
            raise ValueError(f"{name}: unexpected CSV headers")
        rows = list(reader)
    if any(None in row or any(value is None for value in row.values()) for row in rows):
        raise ValueError(f"{name}: malformed CSV row")
    return rows


def evidence_file_or_https(root, reference):
    if not isinstance(reference, str) or not reference.strip():
        raise ValueError("empty evidence reference")
    parsed = urlsplit(reference)
    if parsed.scheme or parsed.netloc:
        if (parsed.scheme != "https" or not parsed.hostname or parsed.username or
                parsed.password or any(c.isspace() for c in reference)):
            raise ValueError(f"evidence must be a regular repo file or HTTPS URL: {reference}")
    else:
        file_within(root, reference)


def keyed(rows, field):
    result = {}
    for row in rows:
        value = row[field]
        if not isinstance(value, str) or not value or value in result:
            raise ValueError(f"missing or duplicate {field}: {value}")
        result[value] = row
    return result


def inspect(root):
    errors, pending, warnings = [], [], []
    features = {}
    checks = []

    def attempt(label, operation):
        try:
            value = operation()
            checks.append(label)
            return value
        except (OSError, ValueError, TypeError, KeyError, csv.Error) as error:
            errors.append(f"{label}: {error}")
            return None

    def check_kb():
        kb = root / "docs/quy-trinh"
        manifest = read_json(root, "docs/quy-trinh/SOURCE.json")
        rows = keyed(manifest["files"], "path")
        if not rows:
            raise ValueError("empty KB manifest")
        for relative, row in rows.items():
            path = file_within(kb.resolve(strict=True), relative)
            if not re.fullmatch(r"[0-9a-f]{64}", row["sha256"]):
                raise ValueError(f"invalid SHA-256: {relative}")
            if hashlib.sha256(path.read_bytes()).hexdigest() != row["sha256"]:
                raise ValueError(f"KB digest mismatch: {relative}")

    attempt("kb-source", check_kb)
    snapshot = attempt("source-snapshot", lambda: read_json(root, "docs/process/source-snapshot.json"))
    scope = attempt("feature-source", lambda: read_json(root, "docs/reference/cel-demo-scope.json"))
    registers = {name: attempt(name, lambda name=name: read_csv(root, name)) for name in CSV_HEADERS}

    def check_features():
        current = keyed(scope["features"], "id")
        phases = collections.Counter(row["release"] for row in current.values())
        if dict(phases) != {"MVP": 37, "Beta": 8, "GA": 3}:
            raise ValueError(f"unexpected scope phases: {dict(phases)}")
        source = keyed([row["cells"] for row in snapshot["features"]], "A")
        exported = keyed(registers["wbs.csv"], "Mã CEL")
        if set(current) != set(source) or set(current) != set(exported):
            raise ValueError("CEL identifiers differ between WBS, snapshot and CSV")
        for cell_id, row in current.items():
            csv_row = exported[cell_id]
            if row["release"] != source[cell_id]["G"] or csv_row["Đợt"] != row["release"]:
                raise ValueError(f"phase mismatch: {cell_id}")
            if row["status"] not in {"done", "partial", "planned"}:
                raise ValueError(f"unknown feature status: {cell_id}")
            if csv_row["Trạng thái code"] != row["status"]:
                raise ValueError(f"stale feature status CSV: {cell_id}")
            if csv_row["Tính năng"] != row["requested_feature"]:
                raise ValueError(f"stale feature label CSV: {cell_id}")
        return {"total": len(current), "phases": dict(phases),
                "mvp": dict(collections.Counter(r["status"] for r in current.values()
                                                if r["release"] == "MVP"))}

    if snapshot is not None and scope is not None and registers["wbs.csv"] is not None:
        features = attempt("feature-traceability", check_features) or {}

    def check_changes():
        rows = keyed(registers["changes.csv"], "Change")
        for name in LEGACY_COMPLETED:
            row = rows[name]
            if row["Trạng thái"] == "pending-acceptance":
                pending.append(f"legacy:{name}")
            elif row["Trạng thái"] in {"accepted", "archived"}:
                if not all(row[k].strip() for k in ["Ngày duyệt G1", "Người duyệt", "Ngày review"]):
                    raise ValueError(f"legacy acceptance lacks approval evidence: {name}")
            else:
                raise ValueError(f"completed legacy change must await acceptance: {name}")
        for name, row in rows.items():
            match = re.fullmatch(r"(\d+)/(\d+)", row["Task xong/tổng"])
            if not match or int(match[1]) > int(match[2]):
                raise ValueError(f"invalid task count: {name}")
            # A minimal external fixture need not carry implementation checklists.
            task_file = root / "openspec/changes" / name / "tasks.md"
            if task_file.is_file():
                task_file = file_within(root, f"openspec/changes/{name}/tasks.md")
                text = task_file.read_text(encoding="utf-8")
                done = len(re.findall(r"(?m)^- \[[xX]\]", text))
                total = len(re.findall(r"(?m)^- \[[ xX]\]", text))
                if row["Task xong/tổng"] != f"{done}/{total}":
                    raise ValueError(f"stale change task count: {name}")

    if registers["changes.csv"] is not None:
        attempt("change-tracking", check_changes)

    release = attempt("release-record", lambda: read_json(root, "docs/process/release.json"))

    def check_release():
        gates = {name: dict(gate) for name, gate in keyed(release["gates"], "id").items()}
        if set(gates) != REQUIRED_GATES:
            raise ValueError("release must record G1, DoD 1–9 and G2/G3/G4")
        if release["assignment_status"] not in {"confirmed", "proposed-awaiting-pm"}:
            raise ValueError("unknown PM assignment status")
        if release["assignment_status"] != "confirmed":
            pending.append("pm-assignment")
        commit = release.get("candidate_commit")
        if commit is None:
            pending.append("candidate-commit")
        elif not isinstance(commit, str) or not re.fullmatch(r"[0-9a-f]{40}", commit):
            raise ValueError("invalid candidate revision")
        target_date = dt.date.fromisoformat(snapshot["milestone"]["date"])
        expected = {"g2": str(target_date - dt.timedelta(days=2)),
                    "g3": str(target_date - dt.timedelta(days=1)), "g4": str(target_date)}
        if release["deadlines"] != expected:
            raise ValueError("G2/G3/G4 deadlines differ from the source milestone")
        for gate in gates.values():
            status = gate["status"]
            if not isinstance(status, str) or not status.strip():
                raise ValueError(f"missing gate status: {gate['id']}")
            if status not in {"pending", "partial", "blocked", "failed", "accepted"}:
                warnings.append(f"{gate['id']}: unrecognized status {status!r}; treated as pending")
                status = gate["status"] = "pending"
            evidence = gate["evidence"]
            if not isinstance(evidence, list):
                raise ValueError(f"expected evidence list: {gate['id']}")
            for item in evidence:
                evidence_file_or_https(root, item)
            if status != "accepted":
                pending.append(gate["id"])
                continue
            if not isinstance(gate["reviewer"], str) or not gate["reviewer"].strip() or not evidence:
                raise ValueError(f"accepted gate lacks reviewer/evidence: {gate['id']}")
            timestamp = dt.datetime.fromisoformat(gate["reviewed_at"])
            if timestamp.tzinfo is None:
                raise ValueError(f"approval must have a timezone: {gate['id']}")
        return gates

    gates = None
    if release is not None and snapshot is not None:
        gates = attempt("release-gates", check_release)

    def check_release_csv():
        exported = keyed(registers["releases.csv"], "Gate")
        if set(exported) != set(gates):
            raise ValueError("release CSV gate ids differ")
        for name, gate in gates.items():
            csv_status = exported[name]["Trạng thái"]
            if csv_status not in {"pending", "partial", "blocked", "failed", "accepted"}:
                csv_status = "pending"
            if csv_status != gate["status"]:
                raise ValueError(f"stale release CSV status: {name}")

    if gates is not None and registers["releases.csv"] is not None:
        attempt("release-csv", check_release_csv)

    def check_readiness():
        text = file_within(root, "docs/process/m1-readiness.md").read_text(encoding="utf-8")
        for required in ["G2", "G3", "G4", "16/12", "17/12", "18/12", "PM"]:
            if required not in text:
                raise ValueError(f"readiness omits {required}")

    attempt("readiness-plan", check_readiness)
    return {"ok": not errors, "errors": errors, "pending": sorted(set(pending)),
            "release_ready": not errors and not pending, "features": features, "checks": checks,
            "warnings": warnings}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2])
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--release", action="store_true")
    args = parser.parse_args()
    try:
        root = args.root.resolve(strict=True)
        report = inspect(root)
    except (OSError, ValueError, TypeError, KeyError) as error:
        report = {"ok": False, "errors": [str(error)], "pending": [],
                  "release_ready": False, "features": {}}
    # ASCII JSON also survives Windows consoles with a legacy output code page.
    print(json.dumps(report, ensure_ascii=True, indent=2))
    return int(not report["ok"] or (args.release and not report["release_ready"]))


if __name__ == "__main__":
    sys.exit(main())
