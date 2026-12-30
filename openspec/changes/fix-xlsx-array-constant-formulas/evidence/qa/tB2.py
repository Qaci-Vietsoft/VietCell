"""Extra: foreign files whose formulas start/end with array constants survive open + save."""
import sys, re, html, zipfile
from qalib import *
import openpyxl
from openpyxl.worksheet.formula import ArrayFormula
setup(sys.argv[1], sys.argv[2])
def fx(path):
    x = zipfile.ZipFile(path).read("xl/worksheets/sheet1.xml").decode("utf-8")
    return {m.group(1): (m.group(2).strip(), html.unescape(m.group(3))) for m in re.finditer(r'<c r="([A-Z]+\d+)"[^>]*>\s*<f([^>]*)>(.*?)</f>', x, re.S)}
wb = openpyxl.Workbook(); ws = wb.active
ws["A1"] = "=SUM({1,2,3})"
ws["A2"] = ArrayFormula("A2:C2", "={1,2,3}")
ws["A3"] = ArrayFormula("A3", "={7}")
ws["A4"] = '="{"&"}"'
wb.save(OUT / "foreign-in.xlsx")
note("B6 foreign input", repr(fx(P("foreign-in.xlsx"))))
res = run("B6 foreign array-constant formulas open+save", [f"file.open path={P('foreign-in.xlsx')}", "formula.recalculate", cs("D10", "1"),
          f"file.saveAs path={P('foreign-out.xlsx')} allowConversion=true", f"file.exportCsv path={P('foreign.csv')} delimiter=comma"])
for r in res:
    if not ok(r): note("B6 step not success", json.dumps(r, ensure_ascii=False))
o = fx(P("foreign-out.xlsx")) if Path(P("foreign-out.xlsx")).exists() else {}
check("B6 A1 SUM({1,2,3}) kept", o.get("A1", ("", ""))[1] == "SUM({1,2,3})", repr(o.get("A1")))
check("B6 A2 {1,2,3} array kept with braces", o.get("A2", ("", ""))[1] == "{1,2,3}" and 'ref="A2:C2"' in o.get("A2", ("", ""))[0], repr(o.get("A2")))
check("B6 A3 {7} kept with braces", o.get("A3", ("", ""))[1] == "{7}", repr(o.get("A3")))
check("B6 A4 string braces kept", o.get("A4", ("", ""))[1] == '"{"&"}"', repr(o.get("A4")))
if (OUT / "foreign.csv").exists(): note("B6 CSV", (OUT / "foreign.csv").read_text(encoding="utf-8-sig").replace("\n", " | "))
summary()
