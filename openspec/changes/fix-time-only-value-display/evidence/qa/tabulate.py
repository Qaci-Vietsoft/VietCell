# Lập bảng kết quả ma trận từ các CSV xuất (một CSV cho mỗi mã định dạng).
import sys, os, csv
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import importlib.util
P = sys.argv[1]
VALUES = ["0", "0,0000116", "0,25", "0,5", "0,999988", "0,99999999", "-0,5", "1", "1,0000116", "1,25",
          "1,5", "1,999988", "1,99999999", "7", "46070,5", "2958465,5", "2958466", "60"]
CODES = ["hh:mm", "h:mm", "hh:mm:ss", "[h]:mm", "mm:ss", "h:mm AM/PM", "dd/mm/yyyy",
         "dd/mm/yyyy hh:mm", "dddd", "d/m", "General", "dd/mm/yyyy hh:mm:ss", "[h]:mm:ss", "hh:mm:ss.000"]
for tag in sys.argv[2:]:
    print(f"\n### {tag}\n")
    cols = []
    for c in range(len(CODES)):
        f = os.path.join(P, f"m-{tag}-{c:02d}.csv")
        rows = list(csv.reader(open(f, encoding="utf-8-sig", newline=""), delimiter=";")) if os.path.exists(f) else []
        cols.append([r[0] if r else "" for r in rows] + [""] * 30)
    print("| Giá trị | " + " | ".join(f"`{c}`" for c in CODES) + " |")
    print("|---" * (len(CODES) + 1) + "|")
    for i, v in enumerate(VALUES):
        cells = [("`" + cols[c][i] + "`") if cols[c][i] != "" else "**(trống)**" for c in range(len(CODES))]
        print(f"| {v} | " + " | ".join(cells) + " |")
