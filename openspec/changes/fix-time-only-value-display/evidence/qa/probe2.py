# QA hộp đen RT-X-03, đợt 2: hệ ngày 1904 (tệp XLSX tạo bằng openpyxl), giây lẻ, tên thứ/tháng ở ngày 0,
# mã thời gian trôi qua, TEXT/WEEKDAY. Chạy: python -I -X utf8 probe2.py <exe> <workdir> <outdir>
import sys, os, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from harness import Cli, q
import openpyxl
from openpyxl.utils.datetime import CALENDAR_MAC_1904

EXE, WORK, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
cli = Cli(EXE, WORK)


def run(name, lines):
    res, err, rc = cli.run(lines)
    with open(os.path.join(OUT, f"{name}.script.txt"), "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")
    with open(os.path.join(OUT, f"{name}.out.jsonl"), "w", encoding="utf-8") as f:
        for r in res:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
        f.write(f"# rc={rc} stderr={err.strip()[:500]}\n")
    bad = [(lines[i], r) for i, r in enumerate(res) if not str(r.get("status", "")).startswith("done")]
    print(f"[{name}] {len(res)}/{len(lines)}", "; ".join(f"{l[:60]} -> {json.dumps(r, ensure_ascii=False)[:200]}" for l, r in bad))
    return res


# 1) Hệ 1904
CODES = ["dd/mm/yyyy", "hh:mm", "dd/mm/yyyy hh:mm", "dddd", "h:mm AM/PM"]
VALS = [0, 0.25, 0.5, 1, 1.5, -0.5]
for epoch, tag in ((CALENDAR_MAC_1904, "1904"), (None, "1900")):
    wb = openpyxl.Workbook()
    if epoch:
        wb.epoch = epoch
    ws = wb.active
    for c, code in enumerate(CODES, start=1):
        for r, v in enumerate(VALS, start=1):
            cell = ws.cell(row=r, column=c, value=v)
            cell.number_format = code
    path = os.path.join(WORK, f"epoch-{tag}.xlsx")
    wb.save(path)
    run(f"epoch-{tag}", [f"file.open path=epoch-{tag}.xlsx", "data.setLocale locale=vi-VN",
                         f"file.exportCsv path=epoch-{tag}.csv",
                         f"file.saveAs path=epoch-{tag}-resave.xlsx",
                         f"file.open path=epoch-{tag}-resave.xlsx",
                         f"file.exportCsv path=epoch-{tag}-resave.csv"])

# 2) Mã bổ sung trên ngày 0 và đối chứng >= 1
VALUES = ["0", "0,5", "0,5000058", "1", "1,5", "1,5000058", "7"]
CODES2 = ["yyyy", "mmmm", "mmm", "d", "ddd", "hh:mm:ss.0", "hh:mm:ss.000", "[mm]:ss", "[ss]", "hh:mm;@",
          "h:mm:ss AM/PM", "dd/mm/yy h:mm", "mm:ss.0", "m/d/yyyy h:mm"]
for c, code in enumerate(CODES2):
    lines = ["file.new", "data.setLocale locale=vi-VN"]
    for r, v in enumerate(VALUES):
        lines.append(f"cell.set cell=A{r+1} text={q(v)}")
    lines += [f"selection.set cell=A1 range=A1:A{len(VALUES)}", f"home.numberFormat code={q(code)}",
              f"file.exportCsv path=x-{c:02d}.csv"]
    run(f"x-{c:02d}", lines)

# 3) Công thức về thứ/ngày 0 so với >= 1
F = ['=TEXT(0;"dddd")', '=TEXT(1;"dddd")', '=TEXT(7;"dddd")', '=TEXT(46070;"dddd")', "=WEEKDAY(0)",
     "=WEEKDAY(1)", "=WEEKDAY(7)", '=TEXT(0,5;"h:mm AM/PM")', '=TEXT(0;"dd/mm/yyyy hh:mm")', "=SECOND(0,0000116)",
     "=TIMEVALUE(\"12:30\")", "=TIME(25;0;0)"]
lines = ["file.new", "data.setLocale locale=vi-VN"]
for i, f in enumerate(F):
    lines.append(f"cell.set cell=A{i+1} text={q(f)}")
lines += ["selection.set cell=A11 range=A11:A12", "home.numberFormat code=hh:mm", "file.exportCsv path=formulas2-vi.csv"]
run("formulas2-vi", lines)
print("done")
