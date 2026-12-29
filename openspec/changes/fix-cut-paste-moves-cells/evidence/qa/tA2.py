"""Follow-up probes for change A: name qualification and named-range scope."""
import sys
from qalib import *
setup(sys.argv[1], sys.argv[2])
N = norm
def sel(r): return f"selection.set cell={r.split(':')[0]} range={r}"
for tag, definition, extra in (("N6", "='Trang 1'!$A$1", []), ("N7", "=$A$1", []), ("N8", "=Trang1!$A$1", ["sheet.rename name=Trang1"]),
                               ("N9", "=$A$1+0", [])):
    res = run(f"{tag} name definition {definition}", [*extra, cs("A1", "1"), f"formula.defineName name=Ten definition={q(definition)}", cs("C1", "=SUM(Ten)"),
        f"file.saveAs path={P(tag + '-before.xlsx')}", sel("A1"), "edit.cut", sel("E5"), "edit.paste", f"file.saveAs path={P(tag + '.xlsx')}"])
    b = Snap(P(tag + "-before.xlsx")); s = Snap(P(tag + ".xlsx"))
    check(f"{tag} name {definition} follows A1->E5", N(s.names().get("Ten") or "").replace("TRANG1!", "").endswith("E5") or "E5" in N(s.names().get("Ten") or ""),
          f"before Ten={b.names().get('Ten')!r} C1={b.v('C1')!r}; after Ten={s.names().get('Ten')!r} C1={s.v('C1')!r}")
summary()
