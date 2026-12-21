import sys
sys.path.insert(0, r"<WORK>\qa-formulas\py")
from harness import *
fs = ["=\"8.5\"+1","=\"1.234,5\"+0","=VALUE(\"1.234,5\")","=VALUE(\"8.5\")","=\"8,5\"*1","=A1+0","=A2+0","=A3*1","=DATEVALUE(\"2026-02-17\")",
 "=\"2026-02-17\"+0","=VN.WORDS(2^53+2)","=VN.WORDS(1E16)","=VN.WORDS(2^53)","=TEXT(1234567,891;\"#,##0.00\")","=TEXT(0,075;\"0.0%\")",
 "=TEXT(0,5;\"0%\")","=TEXT(1234,5;\"0\")","=TEXT(3,14159;\"0,00\")","=TEXT(3,14159;\"0.00\")","=DOLLAR(1234,5)","=A4","=A4+1","=A5","=A5+0",
 "=VALUE(\"10%\")","=\"50%\"*2","=VN.WORDS(-5;;;;TRUE)","=VN.WORDS(\"abc\")","=VN.LUNAR(DATE(2200;1;1))","=VN.LUNAR(DATE(1900;1;31))",
 "=VN.SOLAR(30;1;2026)","=VN.SOLAR(15;8;2026)","=VN.NAME(\"\")","=VN.NAME(\"Nguyễn  Văn   An\";\"đệm\")","=VN.NAME(\"Tôn Thất Thuyết\";1)",
 "=VN.LUNAR(\"abc\")","=VN.WORDS(1;\"đồng\")","=VN.WORDS(12;;TRUE)","=VN.LUNAR(DATE(2026;2;17);\"năm\")","=VN.LUNAR(DATE(2026;2;17);9)"]
lines=["file.new","cell.set cell=A1 text=\"8,5\"","cell.set cell=A2 text=\"'8,5\"","cell.set cell=A3 text=\"1.234,5\"","cell.set cell=A4 text=17/02/2026","cell.set cell=A5 text=\"7,5%\""]
for i,f in enumerate(fs): lines.append(f"cell.set cell=C{i+1} text={q(f)}")
lines.append("file.exportCsv path=b2.csv")
res,err=run(lines)
for i,r in enumerate(res):
    if not r.get("success"): print("CMDFAIL",lines[i],r)
rows=read_csv("b2.csv")
for i in range(6): print("A%d"%(i+1), rows[i][0] if i<len(rows) and rows[i] else "")
for i,f in enumerate(fs):
    print(i+1,f,"=>",repr(rows[i][2] if i<len(rows) and len(rows[i])>2 else ""))
