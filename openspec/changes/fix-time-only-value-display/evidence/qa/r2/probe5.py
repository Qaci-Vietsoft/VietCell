# QA vòng 2: ký tự thoát "\" trong mã định dạng, gõ qua home.numberFormat và nhập từ XLSX (openpyxl).
# Chạy: python -I -X utf8 probe5.py <exe> <workdir> <outdir>
import sys, os, json, csv
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from harness import Cli


def q(s):
    # CLI không bỏ thoát "\\" trong chuỗi ngoặc kép, chỉ "\"": giữ nguyên dấu "\".
    return '"' + s.replace('"', '\\"') + '"'
import openpyxl
EXE, WORK, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
cli = Cli(EXE, WORK)
CASES = [(46070.0038194444, 'dd\\/mm\\/yyyy'), (0.0038194444, 'hh\\:mm'), (0.0038194444, 'mm\\:ss'),
         (1500000, '#,##0\\ "₫"'), (1500000, '#,##0\\ ₫'), (0.5, 'h:mm:ss\\ AM/PM'), (46070, 'd\\-m\\-yyyy'),
         (1234.5, '0.0\\x')]
wb = openpyxl.Workbook(); ws = wb.active
for i, (v, code) in enumerate(CASES, start=1):
    c = ws.cell(row=i, column=1, value=v); c.number_format = code
    ws.cell(row=i, column=2, value=code)
wb.save(os.path.join(WORK, "esc.xlsx"))
res, err, rc = cli.run(["file.open path=esc.xlsx", "data.setLocale locale=vi-VN", "file.exportCsv path=esc-xlsx.csv"])
json.dump(res, open(os.path.join(OUT, "esc-xlsx.out.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=1)
lines = ["file.new", "data.setLocale locale=vi-VN"]
for i, (v, code) in enumerate(CASES, start=1):
    lines += [f"cell.set cell=A{i} text={q(str(v).replace('.', ','))}", f"selection.set cell=A{i}", f"home.numberFormat code={q(code)}"]
lines.append("file.exportCsv path=esc-cmd.csv")
res2, err, rc = cli.run(lines)
open(os.path.join(OUT, "esc-cmd.script.txt"), "w", encoding="utf-8").write("\n".join(lines) + "\n")
json.dump(res2, open(os.path.join(OUT, "esc-cmd.out.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=1)
def rd(n):
    p = os.path.join(WORK, n)
    return [r for r in csv.reader(open(p, encoding="utf-8-sig", newline=""), delimiter=";")] if os.path.exists(p) else []
a, b = rd("esc-xlsx.csv"), rd("esc-cmd.csv")
with open(os.path.join(OUT, "escape-table.md"), "w", encoding="utf-8") as f:
    f.write("| Giá trị | Mã | Mở từ XLSX | Áp bằng home.numberFormat |\n|---|---|---|---|\n")
    for i, (v, code) in enumerate(CASES):
        f.write(f"| {v} | `{code}` | `{a[i][0] if i < len(a) else '?'}` | `{b[i][0] if i < len(b) else '?'}` |\n")
print(open(os.path.join(OUT, "escape-table.md"), encoding="utf-8").read())
print(len(res), len(res2), [r.get("status") for r in res2][-3:])
