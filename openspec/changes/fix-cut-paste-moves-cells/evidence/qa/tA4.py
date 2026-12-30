import sys
from qalib import *
setup(sys.argv[1], sys.argv[2])
N = norm
def sel(r): return f"selection.set cell={r.split(':')[0]} range={r}"
res = run("X7 cut A2, delete row 1, paste E5", [cs("A1", "1"), cs("A2", "2"), cs("A3", "3"), cs("C1", "=A2*10"), cs("C2", "=A3*10"), sel("A2"), "edit.cut",
          "row.delete at=1", sel("E5"), "edit.paste", f"file.saveAs path={P('x7.xlsx')}"])
s = Snap(P("x7.xlsx"))
note("X7 state", f"paste={json.dumps(R(res, 9), ensure_ascii=False)[:150]} A1={s.v('A1')!r} A2={s.v('A2')!r} E5={s.v('E5')!r} B1(C1)={s.f('B1')!r} C1={s.f('C1')!r}={s.v('C1')!r} C2={s.f('C2')!r}={s.v('C2')!r}")
res = run("X8 copy of merged block (control)", [cs("A1", "5"), sel("A1:B1"), "home.mergeCells", sel("A1:B1"), "edit.copy", sel("D5"), "edit.paste", f"file.saveAs path={P('x8.xlsx')}"])
s = Snap(P("x8.xlsx"))
note("X8 copy merged", f"merged={[str(m) for m in s.ws().merged_cells.ranges] if not s.missing else None}")
summary()
