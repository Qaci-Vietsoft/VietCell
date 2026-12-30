"""Black-box QA for fix-cut-paste-moves-cells (RT-EDIT-07)."""
import sys, csv
from qalib import *
setup(sys.argv[1] if len(sys.argv) > 1 else "cli-A.exe", "qa-A-log.txt")
N = norm

def sel(r): return f"selection.set cell={r.split(':')[0]} range={r}"

def csvrows(name):
    with open(OUT / name, encoding="utf-8-sig") as f: return list(csv.reader(f, delimiter=";"))

# ---------- Controls: writer round-trips each property when placed directly at E5 ----------
res = run("CTRL control workbook", [
    cs("E5", "5"), sel("E5"), "insert.note text=GhiChu", "insert.hyperlink url=https://vietcell.example label=5",
    "review.newComment cell=E6 text=BinhLuan", cs("E6", "6"), "formula.defineName name=Gia definition==$E$5",
    cs("C1", "=E5*10"), f"file.saveAs path={P('ctrl.xlsx')}"])
s = Snap(P("ctrl.xlsx"))
note("CTRL sheet names", str(s.wf.sheetnames))
check("CTRL note round-trips", s.note("E5") is not None, repr(s.note("E5")))
check("CTRL hyperlink round-trips", s.link("E5") is not None, repr(s.link("E5")))
check("CTRL threaded comment saved", any("E6" in v for v in s.threaded().values()) or s.note("E6") is not None, repr(s.threaded()))
check("CTRL defined name round-trips", "Gia" in s.names(), repr(s.names()))
check("CTRL cached value C1", s.v("C1") == 50, repr(s.v("C1")))
SH = s.wf.sheetnames[0]

# ---------- D1: delta scenario "Cutting and pasting moves the cells, their notes and the references to them" ----------
res = run("D1 delta scenario 1", [
    cs("A1", "5"), sel("A1"), "insert.note text=GhiChu", cs("C1", "=A1*10"),
    sel("A1"), "edit.cut", f"file.saveAs path={P('d1-cut.xlsx')}", f"file.exportCsv path={P('d1-cut.csv')}",
    sel("E5"), "edit.paste", f"file.saveAs path={P('d1-paste.xlsx')}", f"file.exportCsv path={P('d1-paste.csv')}",
    "history.undo", f"file.saveAs path={P('d1-undo.xlsx')}",
    "history.redo", f"file.saveAs path={P('d1-redo.xlsx')}"])
check("D1 edit.cut success", ok(R(res, 5)), json.dumps(R(res, 5), ensure_ascii=False))
a = Snap(P("d1-cut.xlsx"))
check("D1 after cut: A1 still 5", a.v("A1") == 5, repr(a.v("A1")))
check("D1 after cut: C1 still =A1*10 showing 50", N(a.f("C1")) == "A1*10" and a.v("C1") == 50, f"{a.f('C1')} {a.v('C1')}")
check("D1 after cut: note still on A1", a.note("A1") is not None)
r = csvrows("d1-cut.csv"); check("D1 after cut CSV: A1=5 C1=50", r[0][0] == "5" and r[0][2] == "50", repr(r[:1]))
check("D1 edit.paste success", ok(R(res, 9)), json.dumps(R(res, 9), ensure_ascii=False))
b = Snap(P("d1-paste.xlsx"))
check("D1 after paste: E5 = 5", b.v("E5") == 5, repr(b.v("E5")))
check("D1 after paste: E5 has note", b.note("E5") is not None, repr(b.note("E5")))
check("D1 after paste: A1 empty, no note", b.f("A1") is None and b.note("A1") is None, f"{b.f('A1')!r} {b.note('A1')!r}")
check("D1 after paste: C1 = E5*10 showing 50", N(b.f("C1")) == "E5*10" and b.v("C1") == 50, f"{b.f('C1')} {b.v('C1')}")
r = csvrows("d1-paste.csv"); check("D1 after paste CSV: C1=50, E5=5", r[0][2] == "50" and r[4][4] == "5", repr(r[:5]))
check("D1 undo success", ok(R(res, 12)), json.dumps(R(res, 12), ensure_ascii=False))
c = Snap(P("d1-undo.xlsx"))
check("D1 one undo restores A1=5, note, C1 =A1*10, E5 empty",
      c.v("A1") == 5 and c.note("A1") is not None and N(c.f("C1")) == "A1*10" and c.v("C1") == 50 and c.f("E5") is None and c.note("E5") is None,
      f"A1={c.v('A1')} n={c.note('A1')!r} C1={c.f('C1')} {c.v('C1')} E5={c.f('E5')!r} nE5={c.note('E5')!r}")
d = Snap(P("d1-redo.xlsx"))
check("D1 redo re-applies the move in one step",
      d.v("E5") == 5 and d.note("E5") is not None and d.f("A1") is None and N(d.f("C1")) == "E5*10",
      f"E5={d.v('E5')} A1={d.f('A1')!r} C1={d.f('C1')}")

# ---------- D2: delta scenario "A cut formula moves with its own references" ----------
res = run("D2 delta scenario 2", [
    cs("A1", "2"), cs("A2", "=A1*3"), cs("D1", "=A2+1"),
    "sheet.add name=Dich", f"sheet.activate sheet={q(SH)}", sel("A1:A2"), "edit.cut",
    "sheet.activate sheet=Dich", sel("B1"), "edit.paste", f"file.saveAs path={P('d2-paste.xlsx')}",
    "history.undo", f"file.saveAs path={P('d2-undo.xlsx')}"])
check("D2 cut formula cell allowed", ok(R(res, 6)), json.dumps(R(res, 6), ensure_ascii=False))
check("D2 paste on other sheet success", ok(R(res, 9)), json.dumps(R(res, 9), ensure_ascii=False))
b = Snap(P("d2-paste.xlsx"))
check("D2 Dich!B1 = 2", b.v("B1", "Dich") == 2, repr(b.v("B1", "Dich")))
check("D2 Dich!B2 refers to its B1 and shows 6", N(b.f("B2", "Dich")) in ("B1*3", "DICH!B1*3") and b.v("B2", "Dich") == 6, f"{b.f('B2','Dich')} {b.v('B2','Dich')}")
check("D2 source A1:A2 empty", b.f("A1", SH) is None and b.f("A2", SH) is None, f"{b.f('A1',SH)!r} {b.f('A2',SH)!r}")
check("D2 D1 now refers to Dich!B2 (=7)", N(b.f("D1", SH)) == "DICH!B2+1" and b.v("D1", SH) == 7, f"{b.f('D1',SH)} {b.v('D1',SH)}")
c = Snap(P("d2-undo.xlsx"))
check("D2 one undo restores source and D1", c.v("A1", SH) == 2 and N(c.f("A2", SH)) == "A1*3" and N(c.f("D1", SH)) == "A2+1" and c.f("B1", "Dich") is None,
      f"A1={c.v('A1',SH)} A2={c.f('A2',SH)} D1={c.f('D1',SH)} DichB1={c.f('B1','Dich')!r}")

# ---------- E1: reference from moved formula to a cell outside the block stays fixed ----------
res = run("E1 outside refs not shifted", [
    cs("B10", "7"), cs("A2", "=B10*2"), sel("A2"), "edit.cut", sel("D2"), "edit.paste",
    f"file.saveAs path={P('e1a.xlsx')}",
    "sheet.add name=Khac", f"sheet.activate sheet={q(SH)}", sel("D2"), "edit.cut", "sheet.activate sheet=Khac", sel("C3"), "edit.paste",
    f"file.saveAs path={P('e1b.xlsx')}"])
a = Snap(P("e1a.xlsx")); b = Snap(P("e1b.xlsx"))
check("E1 moved formula keeps =B10*2 (not shifted like a copy)", N(a.f("D2")) == "B10*2" and a.v("D2") == 14, f"{a.f('D2')} {a.v('D2')}")
check("E1 moved to other sheet points at source sheet's B10", N(b.f("C3", "Khac")) == f"{SH.upper().replace(' ','')}!B10*2" and b.v("C3", "Khac") == 14, f"{b.f('C3','Khac')} {b.v('C3','Khac')}")

# ---------- E2: range references, names, hyperlink, comment thread, format ----------
res = run("E2 annotations and names follow the move", [
    cs("A1", "1"), cs("A2", "2"), cs("A3", "3"),
    cs("C1", "=SUM(A1:A2)"), cs("C2", "=SUM(A1:A3)"), cs("C3", "=$A$1+A2"),
    "formula.defineName name=Khoi definition==$A$1:$A$2", cs("C4", "=SUM(Khoi)"),
    sel("A1"), "insert.hyperlink url=https://vietcell.example", "review.newComment cell=A2 text=BinhLuan",
    sel("A1:A2"), "home.bold",
    sel("A1:A2"), "edit.cut", sel("F5"), "edit.paste", f"file.saveAs path={P('e2.xlsx')}",
    "history.undo", f"file.saveAs path={P('e2-undo.xlsx')}"])
s = Snap(P("e2.xlsx"))
check("E2 values moved F5:F6, A1:A2 empty", s.v("F5") == 1 and s.v("F6") == 2 and s.f("A1") is None and s.f("A2") is None, f"{s.v('F5')} {s.v('F6')} {s.f('A1')!r} {s.f('A2')!r}")
check("E2 SUM(A1:A2) -> SUM(F5:F6)", N(s.f("C1")) == "SUM(F5:F6)" and s.v("C1") == 3, f"{s.f('C1')} {s.v('C1')}")
note("E2 partial range SUM(A1:A3) after moving A1:A2", f"{s.f('C2')} = {s.v('C2')}")
check("E2 $A$1+A2 -> F5+F6 (absolute ref to moved cell also moves)", N(s.f("C3")) == "F5+F6" and s.v("C3") == 3, f"{s.f('C3')} {s.v('C3')}")
check("E2 defined name Khoi -> F5:F6", "Khoi" in s.names() and N(s.names()["Khoi"]).endswith("F5:F6") and s.v("C4") == 3, f"{s.names()} C4={s.v('C4')}")
check("E2 hyperlink moved to F5", s.link("F5") is not None and s.link("A1") is None, f"F5={s.link('F5')!r} A1={s.link('A1')!r}")
th = s.threaded()
check("E2 comment thread moved to F6", any("F6" in v for v in th.values()) and not any("A2" in v for v in th.values()), repr(th))
check("E2 bold moved to F5, cleared at A1", s.bold("F5") and not s.bold("A1"), f"F5={s.bold('F5')} A1={s.bold('A1')}")
u = Snap(P("e2-undo.xlsx"))
check("E2 undo restores names, link, thread, bold", "Khoi" in u.names() and N(u.names()["Khoi"]).endswith("A1:A2") and u.link("A1") is not None
      and any("A2" in v for v in u.threaded().values()) and u.bold("A1") and u.f("F5") is None,
      f"{u.names()} link={u.link('A1')!r} th={u.threaded()} bold={u.bold('A1')}")

# ---------- E3: overlapping source/destination ----------
res = run("E3 overlap", [
    cs("A1", "1"), cs("A2", "2"), cs("A3", "3"),
    cs("C1", "=SUM(A1:A3)"), cs("C2", "=A1"), cs("A4", "=A3*10"),
    sel("A1:A4"), "edit.cut", sel("A2"), "edit.paste", f"file.saveAs path={P('e3.xlsx')}",
    "history.undo", f"file.saveAs path={P('e3-undo.xlsx')}"])
s = Snap(P("e3.xlsx"))
check("E3 paste overlapping success", ok(R(res, 8)), json.dumps(R(res, 8), ensure_ascii=False))
check("E3 A1 empty, A2:A4 = 1,2,3, A5 = A4*10", s.f("A1") is None and [s.v(f"A{i}") for i in (2, 3, 4)] == [1, 2, 3] and N(s.f("A5")) == "A4*10" and s.v("A5") == 30,
      f"{s.f('A1')!r} {[s.v(f'A{i}') for i in range(2,6)]} A5={s.f('A5')}")
check("E3 SUM(A1:A3) -> SUM(A2:A4) = 6; =A1 -> =A2", N(s.f("C1")) == "SUM(A2:A4)" and s.v("C1") == 6 and N(s.f("C2")) == "A2", f"{s.f('C1')} {s.v('C1')} {s.f('C2')}")
u = Snap(P("e3-undo.xlsx"))
check("E3 undo restores", [u.v(f"A{i}") for i in (1, 2, 3)] == [1, 2, 3] and N(u.f("A4")) == "A3*10" and u.f("A5") is None and N(u.f("C1")) == "SUM(A1:A3)",
      f"{[u.v(f'A{i}') for i in range(1,6)]} {u.f('C1')}")

# ---------- E4: paste twice after one cut ----------
res = run("E4 paste twice", [
    cs("A1", "5"), cs("C1", "=A1*10"), sel("A1"), "edit.cut",
    sel("E5"), "edit.paste", sel("G1"), "edit.paste", f"file.saveAs path={P('e4.xlsx')}",
    "history.undo", f"file.saveAs path={P('e4-undo.xlsx')}"])
s = Snap(P("e4.xlsx"))
note("E4 second paste result", json.dumps(R(res, 7), ensure_ascii=False))
check("E4 second paste is a copy: E5 still 5, G1 = 5, C1 still E5*10", s.v("E5") == 5 and s.v("G1") == 5 and N(s.f("C1")) == "E5*10" and s.f("A1") is None,
      f"E5={s.v('E5')} G1={s.v('G1')} C1={s.f('C1')} A1={s.f('A1')!r}")
u = Snap(P("e4-undo.xlsx"))
check("E4 undo of second paste keeps the move", u.v("E5") == 5 and u.f("G1") is None and N(u.f("C1")) == "E5*10", f"E5={u.v('E5')} G1={u.f('G1')!r} C1={u.f('C1')}")

# ---------- E5: cut, then edit source before paste (PIC pending choice) ----------
res = run("E5 edit source between cut and paste", [
    cs("A1", "5"), cs("C1", "=A1*10"), sel("A1"), "edit.cut", cs("A1", "9"),
    sel("E5"), "edit.paste", f"file.saveAs path={P('e5.xlsx')}"])
s = Snap(P("e5.xlsx"))
note("E5 behaviour (PIC pending: proposal says paste moves CURRENT source content)",
     f"paste={json.dumps(R(res, 6), ensure_ascii=False)} A1={s.f('A1')!r} E5={s.v('E5')} C1={s.f('C1')} {s.v('C1')}")
check("E5 matches proposal choice (E5=9, A1 empty, C1=E5*10)", s.v("E5") == 9 and s.f("A1") is None and N(s.f("C1")) == "E5*10", f"E5={s.v('E5')} A1={s.f('A1')!r} C1={s.f('C1')}")

# ---------- E6: Paste Special after cut (PIC pending: refused) ----------
res = run("E6 paste special after cut", [
    cs("A1", "5"), cs("C1", "=A1*10"), sel("A1"), "edit.cut",
    f"file.saveAs path={P('e6a.xlsx')}", sel("E5"), "edit.pasteSpecial what=values",
    sel("E5"), "edit.paste", f"file.saveAs path={P('e6b.xlsx')}"])
a = Snap(P("e6a.xlsx")); b = Snap(P("e6b.xlsx"))
check("E6 pasteSpecial with cut block refused with message", not ok(R(res, 6)) and bool(R(res, 6).get("text")) and len(res) == 7, json.dumps(R(res, 6), ensure_ascii=False))
check("E6 state before pasteSpecial intact (cut changed nothing)", a.v("A1") == 5 and a.f("E5") is None and N(a.f("C1")) == "A1*10", f"A1={a.v('A1')} E5={a.f('E5')!r}")
note("E6 ordinary paste after refused pasteSpecial: not reachable, script stops at the refusal", f"{json.dumps(R(res, 8), ensure_ascii=False)} A1={b.f('A1')!r} E5={b.v('E5')} C1={b.f('C1')}")

# ---------- E7: protected sheets ----------
res = run("E7a protected source+dest (whole sheet locked)", [
    cs("A1", "5"), cs("C1", "=A1*10"), f"review.protectSheet sheet={q(SH)}",
    sel("A1"), "edit.cut", sel("E5"), "edit.paste", f"file.saveAs path={P('e7a.xlsx')}"])
s = Snap(P("e7a.xlsx"))
note("E7a cut on protected sheet", json.dumps(R(res, 4), ensure_ascii=False))
check("E7a paste refused on protected sheet", not (ok(R(res, 6)) and R(res, 6).get("outcome", "done") in ("done", "complete")) or s.v("A1") == 5, json.dumps(R(res, 6), ensure_ascii=False))
check("E7a nothing changed (A1=5, E5 empty, C1=A1*10)", s.v("A1") == 5 and s.f("E5") is None and N(s.f("C1")) == "A1*10", f"A1={s.v('A1')} E5={s.f('E5')!r} C1={s.f('C1')}")

res = run("E7b source sheet protected, destination sheet free", [
    cs("A1", "5"), "sheet.add name=Tu", f"sheet.activate sheet={q(SH)}", f"review.protectSheet sheet={q(SH)}",
    sel("A1"), "edit.cut", "sheet.activate sheet=Tu", sel("B2"), "edit.paste", f"file.saveAs path={P('e7b.xlsx')}",
    "history.undo", f"file.saveAs path={P('e7b-undo.xlsx')}"])
s = Snap(P("e7b.xlsx"))
note("E7b results", f"cut={json.dumps(R(res, 5), ensure_ascii=False)} paste={json.dumps(R(res, 8), ensure_ascii=False)}")
check("E7b source locked cell not cleared without a non-plain-success report",
      (s.v("A1", SH) == 5) or not ok(R(res, 8)) or R(res, 8).get("partial"), f"A1={s.v('A1', SH)} TuB2={s.v('B2','Tu')}")
check("E7b no data loss: value exists somewhere (A1 or Tu!B2)", s.v("A1", SH) == 5 or s.v("B2", "Tu") == 5, f"A1={s.v('A1', SH)} TuB2={s.v('B2','Tu')}")
note("E7b final state", f"A1={s.v('A1', SH)} Tu!B2={s.v('B2','Tu')}")

res = run("E7c destination sheet protected, source free", [
    cs("A1", "5"), "sheet.add name=Tu", f"review.protectSheet sheet=Tu", f"sheet.activate sheet={q(SH)}",
    sel("A1"), "edit.cut", "sheet.activate sheet=Tu", sel("B2"), "edit.paste", f"file.saveAs path={P('e7c.xlsx')}"])
s = Snap(P("e7c.xlsx"))
check("E7c paste onto protected destination refused (not plain success)", not ok(R(res, 8)) or R(res, 8).get("partial"), json.dumps(R(res, 8), ensure_ascii=False))
check("E7c source kept, destination unchanged", s.v("A1", SH) == 5 and s.f("B2", "Tu") is None, f"A1={s.v('A1', SH)} TuB2={s.f('B2','Tu')!r}")


# ---------- E7d-f: same protected sheet, per-cell lock flags ----------
for tag, a_locked, e_locked in (("E7d", "false", "true"), ("E7e", "true", "false"), ("E7f", "false", "false")):
    res = run(f"{tag} protected sheet: A1 locked={a_locked}, E5 locked={e_locked}", [
        cs("A1", "5"), cs("C1", "=A1*10"), f"review.lockCell range=A1 locked={a_locked}", f"review.lockCell range=E5 locked={e_locked}",
        f"review.protectSheet sheet={q(SH)}", sel("A1"), "edit.cut", sel("E5"), "edit.paste", f"file.saveAs path={P(tag+'.xlsx')}",
        "history.undo", f"file.saveAs path={P(tag+'-undo.xlsx')}"])
    s = Snap(P(tag + ".xlsx")); u = Snap(P(tag + "-undo.xlsx"))
    pr = R(res, 8) if len(res) > 8 else {}
    moved = s.f("A1") is None and s.v("E5") == 5
    untouched = s.v("A1") == 5 and s.f("E5") is None
    note(f"{tag} cut / paste results", f"cut={json.dumps(R(res, 6), ensure_ascii=False)} paste={json.dumps(pr, ensure_ascii=False)} A1={s.f('A1')!r} E5={s.v('E5')!r} C1={s.f('C1')}")
    if a_locked == "false" and e_locked == "false":
        check(f"{tag} both cells unlocked: move succeeds", ok(pr) and moved and N(s.f("C1")) == "E5*10", f"A1={s.f('A1')!r} E5={s.v('E5')} C1={s.f('C1')}")
    else:
        check(f"{tag} locked source or destination: paste not reported as plain success", not (pr.get("status") == "done"), json.dumps(pr, ensure_ascii=False))
        check(f"{tag} no data loss and no half move (either untouched or fully moved)", untouched or (moved and N(s.f("C1")) == "E5*10"), f"A1={s.f('A1')!r}/{s.v('A1')!r} E5={s.v('E5')!r} C1={s.f('C1')}")
        check(f"{tag} locked cell content not changed", (a_locked == "true" and s.v("A1") == 5) or (e_locked == "true" and s.f("E5") is None), f"A1={s.v('A1')!r} E5={s.f('E5')!r}")

# ---------- E8: spills ----------
res = run("E8 spill anchor moved", [
    cs("A1", "=SEQUENCE(3)"), cs("D1", "=SUM(A1#)"), cs("D2", "=A2"),
    sel("A1"), "edit.cut", sel("C5"), "edit.paste", f"file.saveAs path={P('e8.xlsx')}", f"file.exportCsv path={P('e8.csv')}"])
s = Snap(P("e8.xlsx"))
check("E8 spill anchor paste success", ok(R(res, 6)), json.dumps(R(res, 6), ensure_ascii=False))
check("E8 C5 holds SEQUENCE(3), spills to C5:C7, A1 empty", N(s.f("C5")) == "SEQUENCE(3)" and [s.v(f"C{i}") for i in (5, 6, 7)] == [1, 2, 3] and s.f("A1") is None,
      f"C5={s.f('C5')} vals={[s.v(f'C{i}') for i in (5,6,7)]} A1={s.f('A1')!r}")
check("E8 D1 SUM(A1#) -> SUM(C5#) = 6", N(s.f("D1")) in ("SUM(C5#)", "SUM(ANCHORARRAY(C5))", "SUM(_XLFN.ANCHORARRAY(C5))") and s.v("D1") == 6, f"{s.f('D1')} {s.v('D1')}")
note("E8 =A2 (pointed into the old spill) after move", f"{s.f('D2')} = {s.v('D2')}")
res = run("E8b cut a spill child cell", [
    cs("A1", "=SEQUENCE(3)"), sel("A2"), "edit.cut", sel("C5"), "edit.paste", f"file.saveAs path={P('e8b.xlsx')}"])
s = Snap(P("e8b.xlsx"))
note("E8b cut spill child result", f"cut={json.dumps(R(res, 2), ensure_ascii=False)} paste={json.dumps(R(res, 4), ensure_ascii=False)} A1={s.f('A1')} C5={s.f('C5')!r}/{s.v('C5')} A2={s.v('A2')}")

# ---------- E9: references to overwritten destination cells (spec silent) ----------
res = run("E9 refs to overwritten destination", [
    cs("A1", "5"), cs("E5", "100"), cs("H1", "=E5"),
    sel("A1"), "edit.cut", sel("E5"), "edit.paste", f"file.saveAs path={P('e9.xlsx')}"])
s = Snap(P("e9.xlsx"))
note("E9 formula that pointed at the overwritten destination", f"H1={s.f('H1')} = {s.v('H1')} (Excel: #REF!)")

# ---------- E10: cut adds no undo step / copy cancels cut / cut cross-sheet references ----------
res = run("E10 undo after cut undoes the previous edit", [
    cs("A1", "5"), cs("C1", "=A1*10"), sel("A1"), "edit.cut", "history.undo", f"file.saveAs path={P('e10.xlsx')}"])
s = Snap(P("e10.xlsx"))
check("E10 cut creates no undo step (undo clears C1, A1 stays 5)", s.f("C1") is None and s.v("A1") == 5, f"C1={s.f('C1')!r} A1={s.v('A1')}")
res = run("E10b copy cancels cut", [
    cs("A1", "5"), cs("B3", "8"), sel("A1"), "edit.cut", sel("B3"), "edit.copy", sel("E5"), "edit.paste",
    f"file.saveAs path={P('e10b.xlsx')}"])
s = Snap(P("e10b.xlsx"))
check("E10b after copying another block, paste copies B3 and A1 untouched", s.v("A1") == 5 and s.v("E5") == 8 and s.v("B3") == 8, f"A1={s.v('A1')} E5={s.v('E5')} B3={s.v('B3')}")
res = run("E10c references from another sheet follow", [
    cs("A1", "5"), "sheet.add name=Bao", cs("A1", "='Trang 1'!A1*2"),
    f"sheet.activate sheet={q(SH)}", sel("A1"), "edit.cut", sel("E5"), "edit.paste", f"file.saveAs path={P('e10c.xlsx')}"])
s = Snap(P("e10c.xlsx"))
check("E10c Bao!A1 ref -> source sheet E5", N(s.f("A1", "Bao")) == f"{SH.upper().replace(' ','')}!E5*2" and s.v("A1", "Bao") == 10, f"{s.f('A1','Bao')} {s.v('A1','Bao')}")
res = run("E10d escape/cancel command (if any)", [
    cs("A1", "5"), sel("A1"), "edit.cut", "edit.cancelCut", "selection.set cell=E5 range=E5", "edit.paste", f"file.saveAs path={P('e10d.xlsx')}"])
note("E10d cancel command probe", json.dumps(R(res, 3) if len(res) > 3 else None, ensure_ascii=False))
# ---------- N: defined-name variants ----------
for tag, cut, dest, definition, sel_for_name, expect in (
        ("N1", "A1", "E5", "=$A$1", None, "E5"),
        ("N2", "A1:A2", "E5", "=$A$1:$A$2", None, "E5:E6"),
        ("N3", "A1:A2", "E5", "", "A1:A2", "E5:E6"),
        ("N4", "A1", "E5", "", "A1", "E5"),
        ("N5", "A1:A2", "E5", "=$A$1", None, "E5")):
    res = run(f"{tag} name {definition or 'from selection ' + sel_for_name} then cut {cut} -> {dest}", [
        cs("A1", "1"), cs("A2", "2"), *([sel(sel_for_name)] if sel_for_name else []),
        f"formula.defineName name=Ten definition={q(definition)}", cs("C1", "=SUM(Ten)"),
        sel(cut), "edit.cut", sel(dest), "edit.paste", f"file.saveAs path={P(tag + '.xlsx')}",
        "history.undo", f"file.saveAs path={P(tag + '-undo.xlsx')}"])
    s = Snap(P(tag + ".xlsx")); u = Snap(P(tag + "-undo.xlsx"))
    nm = s.names().get("Ten")
    check(f"{tag} defined name follows the move to {expect}", nm is not None and N(nm).endswith(expect), f"Ten={nm!r} C1={s.f('C1')} = {s.v('C1')!r}; after undo Ten={u.names().get('Ten')!r}")

# ---------- E7g/h: protected sheet, unlocked cells, with/without dependants ----------
for tag, dep, dep_locked in (("E7g", False, None), ("E7h", True, "false"), ("E7i", True, "true")):
    lines = [cs("A1", "5")] + ([cs("C1", "=A1*10"), f"review.lockCell range=C1 locked={dep_locked}"] if dep else []) + [
        "review.lockCell range=A1 locked=false", "review.lockCell range=E5 locked=false", f"review.protectSheet sheet={q(SH)}",
        sel("A1"), "edit.cut", sel("E5"), "edit.paste", f"file.saveAs path={P(tag + '.xlsx')}"]
    res = run(f"{tag} protected sheet, unlocked A1 and E5, dependant={dep} locked={dep_locked}", lines)
    s = Snap(P(tag + ".xlsx"))
    check(f"{tag} unlocked-to-unlocked move on protected sheet (dependant={dep}, locked={dep_locked}) succeeds", s.f("A1") is None and s.v("E5") == 5,
          f"last={json.dumps(res[-1], ensure_ascii=False)[:220]} A1={s.f('A1')!r} E5={s.v('E5')!r} C1={s.f('C1')!r}")

summary()
