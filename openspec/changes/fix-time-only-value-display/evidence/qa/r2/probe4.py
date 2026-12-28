# QA vòng 2 RT-X-03: phút/tháng khi giữa m và h/s có chữ trong ngoặc kép hoặc ký tự thoát.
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
CODES = ['h"h"mm', 'hh\\:mm', 'mm\\:ss', 'mm" phút "ss" giây"', 'h "giờ" mm "phút"', '[h]"h"mm', 'mm"m"ss"s"', 'h:mm\\:ss', 'hh\\hmm', 'dd\\/mm\\/yyyy', 'mm""ss', 'm\\ ss', 'mm_ss', 'mm-ss']

rows = []
for c, code in enumerate(CODES):
    lines = ["file.new", "data.setLocale locale=vi-VN"]
    for r, v in enumerate(VALUES):
        lines.append(f"cell.set cell=A{r+1} text={q(v)}")
    lines += [f"selection.set cell=A1 range=A1:A{len(VALUES)}", f"home.numberFormat code={q(code)}",
              f"file.exportCsv path=lit-{c:02d}.csv"]
    res, err, rc = cli.run(lines)
    name = f"lit-{c:02d}"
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

with open(os.path.join(OUT, "literal-table.md"), "w", encoding="utf-8") as f:
    f.write("| Mã | " + " | ".join(f"`{v}`" for v in VALUES) + " |\n")
    f.write("|---" * (len(VALUES) + 1) + "|\n")
    for code, vals in rows:
        vals = (vals + [""] * len(VALUES))[:len(VALUES)]
        f.write(f"| `{code}` | " + " | ".join(f"`{v}`" if v else "**(trống)**" for v in vals) + " |\n")
print(open(os.path.join(OUT, "literal-table.md"), encoding="utf-8").read())
