"""Robustness probes for change A."""
import sys, time
from qalib import *
setup(sys.argv[1], sys.argv[2])
N = norm
def sel(r): return f"selection.set cell={r.split(':')[0]} range={r}"
res = run("X1 cut on a sheet that is deleted before paste", [cs("A1", "5"), "sheet.add name=S2", cs("A1", "7"), sel("A1"), "edit.cut",
          "sheet.activate sheet=\"Trang 1\"", "sheet.delete sheet=S2", sel("E5"), "edit.paste", f"file.saveAs path={P('x1.xlsx')}"])
note("X1 delete-sheet then paste", " | ".join(json.dumps(r, ensure_ascii=False)[:160] for r in res[5:]))
s = Snap(P("x1.xlsx")); note("X1 state", f"sheets={s.wf.sheetnames if not s.missing else None} A1={s.v('A1')!r} E5={s.v('E5')!r}")
res = run("X2 cut then insert a row above the source, then paste", [cs("A1", "5"), cs("C1", "=A1*10"), sel("A1"), "edit.cut", "row.insert at=1",
          sel("E5"), "edit.paste", f"file.saveAs path={P('x2.xlsx')}"])
s = Snap(P("x2.xlsx"))
note("X2 results", " | ".join(json.dumps(r, ensure_ascii=False)[:160] for r in res[4:]))
check("X2 no data loss after structural edit between cut and paste (5 exists somewhere, C formula consistent)",
      5 in [s.v(c) for c in ("A1", "A2", "E5", "E6")], f"A1={s.v('A1')!r} A2={s.v('A2')!r} E5={s.v('E5')!r} E6={s.v('E6')!r} C2={s.f('C2')!r}={s.v('C2')!r}")
res = run("X3 diagonal overlap A1:B2 -> B2", [cs("A1", "1"), cs("B1", "2"), cs("A2", "3"), cs("B2", "4"), cs("D1", "=SUM(A1:B2)"), cs("D2", "=B2"),
          sel("A1:B2"), "edit.cut", sel("B2"), "edit.paste", f"file.saveAs path={P('x3.xlsx')}"])
s = Snap(P("x3.xlsx"))
check("X3 B2:C3 = 1,2/3,4 and A1,B1,A2 empty, D1=SUM(B2:C3)=10, D2 -> C3",
      [s.v("B2"), s.v("C2"), s.v("B3"), s.v("C3")] == [1, 2, 3, 4] and s.f("A1") is None and s.f("B1") is None and s.f("A2") is None
      and N(s.f("D1")) == "SUM(B2:C3)" and s.v("D1") == 10 and N(s.f("D2")) == "C3",
      f"{[s.v('B2'), s.v('C2'), s.v('B3'), s.v('C3')]} A1={s.f('A1')!r} B1={s.f('B1')!r} A2={s.f('A2')!r} D1={s.f('D1')}={s.v('D1')} D2={s.f('D2')}")
res = run("X4 save between cut and paste", [cs("A1", "5"), cs("C1", "=A1*10"), sel("A1"), "edit.cut", f"file.saveAs path={P('x4a.xlsx')}",
          sel("E5"), "edit.paste", f"file.saveAs path={P('x4b.xlsx')}"])
a = Snap(P("x4a.xlsx")); b = Snap(P("x4b.xlsx"))
check("X4 saved file between cut and paste keeps source", a.v("A1") == 5 and a.v("C1") == 50, f"A1={a.v('A1')!r} C1={a.v('C1')!r}")
note("X4 paste after save", f"A1={b.f('A1')!r} E5={b.v('E5')!r} C1={b.f('C1')!r}")
res = run("X5 merged block moves", [cs("A1", "5"), sel("A1:B1"), "home.mergeCells", sel("A1:B1"), "edit.cut", sel("D5"), "edit.paste", f"file.saveAs path={P('x5.xlsx')}",
          "history.undo", f"file.saveAs path={P('x5u.xlsx')}"])
s = Snap(P("x5.xlsx")); u = Snap(P("x5u.xlsx"))
mr = [str(m) for m in s.ws().merged_cells.ranges] if not s.missing else None
mu = [str(m) for m in u.ws().merged_cells.ranges] if not u.missing else None
check("X5 merge moves to D5:E5 and A1:B1 unmerged; undo restores", mr == ["D5:E5"] and s.v("D5") == 5 and mu == ["A1:B1"], f"after={mr} D5={s.v('D5')!r} undo={mu}")
t = time.time()
res = run("X6 cut whole column A (with 3 values) -> C", [cs("A1", "1"), cs("A1000", "2"), cs("A1048576", "3"), cs("B1", "=SUM(A:A)"),
          "selection.set cell=A1 range=A:A", "edit.cut", "selection.set cell=C1 range=C:C", "edit.paste", f"file.saveAs path={P('x6.xlsx')}"])
el = time.time() - t
s = Snap(P("x6.xlsx"))
note("X6 timing and results", f"{el:.1f}s " + " | ".join(json.dumps(r, ensure_ascii=False)[:160] for r in res[5:]))
check("X6 whole column moves and SUM(A:A)->SUM(C:C)", s.v("C1") == 1 and s.v("C1000") == 2 and s.f("A1") is None and N(s.f("B1")) == "SUM(C:C)" and s.v("B1") == 6,
      f"C1={s.v('C1')!r} C1000={s.v('C1000')!r} A1={s.f('A1')!r} B1={s.f('B1')!r}={s.v('B1')!r}")
summary()
