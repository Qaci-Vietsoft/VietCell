# QA vòng 2 RT-X-03: phân biệt phút/tháng cho mẫu m/mm theo vị trí.
# Chạy: python -I -X utf8 probe3.py <vietcell-cli.exe> <thư mục làm việc> <thư mục ra>
import sys, os, json, csv
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from harness import Cli


def q(s):
    # CLI không bỏ thoát "\\" trong chuỗi ngoặc kép, chỉ "\"": giữ nguyên dấu "\".
    return '"' + s.replace('"', '\\"') + '"'

EXE, WORK, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
os.makedirs(OUT, exist_ok=True)
cli = Cli(EXE, WORK)

VALUES = ["0:05:30", "46070,0038194444", "46070,5", "1,0038194444", "0", "0,5"]
CODES = ["mm:ss", "m:ss", "mm:ss.0", "[mm]:ss", "mm ss", "mm.ss", "mm", "m", "dd/mm/yyyy", "mm/dd/yyyy",
         "dd/mm hh:mm", "yyyy-mm", "mmm", "mmmm", 'mm"x"ss', "h:mm", "dd/mm/yyyy hh:mm:ss", "mmss",
         "dd/mm/yyyy mm:ss", "mm:ss dd/mm/yyyy", "yyyy-mm-dd hh:mm:ss", "mm:ss AM/PM", "h:mm:ss",
         "ss:mm", "mm/ss", "[h]:mm:ss", "mm\\:ss", "hh mm", "mm-yyyy"]

rows = []
for c, code in enumerate(CODES):
    lines = ["file.new", "data.setLocale locale=vi-VN"]
    for r, v in enumerate(VALUES):
        lines.append(f"cell.set cell=A{r+1} text={q(v)}")
    lines += [f"selection.set cell=A1 range=A1:A{len(VALUES)}", f"home.numberFormat code={q(code)}",
              f"file.exportCsv path=mm-{c:02d}.csv"]
    res, err, rc = cli.run(lines)
    name = f"mm-{c:02d}"
    with open(os.path.join(OUT, f"{name}.script.txt"), "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")
    with open(os.path.join(OUT, f"{name}.out.jsonl"), "w", encoding="utf-8") as f:
        for r in res:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
        f.write(f"# rc={rc}\n")
    p = os.path.join(WORK, f"{name}.csv")
    if len(res) == len(lines) and os.path.exists(p):
        vals = [r[0] if r else "" for r in csv.reader(open(p, encoding="utf-8-sig", newline=""), delimiter=";")]
        os.replace(p, os.path.join(OUT, f"{name}.csv"))
    else:
        last = res[-1] if res else {}
        vals = ["(lỗi: " + json.dumps(last, ensure_ascii=False)[:120] + ")"]
    rows.append((code, vals))

with open(os.path.join(OUT, "minute-month-table.md"), "w", encoding="utf-8") as f:
    f.write("| Mã | " + " | ".join(f"`{v}`" for v in VALUES) + " |\n")
    f.write("|---" * (len(VALUES) + 1) + "|\n")
    for code, vals in rows:
        vals = (vals + [""] * len(VALUES))[:len(VALUES)]
        f.write(f"| `{code}` | " + " | ".join(f"`{v}`" if v else "**(trống)**" for v in vals) + " |\n")
print(open(os.path.join(OUT, "minute-month-table.md"), encoding="utf-8").read())
