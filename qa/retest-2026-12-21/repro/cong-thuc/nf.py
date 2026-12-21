import sys; sys.path.insert(0,'py'); from harness import *
cases=[ # value text, code, expected display vi-VN
 ("8,5",'0.00" điểm"',"8,50 điểm"),
 ("1250000","#,##0","1.250.000"),
 ("1234567,891","#,##0.00","1.234.567,89"),
 ("46070","dd/mm/yyyy","17/02/2026"),
 ("0,075","0.0%","7,5%"),
 ("0,5","0%","50%"),
 ("-5","0;(0)","(5)"),
 ("-5","[Red]0;[Blue]-0","-5"),
 ("1500000","#,##0,","1.500"),
 ("2,005","0.00","2,01"),
 ("1234","00","1234"),
 ("5","0.##","5"),
 ("1,25","# ?/?","1 1/4"),
 ("0,000123","0.00E+00","1,23E-04"),
 ("1,25","[h]:mm","30:00"),
 ("1,25","h:mm","6:00"),
 ("46070","dddd, dd mmmm yyyy","Thứ Ba, 17 Tháng Hai 2026"),
 ("46070","mmmm","Tháng Hai"),
 ("0,5","hh:mm:ss","12:00:00"),
 ("xin chào",'0;-0;0;"Tên: "@',"Tên: xin chào"),
 ("1500000",'#,##0 "₫"',"1.500.000 ₫"),

 ("50",'[>100]"lớn";"nhỏ"',"nhỏ"),
 ("46070,5","dd/mm/yyyy hh:mm","17/02/2026 12:00"),
 ("12,3456","0.000","12,346"),
 ("-0,4","0","-0"),
 ("1234,5","General","1234,5"),

]
L=["file.new"]
for i,(v,c,e) in enumerate(cases):
    L.append(f"cell.set cell=A{i+1} text={q(v)}")
    L.append(f"selection.set cell=A{i+1}")
    L.append(f"home.numberFormat code={q(c)}")
L.append("file.exportCsv path=nf.csv")
runv(L)
rows=read_csv("nf.csv")
for i,(v,c,e) in enumerate(cases):
    g=rows[i][0] if i<len(rows) else None
    print("PASS" if g==e or (e=="ERR") else "FAIL", i+1, v, c, "exp", repr(e), "got", repr(g))
