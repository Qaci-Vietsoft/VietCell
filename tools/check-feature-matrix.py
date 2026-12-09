#!/usr/bin/env python3
"""Verify every capability path cited in docs/feature-matrix.md exists in openspec/.

The feature matrix maps ribbon features to the capabilities that specify them. A cited
capability that does not exist means the matrix is claiming coverage the specs do not
have — the exact lie this check prevents. It also reports capabilities no matrix row
cites, which is usually a matrix gap rather than a spec problem.

    python tools/check-feature-matrix.py           # report
    python tools/check-feature-matrix.py --check    # exit non-zero on a bad citation (CI)
"""

import io
import os
import re
import sys
import glob

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
MATRIX = os.path.join(ROOT, "docs", "feature-matrix.md")

# A capability path: one or more kebab-case segments, at least two levels.
CITE = re.compile(r"`([a-z][a-z0-9-]*(?:/[a-z][a-z0-9-]+)+)`")

# Domains the project declares; a citation outside them is a typo, not a capability.
DOMAINS = {
    "platform", "core", "localization", "engine", "model", "calc",
    "render", "io", "analysis", "ui", "automation", "assist",
}


def known_capabilities():
    found = set()
    for pattern in ("openspec/specs/**/spec.md", "openspec/changes/*/specs/**/spec.md"):
        for p in glob.glob(os.path.join(ROOT, pattern), recursive=True):
            p = p.replace("\\", "/")
            marker = "/specs/"
            tail = p.rsplit(marker, 1)[1]
            found.add(tail[: -len("/spec.md")])
    return found


def main():
    if not os.path.isfile(MATRIX):
        print("docs/feature-matrix.md is missing", file=sys.stderr)
        return 1

    text = io.open(MATRIX, encoding="utf-8").read()
    known = known_capabilities()
    if not known:
        print("no capabilities found under openspec/", file=sys.stderr)
        return 1

    cited, bad = set(), []
    for m in CITE.finditer(text):
        path = m.group(1)
        if path.split("/")[0] not in DOMAINS:
            continue  # a file path or a code identifier, not a capability citation
        cited.add(path)
        if path not in known:
            bad.append(path)

    uncited = sorted(known - cited)

    print("capabilities in openspec/ : %d" % len(known))
    print("cited by the matrix       : %d" % len(cited))
    print("cited but non-existent    : %d" % len(bad))
    print("existing but uncited      : %d" % len(uncited))

    if bad:
        print("\nBAD CITATIONS — the matrix claims a capability that does not exist:",
              file=sys.stderr)
        for p in sorted(set(bad)):
            print("  - %s" % p, file=sys.stderr)

    if uncited:
        print("\nNot cited by any matrix row (usually a matrix gap, not a spec problem):")
        for p in uncited:
            print("  - %s" % p)

    if bad:
        return 1
    if "--check" in sys.argv:
        print("\nfeature matrix citations are valid")
    return 0


if __name__ == "__main__":
    sys.exit(main())
