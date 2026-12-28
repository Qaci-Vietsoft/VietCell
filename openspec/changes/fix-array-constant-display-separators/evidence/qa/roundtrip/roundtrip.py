"""Black-box round-trip probe for formula display (RT-CALC-06 QA).

Usage: python -I roundtrip.py <exe> <workdir> <cases.json> <report.json>

For each case: type `typed` into H1 (after `setup` commands, under `locale`),
read the displayed text from formulas.showFormulas (D1), then in a fresh
session type the same into H1 and D1 into H20, and compare stored formula
(from XLSX), value block and displayed text.
"""
import csv, io, json, os, re, subprocess, sys, zipfile, zlib

exe, work, cases_path, report_path = sys.argv[1:5]
os.makedirs(work, exist_ok=True)
env = dict(os.environ, VIETCELL_RECOVERY_DIR=os.path.join(work, "rec"))
os.makedirs(env["VIETCELL_RECOVERY_DIR"], exist_ok=True)


def q(text):
    if "\\'" in text:
        raise ValueError("cannot quote: " + text)
    return "'" + text.replace("'", "\\'") + "'"


def run(lines, tag):
    script = "\n".join(lines) + "\n"
    with open(os.path.join(work, tag + ".txt"), "w", encoding="utf-8") as f:
        f.write(script)
    p = subprocess.run([exe, "script", "--json"], input=script.encode("utf-8"),
                       capture_output=True, env=env, cwd=work)
    out = p.stdout.decode("utf-8", "replace")
    with open(os.path.join(work, tag + "_out.json"), "w", encoding="utf-8") as f:
        f.write(out)
        if p.stderr:
            f.write("\n#STDERR " + p.stderr.decode("utf-8", "replace"))
    res = []
    for line in out.splitlines():
        line = line.strip()
        if line:
            try:
                res.append(json.loads(line))
            except Exception:
                res.append({"raw": line})
    return p.returncode, res, p.stderr.decode("utf-8", "replace")


def shown(results, cell):
    for o in results:
        t = o.get("text") or ""
        if t.startswith("Đã bật hiển thị công thức") or "\n" + cell + ": " in t:
            for ln in t.split("\n"):
                if ln.startswith(cell + ": "):
                    return ln[len(cell) + 2:]
    return None


def stored(xlsx, cell):
    try:
        z = zipfile.ZipFile(xlsx)
    except Exception as e:
        return "ERR:" + str(e)
    names = sorted(n for n in z.namelist() if re.match(r"xl/worksheets/sheet\d+\.xml", n))
    x = z.read(names[0]).decode("utf-8")
    m = re.search(r'<c r="' + cell + r'"[^>]*>(.*?)</c>', x, re.S)
    if not m:
        return None
    f = re.search(r"<f[^>]*>(.*?)</f>", m.group(1), re.S)
    if not f:
        return None
    s = f.group(1)
    for a, b in (("&lt;", "<"), ("&gt;", ">"), ("&quot;", '"'), ("&apos;", "'"), ("&amp;", "&")):
        s = s.replace(a, b)
    return s


def grid(csvp, delim=";"):
    try:
        with open(csvp, encoding="utf-8-sig") as f:
            return list(csv.reader(f, delimiter=delim))
    except Exception:
        return []


def block(g, r0, c0=7, h=3, w=3):
    out = []
    for r in range(r0, r0 + h):
        row = g[r] if r < len(g) else []
        out.append([row[c] if c < len(row) else "" for c in range(c0, c0 + w)])
    return out


def pdf_texts(path):
    try:
        data = open(path, "rb").read()
    except Exception:
        return []
    texts = []
    for m in re.finditer(rb"stream\r?\n(.*?)\r?\nendstream", data, re.S):
        s = m.group(1)
        try:
            s = zlib.decompress(s)
        except Exception:
            pass
        for h in re.findall(rb"/ActualText <FEFF([0-9A-Fa-f]*)>", s):
            try:
                texts.append(bytes.fromhex(h.decode()).decode("utf-16-be"))
            except Exception:
                pass
    return texts


cases = json.load(open(cases_path, encoding="utf-8"))
report = []
for i, c in enumerate(cases):
    cid = c["id"]
    loc = c.get("locale", "vi-VN")
    pre = [l for l in c.get("setup", [])]
    head = ["data.setLocale locale=" + loc] + pre
    w = work
    x1 = os.path.join(w, cid + "_1.xlsx")
    c1 = os.path.join(w, cid + "_1.csv")
    rc1, r1, e1 = run(head + ["cell.set cell=H1 text=" + q(c["typed"]),
                              "formulas.showFormulas enabled=true",
                              "formulas.evaluateFormula cell=H1",
                              'file.saveAs path="%s"' % x1,
                              'file.exportCsv path="%s"' % c1], cid + "_1")
    entry = {"id": cid, "locale": loc, "typed": c["typed"], "expect": c.get("expect"),
             "setup": pre, "rc1": rc1}
    if rc1 != 0:
        entry["entry_error"] = [o.get("text") for o in r1 if not o.get("success", True)] or e1
        report.append(entry)
        continue
    d1 = shown(r1, "H1")
    ev = None
    for o in r1:
        t = o.get("text") or ""
        if t.startswith("=") and "\n" in t:
            ev = t.split("\n")[0]
    s1 = stored(x1, "H1")
    dl = "," if loc == "en-US" else ";"
    v1 = block(grid(c1, dl), 0)
    entry.update({"shown": d1, "evaluate_shown": ev, "stored1": s1, "value1": v1,
                  "shown_equals_typed": d1 == c["typed"]})
    if d1 is None:
        entry["note"] = "no shown text"
        report.append(entry)
        continue
    x2 = os.path.join(w, cid + "_2.xlsx")
    c2 = os.path.join(w, cid + "_2.csv")
    p2 = os.path.join(w, cid + "_2.pdf")
    rc2, r2, e2 = run(head + ["cell.set cell=H1 text=" + q(c["typed"]),
                              "cell.set cell=H20 text=" + q(d1),
                              "formulas.showFormulas enabled=true",
                              'file.saveAs path="%s"' % x2,
                              'file.exportCsv path="%s"' % c2,
                              'file.exportPdf path="%s"' % p2], cid + "_2")
    entry["rc2"] = rc2
    if rc2 != 0:
        entry["reentry_error"] = [o.get("text") for o in r2 if not o.get("success", True)] or e2
        entry["pass"] = False
        report.append(entry)
        continue
    g2 = grid(c2, dl)
    s1b, s2 = stored(x2, "H1"), stored(x2, "H20")
    v1b, v2 = block(g2, 0), block(g2, 19)
    d2 = shown(r2, "H20")
    pdf = pdf_texts(p2)
    entry.update({"stored2_H1": s1b, "stored2_H20": s2, "value2_H1": v1b, "value2_H20": v2,
                  "shown_reentered": d2,
                  "pdf_has_shown": d1 in pdf, "pdf_formula_texts": [t for t in pdf if t.startswith("=")][:4]})
    ok = (s1b == s2 and v1b == v2 and d2 == d1)
    if c.get("expect") is not None:
        entry["expect_ok"] = (v1[0][0] == c["expect"])
        ok = ok and entry["expect_ok"]
    if c.get("expect_shown") is not None:
        entry["expect_shown_ok"] = (d1 == c["expect_shown"])
        ok = ok and entry["expect_shown_ok"]
    entry["pass"] = ok
    report.append(entry)
    print(("PASS " if ok else "FAIL ") + cid, flush=True)

json.dump(report, open(report_path, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
