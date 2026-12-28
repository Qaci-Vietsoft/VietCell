"""QA harness for RT-CALC-04 (agent QA evidence).

Usage: python harness.py <cli.exe> <workdir>   (imported by the case scripts)
Drives `vietcell-cli script --json` over stdin and reads saved XLSX files.
"""
import json, os, re, subprocess, zipfile

EXE = None
WORK = None


def setup(exe, work):
    global EXE, WORK
    EXE, WORK = exe, work
    os.makedirs(work, exist_ok=True)


def run(lines, timeout=120):
    env = dict(os.environ, VIETCELL_RECOVERY_DIR=os.path.join(WORK, "rec"))
    src = "\n".join(lines) + "\n"
    p = subprocess.run([EXE, "script", "--json"], input=src.encode("utf-8"),
                       capture_output=True, env=env, timeout=timeout, cwd=WORK)
    out = []
    for ln in p.stdout.decode("utf-8", "replace").splitlines():
        try:
            out.append(json.loads(ln))
        except Exception:
            out.append({"RAW": ln})
    return out, p.stderr.decode("utf-8", "replace"), p.returncode


def show(lines, res):
    """Pair each command line with its result (comments/blank lines have no result)."""
    cmds = [l for l in lines if l.strip() and not l.lstrip().startswith("#")]
    rows = []
    for i, c in enumerate(cmds):
        r = res[i] if i < len(res) else {"MISSING": True}
        rows.append((c, r))
    for r in res[len(cmds):]:
        rows.append(("<extra>", r))
    return rows


def xlsx(name):
    path = os.path.join(WORK, name)
    z = zipfile.ZipFile(path)
    wb = z.read("xl/workbook.xml").decode("utf-8")
    names = re.findall(r"<definedName(\s[^>]*)?>(.*?)</definedName>", wb, re.S)
    sheets = re.findall(r'<sheet [^>]*name="([^"]*)"', wb)
    ss = []
    if "xl/sharedStrings.xml" in z.namelist():
        x = z.read("xl/sharedStrings.xml").decode("utf-8")
        for si in re.findall(r"<si>(.*?)</si>", x, re.S):
            ss.append("".join(re.findall(r"<t[^>]*>(.*?)</t>", si, re.S)))
    data = {}
    for idx, sh in enumerate(sheets, 1):
        fn = f"xl/worksheets/sheet{idx}.xml"
        if fn not in z.namelist():
            continue
        s = z.read(fn).decode("utf-8")
        cells = {}
        for m in re.finditer(r'<c r="([A-Z]+\d+)"([^>]*?)(?:/>|>(.*?)</c>)', s, re.S):
            r, attrs, body = m.groups()
            body = body or ""
            f = re.search(r"<f[^>]*>(.*?)</f>", body, re.S)
            v = re.search(r"<v>(.*?)</v>", body, re.S)
            t = re.search(r't="(\w+)"', attrs)
            val = v.group(1) if v else None
            if t and t.group(1) == "s" and val is not None:
                val = ss[int(val)]
            cells[r] = (f.group(1) if f else None, val)
        data[sh] = cells
    return {"names": [((a or "").strip(), d.replace("&apos;", "'")) for a, d in names], "cells": data}
