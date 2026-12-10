"""Explicitly refresh dependency provenance from xtask's resolved closure report.

Run without --write to inspect the diff. New direct dependencies require --reason NAME=TEXT.
The normal assets check never regenerates rows or accepts a classification change silently.
"""
import argparse
import difflib
import json
from pathlib import Path
import subprocess

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--write", action="store_true")
parser.add_argument("--reason", action="append", default=[], metavar="NAME=TEXT")
args = parser.parse_args()
root = Path(__file__).resolve().parents[1]
path = root / "ATTRIBUTION.md"
text = path.read_text(encoding="utf-8")
start, end = text.index("## Dependencies"), text.index("## Assets")
reasons = {}
for line in text[start:end].splitlines():
    if line.startswith("| `"):
        cells = [cell.strip().strip("`") for cell in line.strip("|").split("|")]
        reasons[cells[0]] = cells[2]
for reason in args.reason:
    name, value = reason.split("=", 1)
    reasons[name] = value
result = subprocess.run(
    ["cargo", "xtask", "assets", "--dependencies"], cwd=root, check=True,
    capture_output=True, text=True, encoding="utf-8",
)
rows = json.loads(result.stdout)
missing = [row["name"] for row in rows if row["direct"] and not reasons.get(row["name"])]
if missing:
    parser.error("add --reason for new direct dependencies: " + ", ".join(missing))
lines = ["## Dependencies", "", "Scope is computed from the resolved graph, with shipping taking precedence over development.",
         "Development includes repository tools and dev-dependencies. Build inputs are conservatively shipping.", ""]
for direct in [True, False]:
    lines += ["Direct dependencies:" if direct else "Transitive dependencies:", "",
              "| Crate | Licence | Why it is here | Scope |", "|---|---|---|---|"]
    for row in rows:
        if row["direct"] == direct:
            lines.append(f"| `{row['name']}` | {row['licence'] or ''} | {reasons.get(row['name'], '')} | {row['closure']} |")
    lines.append("")
updated = text[:start] + "\n".join(lines) + "\n" + text[end:]
if updated != text:
    print("".join(difflib.unified_diff(text.splitlines(True), updated.splitlines(True),
                                    fromfile="ATTRIBUTION.md", tofile="ATTRIBUTION.md (resolved)")))
    if args.write:
        path.write_text(updated, encoding="utf-8")
    else:
        raise SystemExit(1)
else:
    print("dependency attribution is current")
