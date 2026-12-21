import sys
sys.path.insert(0, r"<WORK>\qa-formulas\py")
from harness import *
data=["file.new","cell.set cell=A1 text=\"Đà Nẵng\"","cell.set cell=A2 text=\"Cần Thơ\"","cell.set cell=A3 text=\"Đắk Lắk\"","cell.set cell=A4 text=\"Dĩ An\"","cell.set cell=A5 text=\"Ân Thi\"","cell.set cell=A6 text=\"An Giang\"","cell.set cell=A7 text=\"Ăn\"",
"cell.set cell=B1 text=10","cell.set cell=B2 text=\"'2\""]
fs=[("=\"Đà Nẵng\"=\"đà nẵng\"","TRUE"),("=\"Đà\">\"Dz\"","TRUE"),("=\"Ân\">\"Ăn\"","TRUE"),("=\"Ăn\">\"An\"","TRUE"),
("=INDEX(SORT(A1:A7);1)","An Giang"),("=INDEX(SORT(A1:A7);2)","Ăn"),("=INDEX(SORT(A1:A7);3)","Ân Thi"),("=INDEX(SORT(A1:A7);4)","Cần Thơ"),("=INDEX(SORT(A1:A7);5)","Dĩ An"),("=INDEX(SORT(A1:A7);6)","Đà Nẵng"),("=INDEX(SORT(A1:A7);7)","Đắk Lắk"),
("=B1<B2","TRUE"),("=COUNTIF(A1:A7;\"đà nẵng\")","1"),("=MATCH(\"đắk lắk\";A1:A7;0)","3"),("=SUMPRODUCT(--(A1:A7>\"D\"))","4"),
("=#N/A+1/0","#N/A"),("=1/0+NA()","#DIV/0!"),("=ISERROR(XYZ())","TRUE"),("=MAX(\"abc\";1)","#VALUE!"),("=MAX(A1:A7)","0"),
("=COUNTIF(A1:A7;\"*Lắk\")","1"),("=VLOOKUP(\"cần thơ\";A1:B7;1;FALSE)","Cần Thơ"),("=MINIFS(B1:B2;B1:B2;\">0\")","10"),
("=SUMIF(A1:A7;\"Đ*\";B1:B7)","10"),("=LEN(\"Tiếng Việt\")","10"),("=UPPER(\"đ\")","Đ"),("=SEARCH(\"VIỆT\";\"tiếng việt\")","7"),
("=XLOOKUP(\"đà nẵng\";A1:A7;B1:B7)","10"),("=TEXTJOIN(\"-\";FALSE;\"a\";;\"b\")","a--b"),("=CONCAT(\"Số: \";1,5)","Số: 1,5"),
("=ROUND(0,5;0)","1"),("=ROUND(1,005;2)","1,01"),("=0,1+0,2=0,3","TRUE"),("=INT(0,1*3*10)","3"),("=MOD(10;0)","#DIV/0!"),("=SUM(B1:B2)","10"),("=B1+B2","12"),
("=DATE(2024;2;29)+365","45716"),("=EOMONTH(DATE(2024;1;31);1)","45351"),("=DATEDIF(DATE(2024;3;1);DATE(2024;2;1);\"D\")","#NUM!"),
("=YEAR(\"17/02/2026\")","2026"),("=WEEKDAY(\"17/02/2026\")","3"),("=TODAY()-DATE(2026;12;1)","20")]
L=list(data)
for i,(f,e) in enumerate(fs): L.append(f"cell.set cell=D{i+1} text={q(f)}")
L.append("file.exportCsv path=b3.csv")
runv(L)
rows=read_csv("b3.csv")
for i,(f,e) in enumerate(fs):
    g=rows[i][3] if i<len(rows) and len(rows[i])>3 else ""
    print("PASS" if g==e else "FAIL",i+1,f,"exp",repr(e),"got",repr(g))
