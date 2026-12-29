"""Black-box QA for fix-xlsx-array-constant-formulas (QA-A-01)."""
import sys, re, html, hashlib, zipfile, csv, io
from qalib import *
setup(sys.argv[1] if len(sys.argv) > 1 else "cli-B.exe", sys.argv[2] if len(sys.argv) > 2 else "qa-B-log.txt")
TAG = sys.argv[3] if len(sys.argv) > 3 else "b"

def fx(path, sheet="xl/worksheets/sheet1.xml"):
    """Map cell ref -> (attrs, formula text) from raw sheet XML."""
    x = zipfile.ZipFile(path).read(sheet).decode("utf-8")
    out = {}
    for m in re.finditer(r'<c r="([A-Z]+\d+)"[^>]*?(?:/>|>(.*?)</c>)', x, re.S):
        inner = m.group(2) or ""
        f = re.search(r'<f([^>]*)>(.*?)</f>', inner, re.S) or re.search(r'<f([^>]*)/>', inner)
        if f:
            out[m.group(1)] = (f.group(1).strip(), html.unescape(f.group(2)) if f.lastindex >= 2 else "")
    return out, x

def fxs(path):
    try: return fx(path)
    except FileNotFoundError:
        note("missing file", path); return {}, ""

def rows(name):
    if not (OUT / name).exists(): return ["<missing>"]
    t = open(OUT / name, encoding="utf-8-sig").read()
    d = ";" if '";"' in t else ","
    return list(csv.reader(io.StringIO(t), delimiter=d))

def allpkg(path):
    z = zipfile.ZipFile(path)
    return {n: z.read(n).decode("utf-8", "replace") for n in z.namelist() if n.endswith(".xml") or n.endswith(".rels")}

CASES_EN = [  # cell, typed text, expected stored formula text, spills?
    ("A1", "={1,2,3}", "{1,2,3}", True),
    ("A3", "={1,2,3}*{4;5}", "{1,2,3}*{4;5}", True),
    ("A6", "=SUM({1,2})+{3}", "SUM({1,2})+{3}", False),
    ("A8", "={5}", "{5}", False),
    ("A9", '={"{","}"}', '{"{","}"}', True),
    ("A10", '="{"&{1,2}', '"{"&{1,2}', True),
    ("A11", '="}x{"', '"}x{"', False),
    ("A12", '=LEN("{}")', 'LEN("{}")', False),
    ("A13", "=SUM(A1:C1)", "SUM(A1:C1)", False),
    ("A14", "=1+2", "1+2", False),
    ("A15", '={"a";"b"}&"}"', '{"a";"b"}&"}"', True),
]
lines = ["data.setLocale locale=en-US"] + [cs(c, t) for c, t, _, _ in CASES_EN] + [
    f"file.saveAs path={P(TAG+'-en1.xlsx')}", f"file.saveAs path={P(TAG+'-en2.xlsx')}", f"file.exportCsv path={P(TAG+'-en.csv')}"]
res = run("B1 en-US array constants saved", lines)
for i, r in enumerate(res):
    if not ok(r): note(f"B1 step {i} not success", json.dumps(r, ensure_ascii=False))
fm, x = fx(P(TAG + "-en1.xlsx"))
for c, t, exp, sp in CASES_EN:
    got = fm.get(c)
    check(f"B1 raw XML {c} stores {exp!r}", got is not None and got[1] == exp, repr(got))
    if not sp and "{" not in exp:
        check(f"B1 raw XML {c} non-array formula has no t=\"array\" attribute", got is not None and 't="array"' not in got[0], repr(got))
    elif not sp:
        note(f"B1 raw XML {c} non-spilling array-constant formula attrs", repr(got))
    else:
        check(f"B1 raw XML {c} spilling formula carries an array ref", got is not None and "ref=" in got[0], repr(got))
pk = allpkg(P(TAG + "-en1.xlsx"))
check("B1 no literal '{=' anywhere in package", not any("{=" in v for v in pk.values()), [n for n, v in pk.items() if "{=" in v])
b1 = open(P(TAG + "-en1.xlsx"), "rb").read(); b2 = open(P(TAG + "-en2.xlsx"), "rb").read()
check("B1 two saves byte-identical", b1 == b2, f"{hashlib.sha256(b1).hexdigest()[:12]} vs {hashlib.sha256(b2).hexdigest()[:12]}")
s = Snap(P(TAG + "-en1.xlsx"))
note("B1 cached values", " ".join(f"{c}={s.v(c)!r}" for c in ["A1", "B1", "C1", "A3", "C4", "A6", "A8", "A9", "B9", "A10", "B10", "A11", "A12", "A13", "A14", "A15", "A16"]))

# reopen, recalc, save again
res = run("B2 reopen en-US, recalc, re-save", [f"file.open path={P(TAG+'-en1.xlsx')}", "formula.recalculate",
    f"file.saveAs path={P(TAG+'-en3.xlsx')} allowConversion=true", f"file.exportCsv path={P(TAG+'-en3.csv')}"])
check("B2 reopen success", ok(res[0]), json.dumps(res[0], ensure_ascii=False))
fm3, _ = fxs(P(TAG + "-en3.xlsx"))
for c, t, exp, sp in CASES_EN:
    check(f"B2 after reopen+resave {c} still {exp!r}", fm3.get(c) == fm.get(c), f"{fm3.get(c)!r} vs {fm.get(c)!r}")
c1 = rows(TAG + "-en.csv"); c3 = rows(TAG + "-en3.csv")
check("B2 all results after reopen+recalc equal results before save (CSV)", c1 == c3, f"\nbefore:\n{c1}\nafter:\n{c3}")
note("B2 CSV after reopen", repr(c3))
s3 = Snap(P(TAG + "-en3.xlsx"))
note("B2 cached values after reopen+recalc+save", " ".join(f"{c}={s3.v(c)!r}" for c in ["A1", "B1", "C1", "A3", "C4", "A6", "A8", "A9", "B9", "A10", "B10", "A15", "A16"]))

# vi-VN typed
CASES_VI = [
    ("A1", "={1\\2\\3}", "{1,2,3}"),
    ("A3", "={1\\2\\3}*{4;5}", "{1,2,3}*{4;5}"),
    ("A6", "=SUM({1\\2})+{3}", "SUM({1,2})+{3}"),
    ("A8", "={1,5\\2,5}", "{1.5,2.5}"),
    ("A10", "=SUM(A1:C1;1)", "SUM(A1:C1,1)"),
]
res = run("B3 vi-VN typed", ["data.setLocale locale=vi-VN"] + [cs(c, t) for c, t, _ in CASES_VI] +
          [f"file.saveAs path={P(TAG+'-vi.xlsx')}", f"file.exportCsv path={P(TAG+'-vi.csv')}"])
for i, r in enumerate(res):
    if not ok(r): note(f"B3 step {i} not success", json.dumps(r, ensure_ascii=False))
fv, _ = fx(P(TAG + "-vi.xlsx"))
for c, t, exp in CASES_VI:
    check(f"B3 vi-VN {t!r} stored as {exp!r}", fv.get(c) is not None and fv[c][1] == exp, repr(fv.get(c)))
res = run("B3b reopen vi-VN file", [f"file.open path={P(TAG+'-vi.xlsx')}", "formula.recalculate", f"file.exportCsv path={P(TAG+'-vi2.csv')}",
                                     f"file.saveAs path={P(TAG+'-vi2.xlsx')} allowConversion=true"])
v1 = rows(TAG + "-vi.csv"); v2 = rows(TAG + "-vi2.csv")
check("B3b vi-VN results identical after reopen+recalc", v1 == v2, f"\nbefore:\n{v1}\nafter:\n{v2}")
fv2, _ = fxs(P(TAG + "-vi2.xlsx"))
check("B3b vi-VN formulas identical after reopen+resave", all(fv2.get(c) == fv.get(c) for c, _, _ in CASES_VI), repr({c: (fv.get(c), fv2.get(c)) for c, _, _ in CASES_VI}))

# legacy CSE array formula from a foreign file
import openpyxl
from openpyxl.worksheet.formula import ArrayFormula
wb = openpyxl.Workbook(); ws = wb.active
for i in range(1, 4): ws.cell(i, 2, i)
ws["A1"] = ArrayFormula("A1:A3", "=B1:B3*2")
ws["D1"] = ArrayFormula("D1", "=SUM(B1:B3*{1;2;3})")
ws["E1"] = "=SUM(B1:B3)"
wb.save(OUT / (TAG + "-legacy-in.xlsx"))
fin, _ = fx(P(TAG + "-legacy-in.xlsx"))
note("B4 foreign input formulas", repr(fin))
res = run("B4 legacy CSE array formula round trip", [f"file.open path={P(TAG+'-legacy-in.xlsx')}", "formula.recalculate",
    f"file.saveAs path={P(TAG+'-legacy-out.xlsx')} allowConversion=true", f"file.exportCsv path={P(TAG+'-legacy.csv')}"])
check("B4 open foreign legacy file", ok(res[0]), json.dumps(res[0], ensure_ascii=False))
fo, _ = fxs(P(TAG + "-legacy-out.xlsx"))
check("B4 A1 legacy array keeps text B1:B3*2 with t=array ref=A1:A3", fo.get("A1") is not None and fo["A1"][1] == "B1:B3*2" and 't="array"' in fo["A1"][0] and 'A1:A3' in fo["A1"][0], repr(fo.get("A1")))
check("B4 D1 legacy array with inner constant keeps braces", fo.get("D1") is not None and fo["D1"][1] == "SUM(B1:B3*{1;2;3})", repr(fo.get("D1")))
check("B4 E1 ordinary formula unchanged, no array attrs", fo.get("E1") is not None and fo["E1"][1] == "SUM(B1:B3)" and 't="array"' not in fo["E1"][0], repr(fo.get("E1")))
check("B4 no '{=' leaked", not any("{=" in v for v in allpkg(P(TAG + "-legacy-out.xlsx")).values()))
note("B4 CSV after open", open(OUT / (TAG + "-legacy.csv"), encoding="utf-8-sig").read().replace("\n", " | "))

# other places formulas live: defined name, conditional formatting, validation
res = run("B5 names / CF / validation with array constants", ["data.setLocale locale=en-US",
    "formula.defineName name=Hang definition={1,2,3}", "cell.set cell=A1 text==SUM(Hang)", "cell.set cell=B1 text==SUM({1,2})",
    f"file.saveAs path={P(TAG+'-names.xlsx')}"])
for i, r in enumerate(res):
    if not ok(r): note(f"B5 step {i} not success", json.dumps(r, ensure_ascii=False))
pk = allpkg(P(TAG + "-names.xlsx"))
wbx = pk.get("xl/workbook.xml", "")
note("B5 definedNames XML", re.findall(r"<definedName[^>]*>.*?</definedName>", wbx))
check("B5 no '{=' anywhere", not any("{=" in v for v in pk.values()))
fn, _ = fx(P(TAG + "-names.xlsx"))
check("B5 B1 =SUM({1,2}) stored intact", fn.get("B1", ("", ""))[1] == "SUM({1,2})", repr(fn.get("B1")))
summary()
