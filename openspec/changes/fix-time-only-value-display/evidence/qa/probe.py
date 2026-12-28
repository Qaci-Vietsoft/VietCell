# QA hộp đen RT-X-03: ma trận giá trị x mã định dạng, giờ gõ tay, công thức, xuất CSV/XLSX/PDF, 1904.
# Chạy: python -I probe.py <vietcell-cli.exe> <thư mục làm việc> <thư mục evidence/qa>
import sys, os, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from harness import Cli, q

EXE, WORK, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
cli = Cli(EXE, WORK)
log = []


def col(i):
    return "ABCDEFGHIJKLMNOPQRSTUVWXYZ"[i]


def run(name, lines):
    res, err, rc = cli.run(lines)
    ok = len(res) == len(lines) and all(r.get("status") in ("done", "partial", None) or "RAW" in r for r in res)
    bad = [(lines[i], r) for i, r in enumerate(res) if r.get("status") not in ("done", "done-with-text")]
    log.append({"name": name, "script": lines, "results": res, "stderr": err, "rc": rc})
    with open(os.path.join(OUT, f"{name}.script.txt"), "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")
    with open(os.path.join(OUT, f"{name}.out.jsonl"), "w", encoding="utf-8") as f:
        for r in res:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
        f.write(f"# rc={rc} stderr={err.strip()[:500]}\n")
    if len(res) < len(lines) or bad:
        print(f"[{name}] rc={rc} results={len(res)}/{len(lines)}")
        for l, r in bad[:10]:
            print("   ", l[:80], "->", json.dumps(r, ensure_ascii=False)[:300])
    return res


VALUES = ["0", "0,0000116", "0,25", "0,5", "0,999988", "0,99999999", "-0,5", "1", "1,0000116", "1,25",
          "1,5", "1,999988", "1,99999999", "7", "46070,5", "2958465,5", "2958466", "60"]
CODES = ["hh:mm", "h:mm", "hh:mm:ss", "[h]:mm", "mm:ss", "h:mm AM/PM", "dd/mm/yyyy",
         "dd/mm/yyyy hh:mm", "dddd", "d/m", "General", "dd/mm/yyyy hh:mm:ss", "[h]:mm:ss", "hh:mm:ss.000"]


def matrix(locale_after=None, tag="vi"):
    # Một script cho mỗi mã: một mã bị từ chối không làm mất kết quả các mã khác.
    for c, code in enumerate(CODES):
        lines = ["file.new", "data.setLocale locale=vi-VN"]
        for r, v in enumerate(VALUES):
            lines.append(f"cell.set cell=A{r+1} text={q(v)}")
        lines.append(f"selection.set cell=A1 range=A1:A{len(VALUES)}")
        lines.append(f"home.numberFormat code={q(code)}")
        if locale_after:
            lines.append(f"data.setLocale locale={locale_after}")
        lines.append(f"file.exportCsv path=m-{tag}-{c:02d}.csv")
        if c in (0, 5, 7, 8):
            lines.append(f"file.saveAs path=m-{tag}-{c:02d}.xlsx")
            lines.append(f"file.exportPdf path=m-{tag}-{c:02d}.pdf")
        run(f"m-{tag}-{c:02d}", lines)
        if c in (0, 5, 7, 8):
            run(f"m-{tag}-{c:02d}-reopen", [f"file.open path=m-{tag}-{c:02d}.xlsx",
                                             f"file.exportCsv path=m-{tag}-{c:02d}-reopen.csv"])


matrix(None, "vi")
matrix("en-US", "en")

# Giờ gõ tay (vi-VN): cột A giữ định dạng tự nhận, cột B = A*86400 (giây), cột C = A với hh:mm:ss
TYPED = ["12:30", "0:00", "23:59:59", "12:30 CH", "12:30 SA", "12:30 PM", "00:00:01", "12:30:15", "24:00", "8:05"]
lines = ["file.new", "data.setLocale locale=vi-VN"]
for i, t in enumerate(TYPED):
    r = i + 1
    lines.append(f"cell.set cell=A{r} text={q(t)}")
    lines.append(f"cell.set cell=B{r} text={q(f'=ROUND(A{r}*86400;3)')}")
    lines.append(f"cell.set cell=C{r} text={q(f'=A{r}')}")
    lines.append(f"cell.set cell=D{r} text={q(f'=ISNUMBER(A{r})')}")
lines += ["selection.set cell=B1 range=B1:B20", "home.numberFormat code=General",
          "selection.set cell=C1 range=C1:C20", "home.numberFormat code=hh:mm:ss",
          "file.exportCsv path=typed-vi.csv", "file.saveAs path=typed-vi.xlsx",
          "file.open path=typed-vi.xlsx", "file.exportCsv path=typed-vi-reopen.csv"]
res = run("typed-vi", lines)

# Từng giờ gõ tay riêng (để lỗi một dòng không chặn các dòng khác)
for i, t in enumerate(TYPED):
    run(f"typed-one-{i}", ["file.new", "data.setLocale locale=vi-VN", f"cell.set cell=A1 text={q(t)}",
                            f"file.exportCsv path=typed-one-{i}.csv"])

# Giờ gõ tay dưới en-US
TYPED_EN = ["12:30", "12:30 PM", "0:00", "23:59:59"]
lines = ["file.new", "data.setLocale locale=en-US"]
for i, t in enumerate(TYPED_EN):
    lines.append(f"cell.set cell=A{i+1} text={q(t)}")
    lines.append(f"cell.set cell=B{i+1} text={q(f'=ROUND(A{i+1}*86400,3)')}")
lines += ["selection.set cell=B1 range=B1:B9", "home.numberFormat code=General", "file.exportCsv path=typed-en.csv"]
run("typed-en", lines)

# Công thức (vi-VN)
FORMULAS = [
    ("A1", "12:30", None),
    ("A2", "=TIME(12;30;0)", None),
    ("A3", "=TIME(12;30;0)", "hh:mm"),
    ("A4", "=A1+TIME(1;0;0)", None),
    ("A5", "=A1+TIME(1;0;0)", "hh:mm"),
    ("A6", '=TEXT(0,5;"hh:mm")', None),
    ("A7", "=HOUR(A1)", None),
    ("A8", "=MINUTE(A1)", None),
    ("A9", '=TEXT(0;"dd/mm/yyyy")', None),
    ("A10", '=TEXT(0,25;"dddd")', None),
    ("A11", "=A1-TIME(13;0;0)", None),
    ("A12", "=A1-TIME(13;0;0)", "hh:mm"),
    ("A13", "=TIME(23;59;59)+TIME(0;0;1)", "hh:mm:ss"),
    ("A14", "=TIME(23;59;59)+TIME(0;0;1)", "[h]:mm:ss"),
    ("A15", "=A1*2", "hh:mm"),
    ("A16", "=SUM(A1;A1)", "[h]:mm"),
    ("A17", "=WEEKDAY(0)", None),
    ("A18", "=DAY(0)", None),
    ("A19", '=TEXT(0,999988;"hh:mm:ss")', None),
    ("A20", '=TEXT(0,99999999;"hh:mm:ss")', None),
]
lines = ["file.new", "data.setLocale locale=vi-VN"]
for cell, f, code in FORMULAS:
    lines.append(f"cell.set cell={cell} text={q(f)}")
    if code:
        lines += [f"selection.set cell={cell}", f"home.numberFormat code={q(code)}"]
lines += ["file.exportCsv path=formulas-vi.csv"]
run("formulas-vi", lines)

with open(os.path.join(OUT, "probe-log.json"), "w", encoding="utf-8") as f:
    json.dump(log, f, ensure_ascii=False, indent=1)
print("done")
