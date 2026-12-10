"""Validate the recorded VietSoft design facts, without a browser or external packages."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import sys


ROOT = Path(__file__).resolve().parents[1]
SNAPSHOT = ROOT / "docs" / "reference" / "vietsoft-design.json"


def luminance(colour):
    if not isinstance(colour, str) or not re.fullmatch(r"#[0-9a-fA-F]{6}", colour):
        raise ValueError(f"expected an opaque RGB colour, got {colour!r}")
    rgb = [int(colour[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    linear = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in rgb]
    return sum(c * weight for c, weight in zip(linear, (0.2126, 0.7152, 0.0722)))


def check(data, source=None):
    failures = []
    colours = data["colours"]
    for theme in ("light", "dark"):
        for pair in data["pairs"]:
            fg = luminance(colours[pair["foreground"]][theme])
            bg = luminance(colours[pair["background"]][theme])
            ratio = (max(fg, bg) + 0.05) / (min(fg, bg) + 0.05)
            if ratio < pair["minimum"]:
                failures.append(f"{theme}: {pair['foreground']} on {pair['background']} "
                                f"is {ratio:.2f}:1; needs {pair['minimum']}:1")
    if source is not None:
        path = source / "tokens.json"
        raw = path.read_bytes()
        if hashlib.sha256(raw).hexdigest() != data["sources"]["tokens.json"]["sha256"]:
            failures.append("tokens.json identity changed; review and refresh the reference snapshot")
        upstream = {t["name"]: t["value"] for t in json.loads(raw)["color"]["tokens"]}
        for name in data["upstream_colours"]:
            expected = colours[name]
            value = upstream.get(name)
            actual = value if isinstance(value, dict) else dict(light=value, dark=value)
            if expected != actual:
                failures.append(f"source token differs: {name}")
    return failures


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, help="VietSoft directory containing tokens.json")
    args = parser.parse_args()
    try:
        data = json.loads(SNAPSHOT.read_text(encoding="utf-8"))
        failures = check(data, args.source)
    except (OSError, ValueError, KeyError, TypeError) as error:
        print(f"VietSoft reference: FAILED: {error}", file=sys.stderr)
        return 1
    if failures:
        for failure in failures:
            print(f"VietSoft reference: FAILED: {failure}", file=sys.stderr)
        return 1
    print(f"VietSoft reference: {len(data['pairs']) * 2} colour pairs passed across both themes"
          + ("; source identity and values matched" if args.source else ""))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
