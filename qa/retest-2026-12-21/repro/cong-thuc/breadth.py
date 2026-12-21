import sys, math, datetime, re
sys.path.insert(0, r"<WORK>\qa-formulas\py")
from harness import *

def serial(y,m,d):
    return (datetime.date(y,m,d)-datetime.date(1899,12,30)).days

data = [
 "file.new",
 "cell.set cell=A1 text=10","cell.set cell=A2 text=20","cell.set cell=A3 text=30","cell.set cell=A4 text=40","cell.set cell=A5 text=50",
 "cell.set cell=B1 text=Táo","cell.set cell=B2 text=Cam","cell.set cell=B3 text=Chuối","cell.set cell=B4 text=Lê","cell.set cell=B5 text=Nho",
 "cell.set cell=C1 text=1","cell.set cell=C2 text=2","cell.set cell=C3 text=3","cell.set cell=C4 text=4","cell.set cell=C5 text=5",
 "cell.set cell=D1 text=5",
 "cell.set cell=G1 text=-100","cell.set cell=G2 text=60","cell.set cell=G3 text=60",
]
T,F="TRUE","FALSE"
pmt = 1000*(0.1/12)/(1-(1+0.1/12)**-12)
fv = 100*((1.05**10-1)/0.05)
pv = 100*(1-1.05**-10)/0.05
# IRR
lo,hi=0.0,1.0
for _ in range(200):
    mid=(lo+hi)/2
    v=-100+60/(1+mid)+60/(1+mid)**2
    if v>0: lo=mid
    else: hi=mid
irr=mid
nper = math.log(1/(1-1000*0.01/100))/math.log(1.01)
# RATE(12,-100,1000)
lo,hi=1e-9,1.0
for _ in range(200):
    mid=(lo+hi)/2
    v=1000-100*(1-(1+mid)**-12)/mid
    if v<0: lo=mid
    else: hi=mid
rate=mid
from statistics import stdev,pstdev
cases = [
 # math
 ("=SUM(A1:A5)",150),("=SUM(A1:A5;1,5)",151.5),("=AVERAGE(A1:A5)",30),("=MIN(A1:A5)",10),("=MAX(A1:A5)",50),
 ("=PRODUCT(C1:C5)",120),("=ROUND(2,345;2)",2.35),("=ROUND(-2,5;0)",-3),("=ROUNDUP(2,341;2)",2.35),("=ROUNDDOWN(2,349;2)",2.34),
 ("=ROUND(1234,5;-2)",1200),("=INT(-3,7)",-4),("=TRUNC(-3,7)",-3),("=MOD(-7;3)",2),("=MOD(7;-3)",-2),("=ABS(-5)",5),("=POWER(2;10)",1024),
 ("=SQRT(16)",4),("=SQRT(-1)","#NUM!"),("=-2^2",4),("=2+3*4",14),("=(2+3)*4",20),("=2^3^2",64),("=1/0","#DIV/0!"),("=10%",0.1),("=5&5","55"),
 ("=SUMIF(A1:A5;\">25\")",120),("=SUMIFS(A1:A5;C1:C5;\">=2\";C1:C5;\"<=4\")",90),("=COUNTIF(B1:B5;\"C*\")",2),
 ("=COUNTIFS(A1:A5;\">10\";C1:C5;\"<5\")",3),("=COUNT(A1:B5)",5),("=COUNTA(A1:B5)",10),("=COUNTBLANK(D1:D5)",4),
 ("=SUMPRODUCT(A1:A5;C1:C5)",550),("=CEILING(4,3;2)",6),("=FLOOR(4,3;2)",4),("=CEILING.MATH(-4,3)",-4),("=MROUND(10;3)",9),
 ("=GCD(12;18)",6),("=LCM(4;6)",12),("=FACT(5)",120),("=COMBIN(5;2)",10),("=PERMUT(5;2)",20),("=PI()",math.pi),("=LN(EXP(2))",2),
 ("=LOG(100)",2),("=LOG(8;2)",3),("=LOG10(1000)",3),("=SIGN(-3)",-1),("=EVEN(3)",4),("=ODD(2)",3),("=QUOTIENT(7;2)",3),
 ("=SUMSQ(1;2;3)",14),("=RANDBETWEEN(1;1)",1),("=ROMAN(1999)","MCMXCIX"),("=ARABIC(\"MCMXCIX\")",1999),("=BASE(255;16)","FF"),
 ("=DECIMAL(\"FF\";16)",255),("=DEC2BIN(10)","1010"),("=HEX2DEC(\"FF\")",255),("=SIN(PI()/2)",1),("=DEGREES(PI())",180),("=ATAN2(1;1)",math.pi/4),
 ("=SUM(A1:A5 A3:C3)",30),("=SUM(A1:A2 C4:C5)","#NULL!"),("=SUM((A1:A2;A4))","Union"),
 # stats
 ("=MEDIAN(A1:A5)",30),("=MODE.SNGL(1;2;2;3)",2),("=STDEV.S(A1:A5)",stdev([10,20,30,40,50])),("=STDEV.P(A1:A5)",pstdev([10,20,30,40,50])),
 ("=VAR.S(A1:A5)",250),("=VAR.P(A1:A5)",200),("=LARGE(A1:A5;2)",40),("=SMALL(A1:A5;2)",20),("=RANK.EQ(30;A1:A5)",3),("=RANK.EQ(20;A1:A5;1)",2),
 ("=PERCENTILE.INC(A1:A5;0,25)",20),("=QUARTILE.INC(A1:A5;3)",40),("=AVERAGEIF(A1:A5;\">25\")",40),("=AVERAGEIFS(A1:A5;C1:C5;\"<3\")",15),
 ("=MAXIFS(A1:A5;C1:C5;\"<3\")",20),("=MINIFS(A1:A5;C1:C5;\">3\")",40),("=CORREL(A1:A5;C1:C5)",1),("=SLOPE(A1:A5;C1:C5)",10),
 ("=INTERCEPT(A1:A5;C1:C5)",0),("=FORECAST.LINEAR(6;A1:A5;C1:C5)",60),("=NORM.S.DIST(0;TRUE)",0.5),("=NORM.DIST(1;0;1;TRUE)",0.8413447460685429),
 ("=NORM.INV(0,5;10;2)",10),("=GEOMEAN(1;4)",2),("=HARMEAN(1;4)",1.6),("=AVERAGE(A1:B5)",30),("=AVERAGE(D2:D5)","#DIV/0!"),
 ("=COUNTIF(A1:A5;\"<>30\")",4),("=AVERAGEA(A1:B5)",15),("=SUM(A1;B1)","#VALUE!?"),("=SUM(A1;\"5\")",15),("=SUM(A1;TRUE)",11),("=SUM(D1:D2;C1)",6),
 # logical
 ("=IF(A1>5;\"lớn\";\"nhỏ\")","lớn"),("=IF(FALSE;1/0;\"ok\")","ok"),("=AND(TRUE;1>0)",T),("=OR(FALSE;FALSE)",F),("=NOT(TRUE)",F),
 ("=XOR(TRUE;TRUE)",F),("=IFERROR(1/0;\"lỗi\")","lỗi"),("=IFNA(NA();\"na\")","na"),("=IFS(A1>40;\"a\";A1>5;\"b\")","b"),
 ("=SWITCH(2;1;\"một\";2;\"hai\";\"khác\")","hai"),("=ISBLANK(D2)",T),("=ISNUMBER(A1)",T),("=ISTEXT(B1)",T),("=ISERROR(1/0)",T),
 ("=ISNA(NA())",T),("=ISEVEN(4)",T),("=ERROR.TYPE(1/0)",2),("=TRUE+TRUE",2),("=\"a\"=\"A\"",T),("=\"b\">\"a\"",T),("=1=1,0",T),
 # text
 ("=LEN(\"Nguyễn\")",6),("=UPPER(\"nguyễn văn an\")","NGUYỄN VĂN AN"),("=LOWER(\"ĐẶNG\")","đặng"),("=PROPER(\"nguyễn văn an\")","Nguyễn Văn An"),
 ("=LEFT(\"Việt Nam\";4)","Việt"),("=RIGHT(\"Việt Nam\";3)","Nam"),("=MID(\"Việt Nam\";6;3)","Nam"),("=CONCATENATE(\"a\";\"b\")","ab"),
 ("=\"Xin \"&\"chào\"","Xin chào"),("=CONCAT(B1:B2)","TáoCam"),("=TEXTJOIN(\", \";TRUE;B1:B3)","Táo, Cam, Chuối"),("=TRIM(\"  a   b  \")","a b"),
 ("=SUBSTITUTE(\"a-b-c\";\"-\";\"+\")","a+b+c"),("=SUBSTITUTE(\"a-b-c\";\"-\";\"+\";2)","a-b+c"),("=REPLACE(\"abcdef\";2;3;\"X\")","aXef"),
 ("=FIND(\"N\";\"Việt Nam\")",6),("=SEARCH(\"nam\";\"Việt Nam\")",6),("=FIND(\"z\";\"abc\")","#VALUE!"),("=REPT(\"ab\";3)","ababab"),
 ("=EXACT(\"a\";\"A\")",F),("=VALUE(\"8,5\")",8.5),("=\"3\"+2",5),("=\"8,5\"+1",9.5),("=NUMBERVALUE(\"1.234,5\";\",\";\".\")",1234.5),
 ("=CHAR(65)","A"),("=CODE(\"A\")",65),("=UNICODE(\"ă\")",259),("=UNICHAR(7865)","ẹ"),("=TEXTBEFORE(\"a-b\";\"-\")","a"),("=TEXTAFTER(\"a-b\";\"-\")","b"),
 ("=LEN(\"\")",0),("=\"Nói \"\"chào\"\"\"","Nói \"chào\""),("=TEXT(0,075;\"0,0%\")","7,5%"),("=TEXT(1234567,891;\"#.##0,00\")","1.234.567,89"),
 ("=TEXT(DATE(2026;2;17);\"dd/mm/yyyy\")","17/02/2026"),("=FIXED(1234,567;1)","1.234,6"),("=\"x\"&1,5","x1,5"),("=\"x\"&TRUE","xTRUE"),
 # date
 ("=N(DATE(2026;2;17))",serial(2026,2,17)),("=YEAR(DATE(2026;2;17))",2026),("=MONTH(DATE(2026;2;17))",2),("=DAY(DATE(2026;2;17))",17),
 ("=WEEKDAY(DATE(2026;2;17))",3),("=WEEKDAY(DATE(2026;2;17);2)",2),("=DATEDIF(DATE(2000;1;15);DATE(2026;2;17);\"Y\")",26),
 ("=DATEDIF(DATE(2000;1;15);DATE(2026;2;17);\"M\")",313),("=DATEDIF(DATE(2000;1;15);DATE(2026;2;17);\"MD\")",2),
 ("=N(EDATE(DATE(2026;1;31);1))",serial(2026,2,28)),("=N(EOMONTH(DATE(2026;2;10);0))",serial(2026,2,28)),
 ("=NETWORKDAYS(DATE(2026;2;2);DATE(2026;2;13))",10),("=N(WORKDAY(DATE(2026;2;13);1))",serial(2026,2,16)),
 ("=DAYS(DATE(2026;3;1);DATE(2026;2;1))",28),("=N(TIME(12;30;0))",12.5/24),("=HOUR(0,75)",18),("=MINUTE(TIME(12;30;0))",30),
 ("=N(DATEVALUE(\"17/02/2026\"))",serial(2026,2,17)),("=ISOWEEKNUM(DATE(2026;1;1))",1),("=WEEKNUM(DATE(2026;1;1))",1),
 ("=YEARFRAC(DATE(2026;1;1);DATE(2026;7;1))",0.5),("=N(DATE(2026;13;1))",serial(2027,1,1)),("=N(DATE(1900;3;1))",61),
 ("=N(TODAY())",serial(2026,12,21)),("=DATE(2026;2;17)","17/02/2026"),("=\"17/02/2026\"+0",serial(2026,2,17)),
 # lookup
 ("=VLOOKUP(\"Chuối\";B1:C5;2;FALSE)",3),("=VLOOKUP(\"Xoài\";B1:C5;2;FALSE)","#N/A"),("=VLOOKUP(35;A1:C5;3;TRUE)",3),
 ("=VLOOKUP(\"chuối\";B1:C5;2;0)",3),("=VLOOKUP(\"Chuối\";B1:C5;5;FALSE)","#REF!"),("=INDEX(A1:C5;3;2)","Chuối"),("=MATCH(40;A1:A5;0)",4),
 ("=MATCH(35;A1:A5;1)",3),("=INDEX(B1:B5;MATCH(50;A1:A5;0))","Nho"),("=XLOOKUP(\"Lê\";B1:B5;A1:A5)",40),
 ("=XLOOKUP(\"X\";B1:B5;A1:A5;\"không có\")","không có"),("=XLOOKUP(35;A1:A5;B1:B5;;-1)","Chuối"),("=XLOOKUP(35;A1:A5;B1:B5;;1)","Lê"),
 ("=XLOOKUP(\"X\";B1:B5;A1:A5)","#N/A"),("=XMATCH(30;A1:A5)",3),("=CHOOSE(2;\"a\";\"b\";\"c\")","b"),("=OFFSET(A1;2;0)",30),
 ("=SUM(OFFSET(A1;1;0;2;1))",50),("=INDIRECT(\"A\"&2)",20),("=ROW(A5)",5),("=COLUMN(C1)",3),("=ROWS(A1:C5)",5),("=COLUMNS(A1:C5)",3),
 ("=ADDRESS(2;3)","$C$2"),("=LOOKUP(35;A1:A5;B1:B5)","Chuối"),("=SUM(INDEX(A1:A5;0;1))",150),("=INDEX(A1:A5;10)","#REF!"),
 ("=HLOOKUP(2;C1:C5;3;FALSE)","#N/A"),("=INDIRECT(\"'Trang 1'!C2\")",2),("=MATCH(\"c*\";B1:B5;0)",2),
 # financial
 ("=PMT(0,1/12;12;-1000)",pmt),("=FV(0,05;10;-100)",fv),("=PV(0,05;10;-100)",pv),("=NPV(0,1;100;100)",100/1.1+100/1.21),
 ("=IRR(G1:G3)",irr),("=NPER(0,01;-100;1000)",nper),("=RATE(12;-100;1000)",rate),("=SLN(1000;100;9)",100),("=DDB(1000;100;5;1)",400),
 ("=IPMT(0,1/12;1;12;-1000)",1000*0.1/12),("=EFFECT(0,12;12)",(1+0.01)**12-1),("=PPMT(0,1/12;1;12;-1000)",pmt-1000*0.1/12),
 # errors
 ("=NA()","#N/A"),("=XYZ(1)","#NAME?"),("=A1+B1","#VALUE!"),("=10^400","#NUM!"),("=\"a\"+1","#VALUE!"),("=SUM(1/0;1)","#DIV/0!"),
 ("=IFERROR(XYZ(1);\"x\")","x"),("=#N/A","#N/A"),("=ISERR(NA())",F),("=Abc_undefined","#NAME?"),("=IF(TRUE;1)",1),("=IF(FALSE;1)",F),
 # LET/LAMBDA
 ("=LET(x;5;x*x+x)",30),("=LET(x;2;y;x+1;x*y)",6),("=LAMBDA(x;x*2)(21)",42),("=REDUCE(0;A1:A5;LAMBDA(a;b;a+b))",150),
 ("=LET(x;1;LET(x;2;x)+x)",3),("=SUM(MAP(C1:C5;LAMBDA(v;v*v)))",55),("=SUM(BYROW(A1:C5;LAMBDA(r;MAX(r))))",150),
 ("=SUM({1;2;3})",6),("=ROWS({1;2;3})","3?"),("=SUM(SEQUENCE(4))",10),("=SUM(FILTER(A1:A5;A1:A5>25))",120),("=SUM(UNIQUE({1;1;2}))",3),
 ("=SUM(SORT(A1:A5))",150),("=INDEX(SORT(A1:A5;1;-1);1)",50),("=SUM(A1:A5*C1:C5)",550),
 # VN
 ("=VN.WORDS(1250000)","Một triệu hai trăm năm mươi nghìn"),("=VN.WORDS(10)","Mười"),("=VN.WORDS(11)","Mười một"),("=VN.WORDS(15)","Mười lăm"),
 ("=VN.WORDS(21)","Hai mươi mốt"),("=VN.WORDS(25)","Hai mươi lăm"),("=VN.WORDS(105)","Một trăm lẻ năm"),("=VN.WORDS(1005)","Một nghìn không trăm lẻ năm"),
 ("=VN.WORDS(1050)","Một nghìn không trăm năm mươi"),("=VN.WORDS(1000000)","Một triệu"),("=VN.WORDS(1,5)","Một phẩy năm"),
 ("=VN.WORDS(0,25)","Không phẩy hai năm"),("=VN.WORDS(1,99999)","Hai"),("=VN.WORDS(-5)","ERR"),("=VN.WORDS(100;\"đồng\";TRUE)","Một trăm đồng chẵn"),
 ("=VN.WORDS(0)","Không"),("=VN.WORDS(1000000000000)","Một nghìn tỷ"),("=VN.WORDS(115)","Một trăm mười lăm"),("=VN.WORDS(1000005)","Một triệu không trăm lẻ năm"),
 ("=VN.WORDS(9007199254740994)","ERR"),("=VN.WORDS(1,50)","Một phẩy năm"),("=VN.WORDS(41)","Bốn mươi mốt"),("=VN.WORDS(55)","Năm mươi lăm"),
 ("=VN.NAME(\"Nguyễn Văn An\")","An"),("=VN.NAME(\"Nguyễn Văn An\";\"họ\")","Nguyễn"),("=VN.NAME(\"Nguyễn Văn An\";\"đệm\")","Văn"),
 ("=VN.NAME(\"Nguyễn Trần Minh Anh\";2)","Trần Minh"),("=VN.NAME(\"An\")","An"),("=VN.NAME(\"ĐẶNG tRẦN cÔN\";1)","ĐẶNG"),
 ("=VN.LUNAR(DATE(2026;2;17))","1/1/2026"),("=VN.LUNAR(DATE(2020;5;23))","1/4 nhuận/2020"),("=VN.LUNAR(DATE(1985;1;21))","1/1/1985"),
 ("=VN.LUNAR(DATE(2007;2;17))","1/1/2007"),("=VN.LUNAR(DATE(2023;1;22))","1/1/2023"),("=VN.LUNAR(DATE(2023;3;22))","1/2 nhuận/2023"),
 ("=VN.LUNAR(DATE(2025;7;25))","1/6 nhuận/2025"),("=VN.LUNAR(DATE(2024;2;10))","1/1/2024"),("=VN.LUNAR(DATE(2000;2;5))","1/1/2000"),
 ("=VN.LUNAR(DATE(2020;5;23);4)",T),("=VN.LUNAR(DATE(2020;5;23);\"tháng\")",4),("=VN.LUNAR(DATE(1899;12;31))","ERR"),
 ("=N(VN.SOLAR(1;1;2026))",serial(2026,2,17)),("=N(VN.SOLAR(1;4;2020;TRUE))",serial(2020,5,23)),("=VN.SOLAR(1;4;2021;TRUE)","ERR"),
 ("=VN.SOLAR(1;1;2026)",serial(2026,2,17)),("=VN.WORDS(A1)","Mười"),("=VN.WORDS(21;;;TRUE)","hai mươi mốt"),
]
lines = list(data)
for i,(f,_) in enumerate(cases):
    lines.append(f"cell.set cell=J{i+1} text={q(f)}")
lines.append("file.exportCsv path=breadth.csv")
lines.append("file.saveAs path=breadth.xlsx")
res, err = run(lines, timeout=120)
bad = [(i,r) for i,r in enumerate(res or []) if not r.get("success")]
print("ERR", err, "nres", len(res or []))
for i,r in bad: print("FAILCMD", lines[i], r)
rows = read_csv("breadth.csv")
def colJ(r):
    row = rows[r] if r < len(rows) else []
    return row[9] if len(row) > 9 else ""
def num(s):
    s2 = s.strip()
    if re.fullmatch(r"-?\d+(,\d+)?(E[+-]?\d+)?", s2):
        return float(s2.replace(",", "."))
    return None
out=[]
npass=nfail=0
for i,(f,exp) in enumerate(cases):
    got = colJ(i)
    ok=None
    if isinstance(exp,(int,float)) and not isinstance(exp,bool):
        g=num(got)
        ok = g is not None and abs(g-exp) <= 1e-6*max(1,abs(exp))
    elif exp=="ERR":
        ok = got.startswith("#")
    else:
        ok = got==exp
    out.append((i+1,f,exp,got,ok))
    if ok: npass+=1
    else: npass; nfail+=1
for o in out:
    print(("PASS" if o[4] else "FAIL"), o[0], o[1], "| exp:", o[2], "| got:", repr(o[3]))
print("pass",npass,"fail",nfail,"total",len(cases))
import json as J
J.dump([list(o) for o in out], open(Q+r"\breadth_results.json","w",encoding="utf-8"), ensure_ascii=False)
