"""Edge-case matrix for RT-CALC-04 (agent QA evidence, 2026-12-29).

Usage: python -I cases.py <cli.exe> <workdir> <out-log> [case-filter]

Oracle: for every reference-type name an equivalent cell formula `=SUM(<same reference>)` lives
on sheet `O` (which is never edited structurally). The spec says a name is adjusted "by the same
rules as a formula's references", so after each row/column command the name's stored definition
must equal the adjusted oracle formula's argument. Also checked: one undo restores every name to
its pre-command definition, redo re-applies the command,
(Relative and mixed references are refused by formula.defineName: "Dung tham chieu tuyet doi";
they are covered separately by imported_relative.py.) save to XLSX + reopen keeps the adjusted
definitions, and `=SUM(name)` cells on `O` equal the oracle values.
"""
import json, os, re, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import harness as H

T1 = "'Trang 1'"
T2 = "'Trang 2'"

# (name, scope or "", definition as typed (vi-VN), oracle formula or None, value-check formula or None)
ROW_NAMES = [
    ("RAbs", "", f"={T1}!$A$3:$A$6", f"=SUM({T1}!$A$3:$A$6)", "=SUM(RAbs)"),
    ("RCell", "", f"={T1}!$A$4", f"=SUM({T1}!$A$4)", "=SUM(RCell)"),
    ("RRows", "", f"={T1}!$3:$6", f"=SUM({T1}!$3:$6)", "=SUM(RRows)"),
    ("RRow4", "", f"={T1}!$4:$4", f"=SUM({T1}!$4:$4)", "=SUM(RRow4)"),
    ("RColA", "", f"={T1}!$A:$A", f"=SUM({T1}!$A:$A)", "=SUM(RColA)"),
    ("ROff", "", f"=OFFSET({T1}!$A$3;0;0;4;1)", f"=SUM(OFFSET({T1}!$A$3;0;0;4;1))", "=SUM(ROff)"),
    ("RConst", "", "=0,1", None, "=RConst"),
    ("RSumF", "", f"=SUM({T1}!$A$3:$A$6)", f"=SUM(SUM({T1}!$A$3:$A$6))", "=RSumF"),
    ("ROther", "", f"={T2}!$A$3:$A$6", f"=SUM({T2}!$A$3:$A$6)", "=SUM(ROther)"),
    ("RScopeT1", "Trang 1", f"={T1}!$A$5", f"=SUM({T1}!$A$5)", None),
    ("RScopeT2", "Trang 2", f"={T1}!$A$5:$A$6", f"=SUM({T1}!$A$5:$A$6)", None),
    ("Dup", "", f"={T1}!$A$3", f"=SUM({T1}!$A$3)", "=SUM(Dup)"),
    ("Dup", "Trang 2", f"={T2}!$A$3", f"=SUM({T2}!$A$3)", None),
]

COL_NAMES = [
    ("CAbs", "", f"={T1}!$C$1:$F$1", f"=SUM({T1}!$C$1:$F$1)", "=SUM(CAbs)"),
    ("CCell", "", f"={T1}!$D$1", f"=SUM({T1}!$D$1)", "=SUM(CCell)"),
    ("CCols", "", f"={T1}!$C:$F", f"=SUM({T1}!$C:$F)", "=SUM(CCols)"),
    ("CColD", "", f"={T1}!$D:$D", f"=SUM({T1}!$D:$D)", "=SUM(CColD)"),
    ("CRow1", "", f"={T1}!$1:$1", f"=SUM({T1}!$1:$1)", "=SUM(CRow1)"),
    ("COff", "", f"=OFFSET({T1}!$C$1;0;0;1;4)", f"=SUM(OFFSET({T1}!$C$1;0;0;1;4))", "=SUM(COff)"),
    ("COther", "", f"={T2}!$C$1:$F$1", f"=SUM({T2}!$C$1:$F$1)", "=SUM(COther)"),
    ("CScopeT1", "Trang 1", f"={T1}!$E$1", f"=SUM({T1}!$E$1)", None),
    ("CScopeT2", "Trang 2", f"={T1}!$E$1:$F$1", f"=SUM({T1}!$E$1:$F$1)", None),
]

ROW_OPS = [
    ("row-insert-before", "row.insert at=2 count=2"),
    ("row-insert-at-first", "row.insert at=3 count=2"),
    ("row-insert-inside", "row.insert at=4 count=2"),
    ("row-insert-at-last", "row.insert at=6 count=2"),
    ("row-insert-after-last", "row.insert at=7 count=2"),
    ("row-insert-far-after", "row.insert at=9 count=1"),
    ("row-delete-before", "row.delete at=1 count=1"),
    ("row-delete-inside", "row.delete at=4 count=2"),
    ("row-delete-across-top", "row.delete at=2 count=3"),
    ("row-delete-across-bottom", "row.delete at=5 count=4"),
    ("row-delete-exact", "row.delete at=3 count=4"),
    ("row-delete-superset", "row.delete at=2 count=6"),
    ("row-delete-after", "row.delete at=8 count=1"),
]

COL_OPS = [
    ("col-insert-before", "column.insert at=B count=2"),
    ("col-insert-at-first", "column.insert at=C count=2"),
    ("col-insert-inside", "column.insert at=D count=2"),
    ("col-insert-at-last", "column.insert at=F count=2"),
    ("col-insert-after-last", "column.insert at=G count=2"),
    ("col-delete-before", "column.delete at=A count=1"),
    ("col-delete-inside", "column.delete at=D count=2"),
    ("col-delete-across-left", "column.delete at=B count=3"),
    ("col-delete-across-right", "column.delete at=E count=4"),
    ("col-delete-exact", "column.delete at=C count=4"),
    ("col-delete-superset", "column.delete at=B count=6"),
    ("col-delete-after", "column.delete at=H count=1"),
]


def q(s):
    return '"' + s.replace('\\', '\\\\').replace('"', '\\"') + '"'


def setup_lines(names):
    L = ["file.new"]
    for i in range(1, 11):
        L.append(f"cell.set cell=A{i} text={2 ** (i - 1)}")
    for j, col in enumerate("BCDEFGHIJ", start=1):
        L.append(f"cell.set cell={col}1 text={2 ** (10 + j)}")
    L += ["sheet.add name=O", "sheet.add " + "name=" + q("Trang 2")]
    L.append("sheet.activate sheet=" + q("Trang 2"))
    for i in range(1, 11):
        L.append(f"cell.set cell=A{i} text={1000 + i}")
    for j, col in enumerate("BCDEFGHIJ", start=1):
        L.append(f"cell.set cell={col}1 text={2000 + j}")
    L.append("sheet.activate sheet=" + q("Trang 1"))
    for (n, sc, d, _o, _v) in names:
        s = f"formula.defineName name={n} definition={q(d)}"
        if sc:
            s += " scope=" + q(sc)
        L.append(s)
    L.append("sheet.activate sheet=O")
    for i, (n, sc, d, o, v) in enumerate(names, start=1):
        if o:
            L.append(f"cell.set cell=A{i} text={q(o)}")
        if v:
            L.append(f"cell.set cell=B{i} text={q(v)}")
    L.append("sheet.activate sheet=" + q("Trang 1"))
    return L


def norm(d):
    if d is None:
        return None
    d = d.strip()
    if d.startswith("="):
        d = d[1:]
    return d.replace("'", "").replace(" ", "").upper().replace("&APOS;", "")


def inner_sum(f):
    if f is None:
        return None
    f = f.strip().lstrip("=")
    m = re.match(r"(?i)SUM\((.*)\)$", f, re.S)
    return m.group(1) if m else f


def xnames(x):
    out = {}
    for attrs, d in x["names"]:
        n = re.search(r'name="([^"]*)"', attrs).group(1)
        lid = re.search(r'localSheetId="(\d+)"', attrs)
        out[(n.upper(), int(lid.group(1)) if lid else None)] = d
    return out


def scope_id(sc):
    return {"": None, "Trang 1": 0, "O": 1, "Trang 2": 2}[sc]


def list_names_text(r):
    return r.get("text") or json.dumps(r, ensure_ascii=False)


def run_case(cid, names, op, log):
    p = cid
    L = setup_lines(names)
    L += [f"file.saveAs path={p}-before.xlsx", "formulas.listNames", op,
          "formulas.listNames", f"file.saveAs path={p}-after.xlsx",
          "history.undo", "formulas.listNames", f"file.saveAs path={p}-undo.xlsx",
          "history.redo", "formulas.listNames", f"file.saveAs path={p}-redo.xlsx",
          f"file.open path={p}-after.xlsx", "formulas.listNames",
          "formula.recalculate", f"file.saveAs path={p}-reopen.xlsx allowConversion=true"]
    res, err, rc = H.run(L)
    rows = H.show(L, res)
    bad = [(c, r) for c, r in rows if r.get("status") not in ("done", "done-with-text", "done-with-warnings") and not c.startswith("formulas.listNames")]
    log.write(f"\n=== {cid}: {op}\n")
    if bad:
        for c, r in bad:
            log.write(f"  NOT-DONE: {c} -> {json.dumps(r, ensure_ascii=False)[:300]}\n")
    if rc != 0 or err.strip():
        log.write(f"  rc={rc} stderr={err.strip()[:300]}\n")
    ln = [r for c, r in rows if c.startswith("formulas.listNames")]
    labels = ["before", "after", "undo", "redo", "reopen"]
    for lab, r in zip(labels, ln):
        log.write(f"  listNames[{lab}]:\n")
        for line in list_names_text(r).splitlines():
            log.write(f"    {line}\n")
    try:
        X = {k: H.xlsx(f"{p}-{k}.xlsx") for k in ["before", "after", "undo", "redo", "reopen"]}
    except Exception as e:
        log.write(f"  XLSX read error: {e}\n")
        return [(cid, "?", "ERROR", str(e))]
    N = {k: xnames(v) for k, v in X.items()}
    O = {k: v["cells"].get("O", {}) for k, v in X.items()}
    findings = []
    log.write("  name | scope | before | after | oracle(after) | undo | redo | reopen | value(after) vs oracle | verdict\n")
    for i, (n, sc, d, o, v) in enumerate(names, start=1):
        key = (n.upper(), scope_id(sc))
        b, a, u, rd, ro = (N[k].get(key) for k in labels)
        orc = inner_sum(O["after"].get(f"A{i}", (None, None))[0]) if o else None
        oval = O["after"].get(f"A{i}", (None, None))[1] if o else None
        val = O["after"].get(f"B{i}", (None, None))[1] if v else None
        rval = O["reopen"].get(f"B{i}", (None, None))[1] if v else None
        probs = []
        if a is None:
            probs.append("name missing after op")
        elif o:
            if "#REF!" in (orc or "").upper():
                if "#REF!" not in a.upper():
                    probs.append("oracle is #REF! but name is not")
            elif norm(a) != norm(orc):
                probs.append("definition != oracle")
        else:
            if norm(a) != norm(b):
                probs.append("constant changed")
        if norm(u) != norm(b):
            probs.append("undo does not restore")
        if norm(rd) != norm(a):
            probs.append("redo differs from after")
        if norm(ro) != norm(a):
            probs.append("reopen differs from after")
        if v and o and n not in ("RRel", "CRel"):
            if oval is not None and val is not None and oval != val and "#REF!" not in (orc or "").upper():
                try:
                    if abs(float(oval) - float(val)) > 1e-9:
                        probs.append(f"value {val} != oracle {oval}")
                except ValueError:
                    probs.append(f"value {val} != oracle {oval}")
        if v and val != rval:
            probs.append(f"reopen value {rval} != {val}")
        verdict = "OK" if not probs else "FAIL: " + "; ".join(probs)
        log.write(f"  {n} | {sc or 'WB'} | {b} | {a} | {orc} | {u} | {rd} | {ro} | {val} vs {oval} | {verdict}\n")
        findings.append((cid, n + ("@" + sc if sc else ""), verdict, a))
    return findings


def main():
    exe, work, out = sys.argv[1:4]
    filt = sys.argv[4] if len(sys.argv) > 4 else ""
    H.setup(exe, work)
    allf = []
    with open(out, "w", encoding="utf-8", newline="\n") as log:
        log.write(f"cli: {exe}\n")
        for cid, op in ROW_OPS:
            if filt in cid:
                allf += run_case(cid, ROW_NAMES, op, log)
        for cid, op in COL_OPS:
            if filt in cid:
                allf += run_case(cid, COL_NAMES, op, log)
        fails = [f for f in allf if f[2] != "OK"]
        log.write(f"\n=== SUMMARY: {len(allf)} name checks, {len(fails)} not OK\n")
        for f in fails:
            log.write(f"  {f[0]} {f[1]}: {f[2]} (after={f[3]})\n")
    print("written", out)


if __name__ == "__main__":
    main()
