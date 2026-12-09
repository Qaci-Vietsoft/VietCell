#!/usr/bin/env python3
"""Generate SPEC.md: one readable file holding every main spec.

OpenSpec keeps one spec.md per capability under openspec/specs/, which is right
for diffing and for merging deltas but awkward to read end to end. This script
concatenates them into a single document with an index.

SPEC.md is GENERATED. Never edit it by hand - edit the capability spec under
openspec/specs/<capability>/spec.md, or the delta in openspec/changes/, and
regenerate:

    python tools/build-spec-book.py

Exits non-zero and writes nothing if a capability spec is malformed, so a bad
spec cannot silently produce a half-built book. Pass --check to verify the
committed SPEC.md is current without writing (for use in CI).
"""

import io
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SPECS = os.path.join(ROOT, "openspec", "specs")
CHANGES = os.path.join(ROOT, "openspec", "changes")
OUT = os.path.join(ROOT, "SPEC.md")

DOMAIN_ORDER = [
    "platform", "core", "localization", "engine", "model",
    "calc", "render", "io", "analysis", "ui", "automation",
]

DOMAIN_OWNS = {
    "platform": "Build and workspace constraints, layering, provenance",
    "core": "Addresses, values, errors, date serials",
    "localization": "Translation system, locale data, number formats, collation",
    "engine": "Session, documents, command registry, history, clipboard",
    "model": "Workbook, sheets, cell storage, styles, tables, visual-object data",
    "calc": "Tokenizing, parsing, evaluation, dependency graph, the function library",
    "render": "Toolkit-free drawing: chart layout, sparklines, rasterization",
    "io": "File formats, import and export, print layout, PDF",
    "analysis": "PivotTables, what-if, solver, data tools",
    "ui": "Application shell, ribbon, grid, dialogs, accessibility",
    "automation": "CLI, the agent interface, control channel, filesystem sandbox",
}


def read(path):
    return io.open(path, encoding="utf-8").read()


def anchor(cappath):
    return cappath.replace("/", "").replace("-", "-")


def origin_change(cappath):
    """Which change's delta introduces this capability."""
    for slug in sorted(os.listdir(CHANGES)):
        if slug == "archive":
            continue
        probe = os.path.join(CHANGES, slug, "specs", *cappath.split("/"))
        if os.path.isfile(os.path.join(probe, "spec.md")):
            return slug
    return None


def collect():
    caps, problems = [], []
    for dirpath, _dirnames, filenames in os.walk(SPECS):
        if "spec.md" not in filenames:
            continue
        rel = os.path.relpath(dirpath, SPECS).replace(os.sep, "/")
        txt = read(os.path.join(dirpath, "spec.md"))

        for bad in ("## ADDED Requirements", "## MODIFIED Requirements",
                    "## REMOVED Requirements", "## RENAMED Requirements"):
            if bad in txt:
                problems.append((rel, "main spec still carries the delta header " + bad))

        m_purpose = re.search(r"^## Purpose\s*\n(.*?)(?=^## )", txt, re.S | re.M)
        m_reqs = re.search(r"^## Requirements\s*\n(.*)$", txt, re.S | re.M)
        if not m_purpose:
            problems.append((rel, "no ## Purpose section"))
            continue
        if not m_reqs:
            problems.append((rel, "no ## Requirements section"))
            continue

        body = m_reqs.group(1).strip("\n")
        nreq = len(re.findall(r"^### Requirement:", body, re.M))
        if nreq == 0:
            problems.append((rel, "## Requirements section holds no requirement"))
            continue

        caps.append({
            "path": rel,
            "domain": rel.split("/")[0],
            "purpose": m_purpose.group(1).strip("\n"),
            "body": body,
            "nreq": nreq,
            "nscen": len(re.findall(r"^#### Scenario:", body, re.M)),
            "change": origin_change(rel),
        })

    caps.sort(key=lambda c: (
        DOMAIN_ORDER.index(c["domain"]) if c["domain"] in DOMAIN_ORDER else 99,
        c["path"],
    ))
    return caps, problems


def build(caps):
    nreq = sum(c["nreq"] for c in caps)
    nscen = sum(c["nscen"] for c in caps)
    domains = [d for d in DOMAIN_ORDER if any(c["domain"] == d for c in caps)]

    out = []
    w = out.append

    w("# VietCell Specification")
    w("")
    w("Every capability VietCell specifies, in one file: **%d capabilities, %d requirements, "
      "%d scenarios** across %d domains." % (len(caps), nreq, nscen, len(domains)))
    w("")
    w("> **Generated file — do not edit.** Built from `openspec/specs/` by")
    w("> `python tools/build-spec-book.py`. Edit the capability spec at")
    w("> `openspec/specs/<capability>/spec.md`, or the delta under `openspec/changes/`,")
    w("> then regenerate. `ROADMAP.md` records the ten changes and their order.")
    w("")
    w("Requirements use SHALL / MUST / SHOULD / MAY as in RFC 2119 and RFC 8174. Each")
    w("requirement states one behaviour; each scenario under it is a testable case with a")
    w("trigger and an outcome.")
    w("")

    w("## Index")
    w("")
    for dom in domains:
        rows = [c for c in caps if c["domain"] == dom]
        w("**`%s/`** — %s" % (dom, DOMAIN_OWNS.get(dom, "")))
        w("")
        w("| Capability | Req | Scen | Introduced by |")
        w("|---|---|---|---|")
        for c in rows:
            w("| [`%s`](#%s) | %d | %d | `%s` |" % (
                c["path"], anchor(c["path"]), c["nreq"], c["nscen"], c["change"] or "—"))
        w("")

    for dom in domains:
        rows = [c for c in caps if c["domain"] == dom]
        w("---")
        w("")
        w("# Domain: `%s/`" % dom)
        w("")
        w("%s. %d capabilities, %d requirements." % (
            DOMAIN_OWNS.get(dom, ""), len(rows), sum(c["nreq"] for c in rows)))
        w("")
        for c in rows:
            w("## `%s`" % c["path"])
            w("")
            w("*%d requirements · %d scenarios · introduced by `%s`*" % (
                c["nreq"], c["nscen"], c["change"] or "—"))
            w("")
            for line in c["purpose"].splitlines():
                w("> " + line if line.strip() else ">")
            w("")
            w(c["body"])
            w("")

    return "\n".join(out).rstrip("\n") + "\n"


def main():
    caps, problems = collect()
    if problems:
        print("BLOCKED - SPEC.md not written:", file=sys.stderr)
        for cap, why in problems:
            print("  - %s -> %s" % (cap, why), file=sys.stderr)
        return 1
    if not caps:
        print("BLOCKED - no capability specs found under openspec/specs/", file=sys.stderr)
        return 1

    book = build(caps)

    if "--check" in sys.argv:
        if not os.path.isfile(OUT):
            print("SPEC.md is missing; run python tools/build-spec-book.py", file=sys.stderr)
            return 1
        if read(OUT) != book:
            print("SPEC.md is stale; run python tools/build-spec-book.py", file=sys.stderr)
            return 1
        print("SPEC.md is current (%d capabilities, %d requirements)" % (
            len(caps), sum(c["nreq"] for c in caps)))
        return 0

    with io.open(OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write(book)
    print("wrote SPEC.md: %d capabilities, %d requirements, %d scenarios, %d lines" % (
        len(caps),
        sum(c["nreq"] for c in caps),
        sum(c["nscen"] for c in caps),
        book.count("\n")))
    return 0


if __name__ == "__main__":
    sys.exit(main())
