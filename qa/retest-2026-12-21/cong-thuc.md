# Báo cáo QA hộp đen — Công thức, tính toán, ngôn ngữ (VietCell)

- Bản dựng: `scratchpad\bin\vietcell-cli.exe` (commit a4e1566). Kiểm thử bằng CLI không giao diện (`script --json`), đọc kết quả qua `file.exportCsv` (giá trị hiển thị) và `file.saveAs` XLSX (công thức lưu trữ).
- Đầu vào: `openspec/specs/calc/*`, `core/*`, `localization/*`, `model/defined-names-and-tables`, `docs/huong-dan-su-dung/README.md`, `docs/formulas.md`, `docs/vietnamese-functions.md`, `docs/value-model.md`, `docs/localization.md`. Không đọc mã nguồn/test.
- Thư mục làm việc: `<WORK>\qa-formulas\` (script `s*.txt`, `py\*.py`, CSV/XLSX bằng chứng).
- Không có panic, treo hay đầu ra không phải JSON trong toàn bộ lượt chạy (gồm cả các đầu vào độc hại).
- Kiểm tra trước G1 / không phải QA đã được chấp nhận: kết quả cần người duyệt.

## 1. Bảng kịch bản

Tiền tố: B = bộ rộng 300 công thức (vi-VN); T = văn bản/sắp xếp/linh tinh; NF = mã định dạng số; L/S/A/R/C/U/N/V/F = kịch bản chuyên sâu; G = GAP.
Các ca "8,5"/locale trong B-/T- và các ca L- tương ứng là cùng một lỗi, chỉ được đếm một lần trong danh sách lỗi.

Scenarios: **466** total, **462** run, **409** PASS, **51** FAIL, **4** GAP, **2** NOTE.

| ID | Command / formula | Spec reference | Expected | Actual | Verdict |
|---|---|---|---|---|---|
| B-001 | =SUM(A1:A5) | calc/function-coverage (math); Excel semantics | 150 | 150 | PASS |
| B-002 | =SUM(A1:A5;1,5) | calc/function-coverage (math); Excel semantics | 151.5 | 151,5 | PASS |
| B-003 | =AVERAGE(A1:A5) | calc/function-coverage (math); Excel semantics | 30 | 30 | PASS |
| B-004 | =MIN(A1:A5) | calc/function-coverage (math); Excel semantics | 10 | 10 | PASS |
| B-005 | =MAX(A1:A5) | calc/function-coverage (math); Excel semantics | 50 | 50 | PASS |
| B-006 | =PRODUCT(C1:C5) | calc/function-coverage (math); Excel semantics | 120 | 120 | PASS |
| B-007 | =ROUND(2,345;2) | calc/function-coverage (math); Excel semantics | 2.35 | 2,35 | PASS |
| B-008 | =ROUND(-2,5;0) | calc/function-coverage (math); Excel semantics | -3 | -3 | PASS |
| B-009 | =ROUNDUP(2,341;2) | calc/function-coverage (math); Excel semantics | 2.35 | 2,35 | PASS |
| B-010 | =ROUNDDOWN(2,349;2) | calc/function-coverage (math); Excel semantics | 2.34 | 2,34 | PASS |
| B-011 | =ROUND(1234,5;-2) | calc/function-coverage (math); Excel semantics | 1200 | 1200 | PASS |
| B-012 | =INT(-3,7) | calc/function-coverage (math); Excel semantics | -4 | -4 | PASS |
| B-013 | =TRUNC(-3,7) | calc/function-coverage (math); Excel semantics | -3 | -3 | PASS |
| B-014 | =MOD(-7;3) | calc/function-coverage (math); Excel semantics | 2 | 2 | PASS |
| B-015 | =MOD(7;-3) | calc/function-coverage (math); Excel semantics | -2 | -2 | PASS |
| B-016 | =ABS(-5) | calc/function-coverage (math); Excel semantics | 5 | 5 | PASS |
| B-017 | =POWER(2;10) | calc/function-coverage (math); Excel semantics | 1024 | 1024 | PASS |
| B-018 | =SQRT(16) | calc/function-coverage (math); Excel semantics | 4 | 4 | PASS |
| B-019 | =SQRT(-1) | calc/function-coverage (math); Excel semantics | #NUM! | #NUM! | PASS |
| B-020 | =-2^2 | calc/function-coverage (math); Excel semantics | 4 | 4 | PASS |
| B-021 | =2+3*4 | calc/function-coverage (math); Excel semantics | 14 | 14 | PASS |
| B-022 | =(2+3)*4 | calc/function-coverage (math); Excel semantics | 20 | 20 | PASS |
| B-023 | =2^3^2 | calc/function-coverage (math); Excel semantics | 64 | 64 | PASS |
| B-024 | =1/0 | calc/function-coverage (math); Excel semantics | #DIV/0! | #DIV/0! | PASS |
| B-025 | =10% | calc/function-coverage (math); Excel semantics | 0.1 | 0,1 | PASS |
| B-026 | =5&5 | calc/function-coverage (math); Excel semantics | 55 | 55 | PASS |
| B-027 | =SUMIF(A1:A5;">25") | calc/function-coverage (math); Excel semantics | 120 | 120 | PASS |
| B-028 | =SUMIFS(A1:A5;C1:C5;">=2";C1:C5;"<=4") | calc/function-coverage (math); Excel semantics | 90 | 90 | PASS |
| B-029 | =COUNTIF(B1:B5;"C*") | calc/function-coverage (math); Excel semantics | 2 | 2 | PASS |
| B-030 | =COUNTIFS(A1:A5;">10";C1:C5;"<5") | calc/function-coverage (math); Excel semantics | 3 | 3 | PASS |
| B-031 | =COUNT(A1:B5) | calc/function-coverage (math); Excel semantics | 5 | 5 | PASS |
| B-032 | =COUNTA(A1:B5) | calc/function-coverage (math); Excel semantics | 10 | 10 | PASS |
| B-033 | =COUNTBLANK(D1:D5) | calc/function-coverage (math); Excel semantics | 4 | 4 | PASS |
| B-034 | =SUMPRODUCT(A1:A5;C1:C5) | calc/function-coverage (math); Excel semantics | 550 | 550 | PASS |
| B-035 | =CEILING(4,3;2) | calc/function-coverage (math); Excel semantics | 6 | 6 | PASS |
| B-036 | =FLOOR(4,3;2) | calc/function-coverage (math); Excel semantics | 4 | 4 | PASS |
| B-037 | =CEILING.MATH(-4,3) | calc/function-coverage (math); Excel semantics | -4 | -4 | PASS |
| B-038 | =MROUND(10;3) | calc/function-coverage (math); Excel semantics | 9 | 9 | PASS |
| B-039 | =GCD(12;18) | calc/function-coverage (math); Excel semantics | 6 | 6 | PASS |
| B-040 | =LCM(4;6) | calc/function-coverage (math); Excel semantics | 12 | 12 | PASS |
| B-041 | =FACT(5) | calc/function-coverage (math); Excel semantics | 120 | 120 | PASS |
| B-042 | =COMBIN(5;2) | calc/function-coverage (math); Excel semantics | 10 | 10 | PASS |
| B-043 | =PERMUT(5;2) | calc/function-coverage (math); Excel semantics | 20 | 20 | PASS |
| B-044 | =PI() | calc/function-coverage (math); Excel semantics | 3.141592653589793 | 3,14159265358979 | PASS |
| B-045 | =LN(EXP(2)) | calc/function-coverage (math); Excel semantics | 2 | 2 | PASS |
| B-046 | =LOG(100) | calc/function-coverage (math); Excel semantics | 2 | 2 | PASS |
| B-047 | =LOG(8;2) | calc/function-coverage (math); Excel semantics | 3 | 3 | PASS |
| B-048 | =LOG10(1000) | calc/function-coverage (math); Excel semantics | 3 | 3 | PASS |
| B-049 | =SIGN(-3) | calc/function-coverage (math); Excel semantics | -1 | -1 | PASS |
| B-050 | =EVEN(3) | calc/function-coverage (math); Excel semantics | 4 | 4 | PASS |
| B-051 | =ODD(2) | calc/function-coverage (math); Excel semantics | 3 | 3 | PASS |
| B-052 | =QUOTIENT(7;2) | calc/function-coverage (math); Excel semantics | 3 | 3 | PASS |
| B-053 | =SUMSQ(1;2;3) | calc/function-coverage (math); Excel semantics | 14 | 14 | PASS |
| B-054 | =RANDBETWEEN(1;1) | calc/function-coverage (math); Excel semantics | 1 | 1 | PASS |
| B-055 | =ROMAN(1999) | calc/function-coverage (math); Excel semantics | MCMXCIX | MCMXCIX | PASS |
| B-056 | =ARABIC("MCMXCIX") | calc/function-coverage (math); Excel semantics | 1999 | 1999 | PASS |
| B-057 | =BASE(255;16) | calc/function-coverage (math); Excel semantics | FF | FF | PASS |
| B-058 | =DECIMAL("FF";16) | calc/function-coverage (math); Excel semantics | 255 | 255 | PASS |
| B-059 | =DEC2BIN(10) | calc/function-coverage (math); Excel semantics | 1010 | 1010 | PASS |
| B-060 | =HEX2DEC("FF") | calc/function-coverage (math); Excel semantics | 255 | 255 | PASS |
| B-061 | =SIN(PI()/2) | calc/function-coverage (math); Excel semantics | 1 | 1 | PASS |
| B-062 | =DEGREES(PI()) | calc/function-coverage (math); Excel semantics | 180 | 180 | PASS |
| B-063 | =ATAN2(1;1) | calc/function-coverage (math); Excel semantics | 0.7853981633974483 | 0,785398163397448 | PASS |
| B-064 | =SUM(A1:A5 A3:C3) | calc/function-coverage (math); Excel semantics | 30 | 30 | PASS |
| B-065 | =SUM(A1:A2 C4:C5) | calc/function-coverage (math); Excel semantics | #NULL! | #NULL! | PASS |
| B-066 | =SUM((A1:A2;A4)) | calc/function-coverage (math); Excel semantics | Union | 70 | PASS (union 10+20+40) |
| B-067 | =MEDIAN(A1:A5) | calc/function-coverage (math); Excel semantics | 30 | 30 | PASS |
| B-068 | =MODE.SNGL(1;2;2;3) | calc/function-coverage (stat); Excel semantics | 2 | 2 | PASS |
| B-069 | =STDEV.S(A1:A5) | calc/function-coverage (stat); Excel semantics | 15.811388300841896 | 15,8113883008419 | PASS |
| B-070 | =STDEV.P(A1:A5) | calc/function-coverage (stat); Excel semantics | 14.142135623730951 | 14,142135623731 | PASS |
| B-071 | =VAR.S(A1:A5) | calc/function-coverage (stat); Excel semantics | 250 | 250 | PASS |
| B-072 | =VAR.P(A1:A5) | calc/function-coverage (stat); Excel semantics | 200 | 200 | PASS |
| B-073 | =LARGE(A1:A5;2) | calc/function-coverage (stat); Excel semantics | 40 | 40 | PASS |
| B-074 | =SMALL(A1:A5;2) | calc/function-coverage (stat); Excel semantics | 20 | 20 | PASS |
| B-075 | =RANK.EQ(30;A1:A5) | calc/function-coverage (stat); Excel semantics | 3 | 3 | PASS |
| B-076 | =RANK.EQ(20;A1:A5;1) | calc/function-coverage (stat); Excel semantics | 2 | 2 | PASS |
| B-077 | =PERCENTILE.INC(A1:A5;0,25) | calc/function-coverage (stat); Excel semantics | 20 | 20 | PASS |
| B-078 | =QUARTILE.INC(A1:A5;3) | calc/function-coverage (stat); Excel semantics | 40 | 40 | PASS |
| B-079 | =AVERAGEIF(A1:A5;">25") | calc/function-coverage (stat); Excel semantics | 40 | 40 | PASS |
| B-080 | =AVERAGEIFS(A1:A5;C1:C5;"<3") | calc/function-coverage (stat); Excel semantics | 15 | 15 | PASS |
| B-081 | =MAXIFS(A1:A5;C1:C5;"<3") | calc/function-coverage (stat); Excel semantics | 20 | 20 | PASS |
| B-082 | =MINIFS(A1:A5;C1:C5;">3") | calc/function-coverage (stat); Excel semantics | 40 | 40 | PASS |
| B-083 | =CORREL(A1:A5;C1:C5) | calc/function-coverage (stat); Excel semantics | 1 | 1 | PASS |
| B-084 | =SLOPE(A1:A5;C1:C5) | calc/function-coverage (stat); Excel semantics | 10 | 10 | PASS |
| B-085 | =INTERCEPT(A1:A5;C1:C5) | calc/function-coverage (stat); Excel semantics | 0 | 0 | PASS |
| B-086 | =FORECAST.LINEAR(6;A1:A5;C1:C5) | calc/function-coverage (stat); Excel semantics | 60 | 60 | PASS |
| B-087 | =NORM.S.DIST(0;TRUE) | calc/function-coverage (stat); Excel semantics | 0.5 | 0,5 | PASS |
| B-088 | =NORM.DIST(1;0;1;TRUE) | calc/function-coverage (stat); Excel semantics | 0.8413447460685429 | 0,841344746068543 | PASS |
| B-089 | =NORM.INV(0,5;10;2) | calc/function-coverage (stat); Excel semantics | 10 | 10 | PASS |
| B-090 | =GEOMEAN(1;4) | calc/function-coverage (stat); Excel semantics | 2 | 2 | PASS |
| B-091 | =HARMEAN(1;4) | calc/function-coverage (stat); Excel semantics | 1.6 | 1,6 | PASS |
| B-092 | =AVERAGE(A1:B5) | calc/function-coverage (stat); Excel semantics | 30 | 30 | PASS |
| B-093 | =AVERAGE(D2:D5) | calc/function-coverage (stat); Excel semantics | #DIV/0! | #DIV/0! | PASS |
| B-094 | =COUNTIF(A1:A5;"<>30") | calc/function-coverage (stat); Excel semantics | 4 | 4 | PASS |
| B-095 | =AVERAGEA(A1:B5) | calc/function-coverage (stat); Excel semantics | 15 | 15 | PASS |
| B-096 | =SUM(A1;B1) | calc/function-coverage (stat); Excel semantics | #VALUE!? | 10 | PASS (text from reference ignored) |
| B-097 | =SUM(A1;"5") | calc/function-coverage (stat); Excel semantics | 15 | 15 | PASS |
| B-098 | =SUM(A1;TRUE) | calc/function-coverage (stat); Excel semantics | 11 | 11 | PASS |
| B-099 | =SUM(D1:D2;C1) | calc/function-coverage (stat); Excel semantics | 6 | 6 | PASS |
| B-100 | =IF(A1>5;"lớn";"nhỏ") | calc/function-coverage (logic); Excel semantics | lớn | lớn | PASS |
| B-101 | =IF(FALSE;1/0;"ok") | calc/function-coverage (logic); Excel semantics | ok | ok | PASS |
| B-102 | =AND(TRUE;1>0) | calc/function-coverage (logic); Excel semantics | TRUE | TRUE | PASS |
| B-103 | =OR(FALSE;FALSE) | calc/function-coverage (logic); Excel semantics | FALSE | FALSE | PASS |
| B-104 | =NOT(TRUE) | calc/function-coverage (logic); Excel semantics | FALSE | FALSE | PASS |
| B-105 | =XOR(TRUE;TRUE) | calc/function-coverage (logic); Excel semantics | FALSE | FALSE | PASS |
| B-106 | =IFERROR(1/0;"lỗi") | calc/function-coverage (logic); Excel semantics | lỗi | lỗi | PASS |
| B-107 | =IFNA(NA();"na") | calc/function-coverage (logic); Excel semantics | na | na | PASS |
| B-108 | =IFS(A1>40;"a";A1>5;"b") | calc/function-coverage (logic); Excel semantics | b | b | PASS |
| B-109 | =SWITCH(2;1;"một";2;"hai";"khác") | calc/function-coverage (logic); Excel semantics | hai | hai | PASS |
| B-110 | =ISBLANK(D2) | calc/function-coverage (logic); Excel semantics | TRUE | TRUE | PASS |
| B-111 | =ISNUMBER(A1) | calc/function-coverage (logic); Excel semantics | TRUE | TRUE | PASS |
| B-112 | =ISTEXT(B1) | calc/function-coverage (logic); Excel semantics | TRUE | TRUE | PASS |
| B-113 | =ISERROR(1/0) | calc/function-coverage (logic); Excel semantics | TRUE | TRUE | PASS |
| B-114 | =ISNA(NA()) | calc/function-coverage (logic); Excel semantics | TRUE | TRUE | PASS |
| B-115 | =ISEVEN(4) | calc/function-coverage (logic); Excel semantics | TRUE | TRUE | PASS |
| B-116 | =ERROR.TYPE(1/0) | calc/function-coverage (logic); Excel semantics | 2 | 2 | PASS |
| B-117 | =TRUE+TRUE | calc/function-coverage (logic); Excel semantics | 2 | 2 | PASS |
| B-118 | ="a"="A" | calc/function-coverage (logic); Excel semantics | TRUE | TRUE | PASS |
| B-119 | ="b">"a" | calc/function-coverage (logic); Excel semantics | TRUE | TRUE | PASS |
| B-120 | =1=1,0 | calc/function-coverage (logic); Excel semantics | TRUE | TRUE | PASS |
| B-121 | =LEN("Nguyễn") | calc/function-coverage (logic); Excel semantics | 6 | 6 | PASS |
| B-122 | =UPPER("nguyễn văn an") | calc/function-coverage (logic); Excel semantics | NGUYỄN VĂN AN | NGUYỄN VĂN AN | PASS |
| B-123 | =LOWER("ĐẶNG") | calc/function-coverage (text); Excel semantics | đặng | đặng | PASS |
| B-124 | =PROPER("nguyễn văn an") | calc/function-coverage (text); Excel semantics | Nguyễn Văn An | Nguyễn Văn An | PASS |
| B-125 | =LEFT("Việt Nam";4) | calc/function-coverage (text); Excel semantics | Việt | Việt | PASS |
| B-126 | =RIGHT("Việt Nam";3) | calc/function-coverage (text); Excel semantics | Nam | Nam | PASS |
| B-127 | =MID("Việt Nam";6;3) | calc/function-coverage (text); Excel semantics | Nam | Nam | PASS |
| B-128 | =CONCATENATE("a";"b") | calc/function-coverage (text); Excel semantics | ab | ab | PASS |
| B-129 | ="Xin "&"chào" | calc/function-coverage (text); Excel semantics | Xin chào | Xin chào | PASS |
| B-130 | =CONCAT(B1:B2) | calc/function-coverage (text); Excel semantics | TáoCam | TáoCam | PASS |
| B-131 | =TEXTJOIN(", ";TRUE;B1:B3) | calc/function-coverage (text); Excel semantics | Táo, Cam, Chuối | Táo, Cam, Chuối | PASS |
| B-132 | =TRIM("  a   b  ") | calc/function-coverage (text); Excel semantics | a b | a b | PASS |
| B-133 | =SUBSTITUTE("a-b-c";"-";"+") | calc/function-coverage (text); Excel semantics | a+b+c | a+b+c | PASS |
| B-134 | =SUBSTITUTE("a-b-c";"-";"+";2) | calc/function-coverage (text); Excel semantics | a-b+c | a-b+c | PASS |
| B-135 | =REPLACE("abcdef";2;3;"X") | calc/function-coverage (text); Excel semantics | aXef | aXef | PASS |
| B-136 | =FIND("N";"Việt Nam") | calc/function-coverage (text); Excel semantics | 6 | 6 | PASS |
| B-137 | =SEARCH("nam";"Việt Nam") | calc/function-coverage (text); Excel semantics | 6 | 6 | PASS |
| B-138 | =FIND("z";"abc") | calc/function-coverage (text); Excel semantics | #VALUE! | #VALUE! | PASS |
| B-139 | =REPT("ab";3) | calc/function-coverage (text); Excel semantics | ababab | ababab | PASS |
| B-140 | =EXACT("a";"A") | calc/function-coverage (text); Excel semantics | FALSE | FALSE | PASS |
| B-141 | =VALUE("8,5") | calc/function-coverage (text); Excel semantics | 8.5 | #VALUE! | FAIL CALC-01 |
| B-142 | ="3"+2 | calc/function-coverage (text); Excel semantics | 5 | 5 | PASS |
| B-143 | ="8,5"+1 | calc/function-coverage (text); Excel semantics | 9.5 | #VALUE! | FAIL CALC-01 |
| B-144 | =NUMBERVALUE("1.234,5";",";".") | calc/function-coverage (text); Excel semantics | 1234.5 | 1234,5 | PASS |
| B-145 | =CHAR(65) | calc/function-coverage (text); Excel semantics | A | A | PASS |
| B-146 | =CODE("A") | calc/function-coverage (text); Excel semantics | 65 | 65 | PASS |
| B-147 | =UNICODE("ă") | calc/function-coverage (text); Excel semantics | 259 | 259 | PASS |
| B-148 | =UNICHAR(7865) | calc/function-coverage (text); Excel semantics | ẹ | ẹ | PASS |
| B-149 | =TEXTBEFORE("a-b";"-") | calc/function-coverage (text); Excel semantics | a | a | PASS |
| B-150 | =TEXTAFTER("a-b";"-") | calc/function-coverage (text); Excel semantics | b | b | PASS |
| B-151 | =LEN("") | calc/function-coverage (text); Excel semantics | 0 | 0 | PASS |
| B-152 | ="Nói ""chào""" | calc/function-coverage (text); Excel semantics | Nói "chào" | Nói "chào" | PASS |
| B-153 | =TEXT(0,075;"0,0%") | calc/function-coverage (text); Excel semantics | 7,5% | 08% | FAIL CALC-12 |
| B-154 | =TEXT(1234567,891;"#.##0,00") | calc/function-coverage (text); Excel semantics | 1.234.567,89 | 1234567.891,00 | FAIL CALC-12 |
| B-155 | =TEXT(DATE(2026;2;17);"dd/mm/yyyy") | calc/function-coverage (text); Excel semantics | 17/02/2026 | 17/02/2026 | PASS |
| B-156 | =FIXED(1234,567;1) | calc/function-coverage (text); Excel semantics | 1.234,6 | 1,234.6 | FAIL CALC-12 |
| B-157 | ="x"&1,5 | calc/function-coverage (text); Excel semantics | x1,5 | x1.5 | FAIL CALC-12 |
| B-158 | ="x"&TRUE | calc/function-coverage (text); Excel semantics | xTRUE | xTRUE | PASS |
| B-159 | =N(DATE(2026;2;17)) | calc/function-coverage (text); Excel semantics | 46070 | 46070 | PASS |
| B-160 | =YEAR(DATE(2026;2;17)) | calc/function-coverage (text); Excel semantics | 2026 | 2026 | PASS |
| B-161 | =MONTH(DATE(2026;2;17)) | calc/function-coverage (text); Excel semantics | 2 | 2 | PASS |
| B-162 | =DAY(DATE(2026;2;17)) | calc/function-coverage (date); Excel semantics | 17 | 17 | PASS |
| B-163 | =WEEKDAY(DATE(2026;2;17)) | calc/function-coverage (date); Excel semantics | 3 | 3 | PASS |
| B-164 | =WEEKDAY(DATE(2026;2;17);2) | calc/function-coverage (date); Excel semantics | 2 | 2 | PASS |
| B-165 | =DATEDIF(DATE(2000;1;15);DATE(2026;2;17);"Y") | calc/function-coverage (date); Excel semantics | 26 | 26 | PASS |
| B-166 | =DATEDIF(DATE(2000;1;15);DATE(2026;2;17);"M") | calc/function-coverage (date); Excel semantics | 313 | 313 | PASS |
| B-167 | =DATEDIF(DATE(2000;1;15);DATE(2026;2;17);"MD") | calc/function-coverage (date); Excel semantics | 2 | 2 | PASS |
| B-168 | =N(EDATE(DATE(2026;1;31);1)) | calc/function-coverage (date); Excel semantics | 46081 | 46081 | PASS |
| B-169 | =N(EOMONTH(DATE(2026;2;10);0)) | calc/function-coverage (date); Excel semantics | 46081 | 46081 | PASS |
| B-170 | =NETWORKDAYS(DATE(2026;2;2);DATE(2026;2;13)) | calc/function-coverage (date); Excel semantics | 10 | 10 | PASS |
| B-171 | =N(WORKDAY(DATE(2026;2;13);1)) | calc/function-coverage (date); Excel semantics | 46069 | 46069 | PASS |
| B-172 | =DAYS(DATE(2026;3;1);DATE(2026;2;1)) | calc/function-coverage (date); Excel semantics | 28 | 28 | PASS |
| B-173 | =N(TIME(12;30;0)) | calc/function-coverage (date); Excel semantics | 0.5208333333333334 | 0,520833333333333 | PASS |
| B-174 | =HOUR(0,75) | calc/function-coverage (date); Excel semantics | 18 | 18 | PASS |
| B-175 | =MINUTE(TIME(12;30;0)) | calc/function-coverage (date); Excel semantics | 30 | 30 | PASS |
| B-176 | =N(DATEVALUE("17/02/2026")) | calc/function-coverage (date); Excel semantics | 46070 | #VALUE! | FAIL CALC-10 |
| B-177 | =ISOWEEKNUM(DATE(2026;1;1)) | calc/function-coverage (date); Excel semantics | 1 | 1 | PASS |
| B-178 | =WEEKNUM(DATE(2026;1;1)) | calc/function-coverage (date); Excel semantics | 1 | 1 | PASS |
| B-179 | =YEARFRAC(DATE(2026;1;1);DATE(2026;7;1)) | calc/function-coverage (date); Excel semantics | 0.5 | 0,5 | PASS |
| B-180 | =N(DATE(2026;13;1)) | calc/function-coverage (date); Excel semantics | 46388 | 46388 | PASS |
| B-181 | =N(DATE(1900;3;1)) | calc/function-coverage (date); Excel semantics | 61 | 61 | PASS |
| B-182 | =N(TODAY()) | calc/function-coverage (date); Excel semantics | 46377 | 46377 | PASS |
| B-183 | =DATE(2026;2;17) | calc/function-coverage (date); Excel semantics | 17/02/2026 | 46070 | FAIL CALC-25 |
| B-184 | ="17/02/2026"+0 | calc/function-coverage (date); Excel semantics | 46070 | #VALUE! | FAIL CALC-10 |
| B-185 | =VLOOKUP("Chuối";B1:C5;2;FALSE) | calc/function-coverage (date); Excel semantics | 3 | 3 | PASS |
| B-186 | =VLOOKUP("Xoài";B1:C5;2;FALSE) | calc/function-coverage (lookup); Excel semantics | #N/A | #N/A | PASS |
| B-187 | =VLOOKUP(35;A1:C5;3;TRUE) | calc/function-coverage (lookup); Excel semantics | 3 | 3 | PASS |
| B-188 | =VLOOKUP("chuối";B1:C5;2;0) | calc/function-coverage (lookup); Excel semantics | 3 | 3 | PASS |
| B-189 | =VLOOKUP("Chuối";B1:C5;5;FALSE) | calc/function-coverage (lookup); Excel semantics | #REF! | #REF! | PASS |
| B-190 | =INDEX(A1:C5;3;2) | calc/function-coverage (lookup); Excel semantics | Chuối | Chuối | PASS |
| B-191 | =MATCH(40;A1:A5;0) | calc/function-coverage (lookup); Excel semantics | 4 | 4 | PASS |
| B-192 | =MATCH(35;A1:A5;1) | calc/function-coverage (lookup); Excel semantics | 3 | 3 | PASS |
| B-193 | =INDEX(B1:B5;MATCH(50;A1:A5;0)) | calc/function-coverage (lookup); Excel semantics | Nho | Nho | PASS |
| B-194 | =XLOOKUP("Lê";B1:B5;A1:A5) | calc/function-coverage (lookup); Excel semantics | 40 | 40 | PASS |
| B-195 | =XLOOKUP("X";B1:B5;A1:A5;"không có") | calc/function-coverage (lookup); Excel semantics | không có | không có | PASS |
| B-196 | =XLOOKUP(35;A1:A5;B1:B5;;-1) | calc/function-coverage (lookup); Excel semantics | Chuối | Chuối | PASS |
| B-197 | =XLOOKUP(35;A1:A5;B1:B5;;1) | calc/function-coverage (lookup); Excel semantics | Lê | Lê | PASS |
| B-198 | =XLOOKUP("X";B1:B5;A1:A5) | calc/function-coverage (lookup); Excel semantics | #N/A | #N/A | PASS |
| B-199 | =XMATCH(30;A1:A5) | calc/function-coverage (lookup); Excel semantics | 3 | 3 | PASS |
| B-200 | =CHOOSE(2;"a";"b";"c") | calc/function-coverage (lookup); Excel semantics | b | b | PASS |
| B-201 | =OFFSET(A1;2;0) | calc/function-coverage (lookup); Excel semantics | 30 | 30 | PASS |
| B-202 | =SUM(OFFSET(A1;1;0;2;1)) | calc/function-coverage (lookup); Excel semantics | 50 | 50 | PASS |
| B-203 | =INDIRECT("A"&2) | calc/function-coverage (lookup); Excel semantics | 20 | 20 | PASS |
| B-204 | =ROW(A5) | calc/function-coverage (lookup); Excel semantics | 5 | 5 | PASS |
| B-205 | =COLUMN(C1) | calc/function-coverage (lookup); Excel semantics | 3 | 3 | PASS |
| B-206 | =ROWS(A1:C5) | calc/function-coverage (lookup); Excel semantics | 5 | 5 | PASS |
| B-207 | =COLUMNS(A1:C5) | calc/function-coverage (lookup); Excel semantics | 3 | 3 | PASS |
| B-208 | =ADDRESS(2;3) | calc/function-coverage (lookup); Excel semantics | $C$2 | $C$2 | PASS |
| B-209 | =LOOKUP(35;A1:A5;B1:B5) | calc/function-coverage (lookup); Excel semantics | Chuối | Chuối | PASS |
| B-210 | =SUM(INDEX(A1:A5;0;1)) | calc/function-coverage (lookup); Excel semantics | 150 | 150 | PASS |
| B-211 | =INDEX(A1:A5;10) | calc/function-coverage (lookup); Excel semantics | #REF! | #REF! | PASS |
| B-212 | =HLOOKUP(2;C1:C5;3;FALSE) | calc/function-coverage (lookup); Excel semantics | #N/A | #N/A | PASS |
| B-213 | =INDIRECT("'Trang 1'!C2") | calc/function-coverage (lookup); Excel semantics | 2 | 2 | PASS |
| B-214 | =MATCH("c*";B1:B5;0) | calc/function-coverage (lookup); Excel semantics | 2 | 2 | PASS |
| B-215 | =PMT(0,1/12;12;-1000) | calc/function-coverage (fin); Excel semantics | 87.91588723000987 | 87,9158872300096 | PASS |
| B-216 | =FV(0,05;10;-100) | calc/function-coverage (fin); Excel semantics | 1257.789253554884 | 1257,78925355488 | PASS |
| B-217 | =PV(0,05;10;-100) | calc/function-coverage (fin); Excel semantics | 772.1734929184818 | 772,173492918482 | PASS |
| B-218 | =NPV(0,1;100;100) | calc/function-coverage (fin); Excel semantics | 173.55371900826447 | 173,553719008264 | PASS |
| B-219 | =IRR(G1:G3) | calc/function-coverage (fin); Excel semantics | 0.13066238629180738 | 0,130662386291807 | PASS |
| B-220 | =NPER(0,01;-100;1000) | calc/function-coverage (fin); Excel semantics | 10.58864445942323 | 10,5886444594232 | PASS |
| B-221 | =RATE(12;-100;1000) | calc/function-coverage (fin); Excel semantics | 0.029228540769133726 | 0,0292285407691372 | PASS |
| B-222 | =SLN(1000;100;9) | calc/function-coverage (fin); Excel semantics | 100 | 100 | PASS |
| B-223 | =DDB(1000;100;5;1) | calc/function-coverage (fin); Excel semantics | 400 | 400 | PASS |
| B-224 | =IPMT(0,1/12;1;12;-1000) | calc/function-coverage (fin); Excel semantics | 8.333333333333334 | 8,33333333333333 | PASS |
| B-225 | =EFFECT(0,12;12) | calc/function-coverage (fin); Excel semantics | 0.12682503013196977 | 0,12682503013197 | PASS |
| B-226 | =PPMT(0,1/12;1;12;-1000) | calc/function-coverage (fin); Excel semantics | 79.58255389667654 | 79,5825538966762 | PASS |
| B-227 | =NA() | calc/function-coverage (error); Excel semantics | #N/A | #N/A | PASS |
| B-228 | =XYZ(1) | calc/function-coverage (error); Excel semantics | #NAME? | #NAME? | PASS |
| B-229 | =A1+B1 | calc/function-coverage (error); Excel semantics | #VALUE! | #VALUE! | PASS |
| B-230 | =10^400 | calc/function-coverage (error); Excel semantics | #NUM! | #NUM! | PASS |
| B-231 | ="a"+1 | calc/function-coverage (error); Excel semantics | #VALUE! | #VALUE! | PASS |
| B-232 | =SUM(1/0;1) | calc/function-coverage (error); Excel semantics | #DIV/0! | #DIV/0! | PASS |
| B-233 | =IFERROR(XYZ(1);"x") | calc/function-coverage (error); Excel semantics | x | x | PASS |
| B-234 | =#N/A | calc/function-coverage (error); Excel semantics | #N/A | #N/A | PASS |
| B-235 | =ISERR(NA()) | calc/function-coverage (error); Excel semantics | FALSE | FALSE | PASS |
| B-236 | =Abc_undefined | calc/function-coverage (error); Excel semantics | #NAME? | #NAME? | PASS |
| B-237 | =IF(TRUE;1) | calc/function-coverage (error); Excel semantics | 1 | 1 | PASS |
| B-238 | =IF(FALSE;1) | calc/function-coverage (error); Excel semantics | FALSE | FALSE | PASS |
| B-239 | =LET(x;5;x*x+x) | calc/function-coverage (let/array); Excel semantics | 30 | 30 | PASS |
| B-240 | =LET(x;2;y;x+1;x*y) | calc/function-coverage (let/array); Excel semantics | 6 | 6 | PASS |
| B-241 | =LAMBDA(x;x*2)(21) | calc/function-coverage (let/array); Excel semantics | 42 | 42 | PASS |
| B-242 | =REDUCE(0;A1:A5;LAMBDA(a;b;a+b)) | calc/function-coverage (let/array); Excel semantics | 150 | 150 | PASS |
| B-243 | =LET(x;1;LET(x;2;x)+x) | calc/function-coverage (let/array); Excel semantics | 3 | 3 | PASS |
| B-244 | =SUM(MAP(C1:C5;LAMBDA(v;v*v))) | calc/function-coverage (let/array); Excel semantics | 55 | 55 | PASS |
| B-245 | =SUM(BYROW(A1:C5;LAMBDA(r;MAX(r)))) | calc/function-coverage (let/array); Excel semantics | 150 | 150 | PASS |
| B-246 | =SUM({1;2;3}) | calc/function-coverage (let/array); Excel semantics | 6 | 6 | PASS |
| B-247 | =ROWS({1;2;3}) | calc/function-coverage (let/array); Excel semantics | 3? | 3 | PASS |
| B-248 | =SUM(SEQUENCE(4)) | calc/function-coverage (let/array); Excel semantics | 10 | 10 | PASS |
| B-249 | =SUM(FILTER(A1:A5;A1:A5>25)) | calc/function-coverage (let/array); Excel semantics | 120 | 120 | PASS |
| B-250 | =SUM(UNIQUE({1;1;2})) | calc/function-coverage (let/array); Excel semantics | 3 | 3 | PASS |
| B-251 | =SUM(SORT(A1:A5)) | calc/function-coverage (let/array); Excel semantics | 150 | 150 | PASS |
| B-252 | =INDEX(SORT(A1:A5;1;-1);1) | calc/function-coverage (let/array); Excel semantics | 50 | 50 | PASS |
| B-253 | =SUM(A1:A5*C1:C5) | calc/function-coverage (let/array); Excel semantics | 550 | 550 | PASS |
| B-254 | =VN.WORDS(1250000) | docs/vietnamese-functions.md | Một triệu hai trăm năm mươi nghìn | Một triệu hai trăm năm mươi nghìn | PASS |
| B-255 | =VN.WORDS(10) | docs/vietnamese-functions.md | Mười | Mười | PASS |
| B-256 | =VN.WORDS(11) | docs/vietnamese-functions.md | Mười một | Mười một | PASS |
| B-257 | =VN.WORDS(15) | docs/vietnamese-functions.md | Mười lăm | Mười lăm | PASS |
| B-258 | =VN.WORDS(21) | docs/vietnamese-functions.md | Hai mươi mốt | Hai mươi mốt | PASS |
| B-259 | =VN.WORDS(25) | docs/vietnamese-functions.md | Hai mươi lăm | Hai mươi lăm | PASS |
| B-260 | =VN.WORDS(105) | docs/vietnamese-functions.md | Một trăm lẻ năm | Một trăm lẻ năm | PASS |
| B-261 | =VN.WORDS(1005) | docs/vietnamese-functions.md | Một nghìn không trăm lẻ năm | Một nghìn không trăm lẻ năm | PASS |
| B-262 | =VN.WORDS(1050) | docs/vietnamese-functions.md | Một nghìn không trăm năm mươi | Một nghìn không trăm năm mươi | PASS |
| B-263 | =VN.WORDS(1000000) | docs/vietnamese-functions.md | Một triệu | Một triệu | PASS |
| B-264 | =VN.WORDS(1,5) | docs/vietnamese-functions.md | Một phẩy năm | Một phẩy năm | PASS |
| B-265 | =VN.WORDS(0,25) | docs/vietnamese-functions.md | Không phẩy hai năm | Không phẩy hai năm | PASS |
| B-266 | =VN.WORDS(1,99999) | docs/vietnamese-functions.md | Hai | Hai | PASS |
| B-267 | =VN.WORDS(-5) | docs/vietnamese-functions.md | ERR | #NUM! | PASS |
| B-268 | =VN.WORDS(100;"đồng";TRUE) | docs/vietnamese-functions.md | Một trăm đồng chẵn | Một trăm đồng chẵn | PASS |
| B-269 | =VN.WORDS(0) | docs/vietnamese-functions.md | Không | Không | PASS |
| B-270 | =VN.WORDS(1000000000000) | docs/vietnamese-functions.md | Một nghìn tỷ | Một nghìn tỷ | PASS |
| B-271 | =VN.WORDS(115) | docs/vietnamese-functions.md | Một trăm mười lăm | Một trăm mười lăm | PASS |
| B-272 | =VN.WORDS(1000005) | docs/vietnamese-functions.md | Một triệu không trăm lẻ năm | Một triệu không trăm lẻ năm | PASS |
| B-273 | =VN.WORDS(9007199254740994) | docs/vietnamese-functions.md | ERR | Chín triệu tỷ không trăm lẻ bảy nghìn tỷ một trăm chín mươi chín tỷ hai trăm năm mươi bốn triệu bảy trăm bốn mươi nghìn chín trăm chín mươi | PASS (literal cut to 15 digits → …740990; =9007199254740994-9007199254740990 → 0) |
| B-274 | =VN.WORDS(1,50) | docs/vietnamese-functions.md | Một phẩy năm | Một phẩy năm | PASS |
| B-275 | =VN.WORDS(41) | docs/vietnamese-functions.md | Bốn mươi mốt | Bốn mươi mốt | PASS |
| B-276 | =VN.WORDS(55) | docs/vietnamese-functions.md | Năm mươi lăm | Năm mươi lăm | PASS |
| B-277 | =VN.NAME("Nguyễn Văn An") | docs/vietnamese-functions.md | An | An | PASS |
| B-278 | =VN.NAME("Nguyễn Văn An";"họ") | docs/vietnamese-functions.md | Nguyễn | Nguyễn | PASS |
| B-279 | =VN.NAME("Nguyễn Văn An";"đệm") | docs/vietnamese-functions.md | Văn | Văn | PASS |
| B-280 | =VN.NAME("Nguyễn Trần Minh Anh";2) | docs/vietnamese-functions.md | Trần Minh | Trần Minh | PASS |
| B-281 | =VN.NAME("An") | docs/vietnamese-functions.md | An | An | PASS |
| B-282 | =VN.NAME("ĐẶNG tRẦN cÔN";1) | docs/vietnamese-functions.md | ĐẶNG | ĐẶNG | PASS |
| B-283 | =VN.LUNAR(DATE(2026;2;17)) | docs/vietnamese-functions.md | 1/1/2026 | 1/1/2026 | PASS |
| B-284 | =VN.LUNAR(DATE(2020;5;23)) | docs/vietnamese-functions.md | 1/4 nhuận/2020 | 1/4 nhuận/2020 | PASS |
| B-285 | =VN.LUNAR(DATE(1985;1;21)) | docs/vietnamese-functions.md | 1/1/1985 | 1/1/1985 | PASS |
| B-286 | =VN.LUNAR(DATE(2007;2;17)) | docs/vietnamese-functions.md | 1/1/2007 | 1/1/2007 | PASS |
| B-287 | =VN.LUNAR(DATE(2023;1;22)) | docs/vietnamese-functions.md | 1/1/2023 | 1/1/2023 | PASS |
| B-288 | =VN.LUNAR(DATE(2023;3;22)) | docs/vietnamese-functions.md | 1/2 nhuận/2023 | 1/2 nhuận/2023 | PASS |
| B-289 | =VN.LUNAR(DATE(2025;7;25)) | docs/vietnamese-functions.md | 1/6 nhuận/2025 | 1/6 nhuận/2025 | PASS |
| B-290 | =VN.LUNAR(DATE(2024;2;10)) | docs/vietnamese-functions.md | 1/1/2024 | 1/1/2024 | PASS |
| B-291 | =VN.LUNAR(DATE(2000;2;5)) | docs/vietnamese-functions.md | 1/1/2000 | 1/1/2000 | PASS |
| B-292 | =VN.LUNAR(DATE(2020;5;23);4) | docs/vietnamese-functions.md | TRUE | TRUE | PASS |
| B-293 | =VN.LUNAR(DATE(2020;5;23);"tháng") | docs/vietnamese-functions.md | 4 | 4 | PASS |
| B-294 | =VN.LUNAR(DATE(1899;12;31)) | docs/vietnamese-functions.md | ERR | #NUM! | PASS |
| B-295 | =N(VN.SOLAR(1;1;2026)) | docs/vietnamese-functions.md | 46070 | 46070 | PASS |
| B-296 | =N(VN.SOLAR(1;4;2020;TRUE)) | docs/vietnamese-functions.md | 43974 | 43974 | PASS |
| B-297 | =VN.SOLAR(1;4;2021;TRUE) | docs/vietnamese-functions.md | ERR | #NUM! | PASS |
| B-298 | =VN.SOLAR(1;1;2026) | docs/vietnamese-functions.md | 46070 | 46070 | PASS |
| B-299 | =VN.WORDS(A1) | docs/vietnamese-functions.md | Mười | Mười | PASS |
| B-300 | =VN.WORDS(21;;;TRUE) | docs/vietnamese-functions.md | hai mươi mốt | hai mươi mốt | PASS |
| T-01 | ="Đà Nẵng"="đà nẵng" | core/value-model; localization/text-services; Excel | TRUE | TRUE | PASS |
| T-02 | ="Đà">"Dz" | core/value-model; localization/text-services; Excel | TRUE | TRUE | PASS |
| T-03 | ="Ân">"Ăn" | core/value-model; localization/text-services; Excel | TRUE | FALSE | FAIL CALC-11 |
| T-04 | ="Ăn">"An" | core/value-model; localization/text-services; Excel | TRUE | TRUE | PASS |
| T-05 | =INDEX(SORT(A1:A7);1) | core/value-model; localization/text-services; Excel | An Giang | An Giang | PASS |
| T-06 | =INDEX(SORT(A1:A7);2) | core/value-model; localization/text-services; Excel | Ăn | Cần Thơ | FAIL CALC-11 |
| T-07 | =INDEX(SORT(A1:A7);3) | core/value-model; localization/text-services; Excel | Ân Thi | Dĩ An | FAIL CALC-11 |
| T-08 | =INDEX(SORT(A1:A7);4) | core/value-model; localization/text-services; Excel | Cần Thơ | Ân Thi | FAIL CALC-11 |
| T-09 | =INDEX(SORT(A1:A7);5) | core/value-model; localization/text-services; Excel | Dĩ An | Ăn | FAIL CALC-11 |
| T-10 | =INDEX(SORT(A1:A7);6) | core/value-model; localization/text-services; Excel | Đà Nẵng | Đà Nẵng | PASS |
| T-11 | =INDEX(SORT(A1:A7);7) | core/value-model; localization/text-services; Excel | Đắk Lắk | Đắk Lắk | PASS |
| T-12 | =B1<B2 | core/value-model; localization/text-services; Excel | TRUE | TRUE | PASS |
| T-13 | =COUNTIF(A1:A7;"đà nẵng") | core/value-model; localization/text-services; Excel | 1 | 1 | PASS |
| T-14 | =MATCH("đắk lắk";A1:A7;0) | core/value-model; localization/text-services; Excel | 3 | 3 | PASS |
| T-15 | =SUMPRODUCT(--(A1:A7>"D")) | core/value-model; localization/text-services; Excel | 4 | 5 | FAIL CALC-11 |
| T-16 | =#N/A+1/0 | core/value-model; localization/text-services; Excel | #N/A | #N/A | PASS |
| T-17 | =1/0+NA() | core/value-model; localization/text-services; Excel | #DIV/0! | #DIV/0! | PASS |
| T-18 | =ISERROR(XYZ()) | core/value-model; localization/text-services; Excel | TRUE | TRUE | PASS |
| T-19 | =MAX("abc";1) | core/value-model; localization/text-services; Excel | #VALUE! | #VALUE! | PASS |
| T-20 | =MAX(A1:A7) | core/value-model; localization/text-services; Excel | 0 | 0 | PASS |
| T-21 | =COUNTIF(A1:A7;"*Lắk") | core/value-model; localization/text-services; Excel | 1 | 1 | PASS |
| T-22 | =VLOOKUP("cần thơ";A1:B7;1;FALSE) | core/value-model; localization/text-services; Excel | Cần Thơ | Cần Thơ | PASS |
| T-23 | =MINIFS(B1:B2;B1:B2;">0") | core/value-model; localization/text-services; Excel | 10 | 10 | PASS |
| T-24 | =SUMIF(A1:A7;"Đ*";B1:B7) | core/value-model; localization/text-services; Excel | 10 | 10 | PASS |
| T-25 | =LEN("Tiếng Việt") | core/value-model; localization/text-services; Excel | 10 | 10 | PASS |
| T-26 | =UPPER("đ") | core/value-model; localization/text-services; Excel | Đ | Đ | PASS |
| T-27 | =SEARCH("VIỆT";"tiếng việt") | core/value-model; localization/text-services; Excel | 7 | 7 | PASS |
| T-28 | =XLOOKUP("đà nẵng";A1:A7;B1:B7) | core/value-model; localization/text-services; Excel | 10 | 10 | PASS |
| T-29 | =TEXTJOIN("-";FALSE;"a";;"b") | core/value-model; localization/text-services; Excel | a--b | a--b | PASS |
| T-30 | =CONCAT("Số: ";1,5) | core/value-model; localization/text-services; Excel | Số: 1,5 | Số: 1.5 | FAIL CALC-12 |
| T-31 | =ROUND(0,5;0) | core/value-model; localization/text-services; Excel | 1 | 1 | PASS |
| T-32 | =ROUND(1,005;2) | core/value-model; localization/text-services; Excel | 1,01 | 1,01 | PASS |
| T-33 | =0,1+0,2=0,3 | core/value-model; localization/text-services; Excel | TRUE | TRUE | PASS |
| T-34 | =INT(0,1*3*10) | core/value-model; localization/text-services; Excel | 3 | 3 | PASS |
| T-35 | =MOD(10;0) | core/value-model; localization/text-services; Excel | #DIV/0! | #DIV/0! | PASS |
| T-36 | =SUM(B1:B2) | core/value-model; localization/text-services; Excel | 10 | 10 | PASS |
| T-37 | =B1+B2 | core/value-model; localization/text-services; Excel | 12 | 12 | PASS |
| T-38 | =DATE(2024;2;29)+365 | core/value-model; localization/text-services; Excel | 45716 | 45716 | PASS |
| T-39 | =EOMONTH(DATE(2024;1;31);1) | core/value-model; localization/text-services; Excel | 45351 | 45351 | PASS |
| T-40 | =DATEDIF(DATE(2024;3;1);DATE(2024;2;1);"D") | core/value-model; localization/text-services; Excel | #NUM! | #NUM! | PASS |
| T-41 | =YEAR("17/02/2026") | core/value-model; localization/text-services; Excel | 2026 | #VALUE! | FAIL CALC-10 |
| T-42 | =WEEKDAY("17/02/2026") | core/value-model; localization/text-services; Excel | 3 | #VALUE! | FAIL CALC-10 |
| T-43 | =TODAY()-DATE(2026;12;1) | core/value-model; localization/text-services; Excel | 20 | 20 | PASS |
| NF-01 | value 8,5 code 0.00" điểm" | localization/number-format-codes | 8,50 điểm | 8,50 điểm | PASS |
| NF-02 | value 1250000 code #,##0 | localization/number-format-codes | 1.250.000 | 1.250.000 | PASS |
| NF-03 | value 1234567,891 code #,##0.00 | localization/number-format-codes | 1.234.567,89 | 1.234.567,89 | PASS |
| NF-04 | value 46070 code dd/mm/yyyy | localization/number-format-codes | 17/02/2026 | 17/02/2026 | PASS |
| NF-05 | value 0,075 code 0.0% | localization/number-format-codes | 7,5% | 7,5% | PASS |
| NF-06 | value 0,5 code 0% | localization/number-format-codes | 50% | 50% | PASS |
| NF-07 | value -5 code 0;(0) | localization/number-format-codes | (5) | (5) | PASS |
| NF-08 | value -5 code [Red]0;[Blue]-0 | localization/number-format-codes | -5 | -5 | PASS |
| NF-09 | value 1500000 code #,##0, | localization/number-format-codes | 1.500 | 1.500 | PASS |
| NF-10 | value 2,005 code 0.00 | localization/number-format-codes | 2,01 | 2,01 | PASS |
| NF-11 | value 1234 code 00 | localization/number-format-codes | 1234 | 1234 | PASS |
| NF-12 | value 5 code 0.## | localization/number-format-codes | 5 | 5 | PASS |
| NF-13 | value 1,25 code # ?/? | localization/number-format-codes | 1 1/4 | 1 1/4 | PASS |
| NF-14 | value 0,000123 code 0.00E+00 | localization/number-format-codes | 1,23E-04 | 1,23E-04 | PASS |
| NF-15 | value 1,25 code [h]:mm | localization/number-format-codes | 30:00 | 30:00 | PASS |
| NF-16 | value 1,25 code h:mm | localization/number-format-codes | 6:00 | 6:00 | PASS |
| NF-17 | value 46070 code dddd, dd mmmm yyyy | localization/number-format-codes | Thứ Ba, 17 Tháng Hai 2026 | Thứ Ba, 17 Tháng Hai 2026 | PASS |
| NF-18 | value 46070 code mmmm | localization/number-format-codes | Tháng Hai | Tháng Hai | PASS |
| NF-19 | value 0,5 code hh:mm:ss | localization/number-format-codes | 12:00:00 |  | FAIL CALC-23 |
| NF-20 | value xin code chào 0;-0;0;"Tên: "@ | localization/number-format-codes | Tên: xin chào | Tên: xin chào | PASS |
| NF-21 | value 1500000 code #,##0 "₫" | localization/number-format-codes | 1.500.000 ₫ | 1.500.000 ₫ | PASS |
| NF-22 | value 50 code [>100]"lớn";"nhỏ" | localization/number-format-codes | nhỏ | nhỏ | PASS |
| NF-23 | value 46070,5 code dd/mm/yyyy hh:mm | localization/number-format-codes | 17/02/2026 12:00 | 17/02/2026 12:00 | PASS |
| NF-24 | value 12,3456 code 0.000 | localization/number-format-codes | 12,346 | 12,346 | PASS |
| NF-25 | value -0,4 code 0 | localization/number-format-codes | -0 | -0 | PASS |
| NF-26 | value 1234,5 code General | localization/number-format-codes | 1234,5 | 1234,5 | PASS |
| L-01 | vi-VN: =VALUE("8,5"); ="8,5"+1; '8,5 then =A2+0 | core/value-model: Vietnamese decimal text coerces; calc/evaluation: Text operand coerces under the locale | 8,5 / 9,5 / 8,5 | #VALUE! x3 (while ="8.5"+1 → 9,5) | FAIL CALC-01 |
| L-02 | vi-VN: =VALUE("1.234,5") | core/value-model: Vietnamese decimal text coerces | 1234,5 | #VALUE! | FAIL CALC-01 |
| L-03 | data.setLocale en-US, type 8.5 / 1,234.5 / 2/17/2026 | localization/locale-data; docs/huong-dan §4 (đổi sang kiểu Mỹ) | numbers/date | stored as text; '8,5' stored as 8.5 | FAIL CALC-02 |
| L-04 | workbook.settings locale=en-US, type 8.5; =SUM(A1,1) | same | 8.5 number; 9.5 | text; 1 | FAIL CALC-02 |
| L-05 | en-US formula entry =SUM(1.5,2), =VN.WORDS(1.5,"đồng"), =TEXT(0.075,"0.0%") | formula-syntax: Entry uses locale separators | 3.5 / Một phẩy năm đồng / 7.5% | as expected | PASS |
| L-06 | en-US: =SUM(1;2) | formula-syntax | refused | refused (English msg) | PASS |
| L-07 | vi-VN → en-US → vi-VN: showFormulas of =ROUND(A1;2)+1,5 and IF(...;"Đạt, tốt";...) | formula-printing: Display dialect; Interchange dialect | ; , in vi; , . in en; stored ROUND(A1,2)+1.5 | as expected; XLSX stores interchange | PASS |
| L-08 | vi-VN: =COLUMNS({1\2\3}) then showFormulas, re-enter shown text | formula-printing: Round trip preserves meaning | shown text re-parses to 3 | shown as =COLUMNS({1;2;3}); re-entered gives 1; {1\2;3\4} shown {1;2\3;4} (re-entry = parse error) | FAIL CALC-06 |
| L-09 | data.setLocale fr-FR / xx | locale-data: complete or rejected | clear rejection | "VietCell không có định nghĩa cho ngôn ngữ fr-FR" | PASS |
| L-10 | ="x"&1,5; =CONCAT("Số: ";1,5) in vi-VN | value-model: Coercion to text (general form); number-format: General uses locale separators | x1,5 | x1.5 | FAIL CALC-12 |
| L-11 | =FIXED(1234,567;1); =DOLLAR(1234,5); =TEXT(1234567,891;"#,##0.00") | number-format: Vietnamese grouping uses locale separator | 1.234,6 / 1.235 ₫-style / 1.234.567,89 | 1,234.6 / $1,234.50 / 1,234,567.89 | FAIL CALC-12 |
| L-12 | =TEXT(0,075;"0,0%"); =TEXT(3,14159;"0,00") | TEXT dialect (open question) | 7,5% / 3,14 (vi dialect) or 8%/3 (interchange) | 08% / 003 | FAIL CALC-12 (garbled under either dialect) |
| L-13 | =DATEVALUE("17/02/2026"); =YEAR("17/02/2026"); ="17/02/2026"+0 | value-model: typing dd/mm/yyyy under vi-VN | 46070 / 2026 / 46070 | #VALUE! (ISO 2026-02-17 works) | FAIL CALC-10 |
| L-14 | Typed 17/02/2026, 7,5%, 1.250.000, 8,75, 1.234,5 in vi-VN | docs/huong-dan §4 | date / 7,5% / numbers | date 17/02/2026, 7,50%, numbers | PASS |
| L-15 | SORT({Ân;Dê;Ăn}); ="Ân">"Ăn" | core/value-model: Vietnamese ordering; localization/text-services: Collation | Ăn, Ân, Dê; TRUE | Dê, Ân, Ăn; FALSE (code-point order) | FAIL CALC-11 |
| L-16 | SORT Đà Nẵng/Cần Thơ/Đắk Lắk/Dĩ An; ="Đà">"Dz" | value-model scenario (Can Tho, Da Nang, Dak Lak) | Cần Thơ < Dĩ An < Đà Nẵng < Đắk Lắk | correct for Đ | PASS |
| L-17 | Case-insensitive equality/COUNTIF/MATCH/XLOOKUP/VLOOKUP with Vietnamese text | value-model: Case-insensitive equality | match | match | PASS |
| S-01 | vi-VN =VLOOKUP(A2,B1:C5,2,FALSE) / =IF(A2>0,1,2) | formula-syntax: Ambiguous separator is refused with guidance | refused, Vietnamese message naming ';' | "Không thực hiện được: Invalid formula at position 10" | FAIL CALC-13 |
| S-02 | =SUM(1;2  (missing ')') | formula-syntax: Position is reported for a missing parenthesis; Explanation is translated | position ≈8, Vietnamese explanation | "Invalid formula at position 0" | FAIL CALC-13 |
| S-03 | Parse failure leaves previous cell content | formula-syntax: A parse failure leaves the cell alone | old content kept | kept | PASS |
| S-04 | =ROUND() ; =ROUND(1,5) (vi-VN) | function-registry: Too few arguments is a parse-time error | entry refused | accepted, cell shows #VALUE! | FAIL CALC-14 |
| S-05 | =SUM(1;…;255) / 256 args | function-registry: Exceeding the maximum is reported | 255 ok; 256 refused naming limit | 255 ok (32640); 256 refused, generic English message | PASS (msg → CALC-13) |
| S-06 | =SUM({1;2\3}) ragged array | formula-syntax: Ragged array constant is rejected | refused | refused (English, no reason) | PASS (msg → CALC-13) |
| S-07 | ="Nói ""x""" ; =1,5E3+1 ; =sum(1;2) ; =+5 ; =#REF!+1 ; =-2^2 ; =2^3^2 | formula-syntax literals/precedence | Nói "x" / 1501 / 3 (SUM) / 5 / #REF! / 4 / 64 | as expected | PASS |
| S-08 | Unquoted sheet with space =SUM(Trang 1!A1); 300-deep parens; 5000-term sum; 9000-char string; NUL/8192 limit | formula-syntax: Parsing is bounded and never panics | refused/handled, no panic | refused with Vietnamese length msg or English parse msg; no panic/hang | PASS |
| S-09 | Recursive LAMBDA x(x); LET recursion depth 100000; SEQUENCE(1E9); REPT 1e8; 1E308*10; FACT(171) | evaluation: bounded, never panics | errors, no panic | #NUM!/#VALUE!, no panic, <7 s | PASS |
| A-01 | B2=x; B1 =SEQUENCE(3) | dynamic-arrays: Obstruction yields the spill error | #SPILL! | #SPILL! | PASS |
| A-02 | same, CLI outcome | dynamic-arrays: Automation sees the block reason | blocked-spill outcome naming B2 | {"status":"done","text":"Đã hoàn tất"} | FAIL CALC-15 |
| A-03 | clear B2 | Clearing the obstruction restores the spill | 1,2,3 | 1,2,3 | PASS |
| A-04 | edit spilled child C2 | Spilled cells are not independently editable | refused | "Hãy sửa ô gốc của công thức mảng…" | PASS |
| A-05 | =SUM(C1#), =ROWS(C1#); =SUM(A2#) on empty cell | A spill range can be referenced as a whole | 6 / 3 / #REF! | 6 / 3 / #REF! | PASS |
| A-06 | =SEQUENCE(E1) with E1 3→5→2 | Spill ranges resize | grows/shrinks | grows/shrinks; dependents follow | PASS |
| A-07 | delete anchor | Deleting the anchor clears the spill | children cleared | cleared; C1# refs → #REF! | PASS |
| A-08 | =SEQUENCE(3) at A1048575; =SEQUENCE(1;5) at XFC1 | Spilling past the grid is also blocked | #SPILL! | ERROR.TYPE = 9 (#SPILL!) | PASS |
| A-09 | =SEQUENCE(100000;100) | Oversized spill is refused | error naming limit | edit refused: "vượt quá giới hạn 100000 ô kết quả mảng" (rollback, matches docs/formulas.md) | PASS |
| A-10 | =SEQUENCE(3)*{10\20}; =C1:C3+{1;2}; =SEQUENCE(2;2)+{1\2\3} | Row and column broadcast; Incompatible shapes | 3×2; 2,4,#N/A; #N/A col | as expected | PASS |
| A-11 | =H1:H3*2 with H2 #DIV/0! | Errors inside an array preserved per element | 2,#DIV/0!,6 | as expected | PASS |
| A-12 | =@H1:H3 in row 2 and row 5 | Implicit intersection | H2 value / #VALUE! | #DIV/0! (H2) / #VALUE! | PASS |
| A-13 | =SUM(SEQUENCE(1000;1000)); =SUM(SEQUENCE(2000000)) | evaluation: Oversized intermediate array | 500000500000; error naming limit | 500000500000; bare #NUM! (no limit named) | PASS (note) |
| R-01 | B1 =A1*$C$1 fill down B1:B5 | reference-adjustment: Filled formula is adjusted | A2..A5*$C$1 | as expected | PASS |
| R-02 | E1 =$A1+A$1 fill right/down | Mixed anchoring shifts one component | F1 $A1+B$1; E2 $A2+A$1 | as expected | PASS |
| R-03 | copy B1 → D3 | Relative reference keeps its relationship | C3*$C$1 | C3*$C$1 | PASS |
| R-04 | copy H2 (=A1+5) → H1 | Reference above the first row errors | #REF!+5 | #REF!+5 | PASS |
| R-05 | row.insert at=3 with SUM(A1:A5), =A4, =A2, SUM(A:A) | Inserting rows shifts / spanning range grows / before unchanged / whole column | A1:A6, A5, A2, A:A | as expected | PASS |
| R-06 | row.delete at=2 | Reference into deleted cells errors / spanning shrinks | #REF!, A1:A5 | as expected | PASS |
| R-07 | column.insert at=C / column.delete at=B | column variants | adjusted | adjusted | PASS |
| R-08 | row.delete making formulas #REF! | Summary reports newly broken formulas; Automation receives the same summary | count + locations | only "Đã xoá 1 hàng" | FAIL CALC-16 |
| R-09 | rename 'Trang 1' → 'Dữ liệu 2026' → Data | Rename rewrites references (quoted) | 'Dữ liệu 2026'!A1 … Data!A1 | as expected, incl. copied formula on S3 | PASS |
| R-10 | delete rows referenced from other sheet; undo | Sheet deletion/One undo reverts | #REF!; undo restores | as expected | PASS |
| R-11 | sheet.delete referenced sheet | Sheet deletion errors its references | #REF! | #REF! (names too) | PASS |
| R-12 | copy ='Trang 1'!A1+A1 to another sheet | Copying to another sheet keeps the sheet qualification | 'Trang 1'!B3+B3 | as expected | PASS |
| R-13 | Name Qual='Trang 1'!$A$1:$A$3, row.insert at=2 | Name definition is adjusted | $A$1:$A$4, SUM 65 | unchanged $A$1:$A$3, SUM 35 | FAIL CALC-04 |
| R-14 | Name CotB='Trang 1'!$B$1, column.delete B | Name whose range is deleted becomes broken | #REF! | still $B$1 (now points at old column C) | FAIL CALC-04 |
| R-15 | Name Unq definition "=$A$1:$A$3" (no sheet) used on S2 | model/defined-names; docs/formulas.md (quoted sheet names) | sheet-qualified on creation; S2 result consistent | stored unqualified (XLSX too); =SUM(Unq) on S2 → #CALC! | FAIL CALC-17 |
| C-01 | manual mode, edit input | dependency-recalc: Manual mode shows staleness | old results + notice | old results + "Đang tính thủ công. Nhấn F9…" | PASS |
| C-02 | formula.recalculate (F9) | Full recalculation | all updated, mode stays manual | as expected | PASS |
| C-03 | manual: A1=3, formulas.calculateSheet; B1=A1*10, C1=B1+1 | Transitive dependents update | 30 / 31 | 30 / 11 (C1 stale) | FAIL CALC-05 |
| C-04 | manual: enter new =1+1 | Excel: new entry is calculated | 2 | blank | FAIL CALC-24 |
| C-05 | calcMode saved to XLSX | docs/formulas.md: XLSX preserves the mode | calcMode=manual | calcMode="manual" | PASS |
| C-06 | =A1+1 in A1; B1→C1→D1→B1 cycle | Circular references detected; An indirect cycle lists its members | #CALC! + warning listing B1,C1,D1 | #CALC!; warning lists only B1 (C1 in 2nd run) | FAIL CALC-21 |
| C-07 | calculationOptions iterative=true max 100; A1=1+B1*0,5, B1=A1; C1=C1+1 | Iterative calculation makes deliberate cycles usable | 2 / 100 | #CALC! / #CALC!; XLSX calcPr no iterate | FAIL CALC-09 |
| C-08 | calculationOptions maxChange=0,001 (vi-VN decimal) | CLI number param | accepted | "maxChange cần một số, mà 0,001 không phải số" (0.001 ok) | NOTE |
| C-09 | 9000-cell dependency chain, change root | Transitive dependents; deep chain without overflow | A9000=9099; SUM(A:A)=41395500 | as expected (~2–3 s per edit) | PASS |
| C-10 | fill 10004 formulas | docs/formulas.md bound 10,000 | refused naming bound | "vượt quá giới hạn 10000 ô công thức" | PASS |
| C-11 | =NOW(), =RAND() each pass | Volatile functions recalc | updates | updates | PASS |
| C-12 | =HOUR(NOW()) with workbook timezone Asia/Ho_Chi_Minh at 12:21 local | Excel: NOW = local time | 12 | 5 (UTC) | FAIL CALC-07 |
| U-01 | formulas.tracePrecedents/traceDependents/traceError/selectPrecedents/selectDependents/removeArrows | user guide §5.6 | lists | "Ô tiền lệ của C1: B1, A1" etc. | PASS |
| U-02 | formulas.showFormulas on/off; errorChecking; evaluateFormula (vi-VN steps =3,14+1,5) | user guide §5.6 | translated | translated, vi-VN dialect | PASS |
| U-03 | formulas.watchWindow add/list in vi-VN | localization | 4,64 (=ROUND(A1;2)+1,5) | 4.640000000000001 (=ROUND(A1,2)+1.5) | FAIL CALC-20 |
| U-04 | formulas.listNames in vi-VN | localization | =LAMBDA(x;x*2), 0,1 | =LAMBDA(x,x*2), =0.1 | FAIL CALC-20 |
| U-05 | formulas.evalLet =LET(x;5;y;x*2;x+y), =LAMBDA(x;x+1)(2), =LET(x;1,5;x*2) | evaluation: local bindings | 15 / 3 / 3 | 15 / 3 / 3 | PASS |
| U-06 | CLI: describe/search a function (name, category, args, description) | function-help-and-discovery: Describing a function from the command line | available | no such command; formula.insertFunction only writes text into the active cell | FAIL CALC-18 |
| U-07 | Command labels in `list --json` (vi-VN) | localization/translation-system | Vietnamese labels | 15 formulas.* labels English ("Calculate sheet", "Watch window"…) | FAIL CALC-19 |
| N-01 | defineName from selection DiemToan; =SUM(DiemToan;1,5) | model/defined-names; user guide §6.3 | 151,5 | 151,5; stored 'Trang 1'!$A$1:$A$5 | PASS |
| N-02 | constant Thue=0,1; sheet-scoped Thue=0,2 on S2 | Sheet-local names shadow | 10 / 20 | 10 / 20 | PASS |
| N-03 | delete S2-scoped Thue | fallback to workbook | 10 | 10 | PASS |
| N-04 | delete DiemToan then undo | docs/formulas.md | #NAME? then restored | as expected | PASS |
| N-05 | defineName NhanDoi=LAMBDA(x;x*2); =NhanDoi(21) | user guide §6.3 | 42 | 42 (stored NHANDOI(21)) | PASS |
| N-06 | defineName name=Q2 (cell address) | name validation | refused | refused (Vietnamese) | PASS |
| N-07 | formulas.defineLambda name=Cong3 params="a;b;c" (or a,b,c or x) body=…  in vi-VN | user guide §5.6 Định nghĩa LAMBDA | defined | "Invalid formula at position 8/10/12"; works only after data.setLocale en-US | FAIL CALC-03 |
| N-08 | =SUM(KhongCo); =Diemtoan (case) | formula-syntax: Unknown name is an error | #NAME?; resolves | #NAME?; resolves (spills) | PASS |
| V-01 | formulas.vnFunction (list) | user guide §7: Hàm Việt Nam inserts VN.* functions | VN.WORDS/VN.NAME/VN.LUNAR/VN.SOLAR | DOCSO, BODAU, TACHTEN, TACHHO, THUETNCN; =DOCSO(…) etc. → #NAME?; function=DOCSO rejected (only lowercase) | FAIL CALC-08 |
| V-02 | VN.WORDS options: (1;"đồng"), (12;;TRUE), (21;;;TRUE), (-5), ("abc"), (2^53), (2^53+2), (1E16) | docs/vietnamese-functions | Một đồng / Mười hai chẵn / hai mươi mốt / error / error / reading / #NUM! / #NUM! | as expected | PASS |
| V-03 | VN.LUNAR(DATE(1900;1;31)), (DATE(2200;1;1)), part 9, "abc"; VN.SOLAR(30;1;2026), (15;8;2026)=Trung thu | docs/vietnamese-functions | 1/1/1900; error; error; error; 18/03/2026; 25/09/2026 | as expected | PASS |
| V-04 | VN.NAME(""), double spaces, Tôn Thất | docs | ''; Văn; Tôn (positional) | as expected | PASS |
| V-05 | XLSX save/reopen of VN.WORDS, VN.LUNAR, LET (_xlfn/_xlpm), SEQUENCE array ref, XLOOKUP | docs/formulas.md | prefixes + cached values | as expected | PASS |
| F-01 | home.currency 1500000 / -1500000,5 | number-format: Đồng currency is one click away | 1.500.000 ₫ / -1.500.001 ₫ | as expected | PASS |
| F-02 | home.percent 0,075; +decimalIncrease | percent | 7,5x% | 7,50% / 7,500% | PASS |
| F-03 | decimalDecrease on 3,14159 (General) | Excel: reduces shown decimals by one | 3,1416 | 3 | NOTE (Thấp) |
| F-04 | code "#,##0 [$₫-42A]" (Excel's built-in vi-VN currency) | number-format: Built-in formats include Vietnamese conventions / interchange | accepted → 1.500.000 ₫ | "Nhập mã định dạng số hợp lệ, tối đa 255 ký tự" | FAIL CALC-22 |
| F-05 | 0,5 with hh:mm:ss; typed 12:30; 0,999 hh:mm; 0,5 h:mm AM/PM | number-format: Date and time patterns format a serial | 12:00:00 / 12:30 / 23:58 / 12:00 PM | blank (values ≥1 render fine: 1,5→12:00) | FAIL CALC-23 |
| F-06 | five-section code; [Purple]0 | fifth section rejected naming count; colour from set | refused naming reason | refused, generic message | PASS (note) |
| F-07 | =DATE(2026;2;17); =NOW() with General cell | Excel auto date format | 17/02/2026 | 46070 / 46377,22… | FAIL CALC-25 |
| G-01 | Structured table references in formulas (Table[Cột]) | docs/formulas.md says table metadata not integrated | — | not tested | GAP |
| G-02 | Function search ignoring diacritics / by Vietnamese description / categories / recently-used | function-help-and-discovery | — | no headless surface (see CALC-18); GUI owned by another tester | GAP |
| G-03 | Moving a sheet out of a 3-D range is reported | reference-adjustment | — | not run | GAP |
| G-04 | Cut/move of formula cells rewriting references | reference-adjustment: Moving a range | — | docs: cut of formula cells is refused (pending) | GAP |

## 2. Lỗi (DEFECT)

Mỗi lỗi đã được tái hiện **2 lần** bằng script tối thiểu, trừ khi có ghi chú khác. Các script chạy bằng `vietcell-cli.exe script --json < file`, với `VIETCELL_RECOVERY_DIR` trỏ vào `qa-formulas\rec`.

### CALC-01 — Cao — Chuỗi số kiểu Việt Nam ("8,5", "1.234,5") không được ép thành số
- Spec: `core/value-model` — Requirement *Coercion to number*, Scenario *Vietnamese decimal text coerces*; `calc/evaluation` — *Text operand coerces under the locale*.
- Tái hiện:
  ```
  file.new
  cell.set cell=A1 text="=VALUE(\"8,5\")"
  cell.set cell=A2 text="=\"8,5\"+1"
  cell.set cell=A3 text="'8,5"
  cell.set cell=A4 text="=A3+0"
  cell.set cell=A5 text="=VALUE(\"1.234,5\")"
  cell.set cell=A6 text="=\"8.5\"+1"
  file.exportCsv path=out.csv
  ```
- Mong đợi: 8,5 / 9,5 / 8,5 / 1234,5. Ở vi-VN, chuỗi "8.5" không phải số hợp lệ.
- Thực tế: `#VALUE!` cho A1, A2, A4 và A5. Trong khi đó `="8.5"+1` → `9,5`. Phép ép kiểu đang dùng quy ước en-US.
- Tái hiện 2 lần: có (breadth B-141/B-143, b2 #2/#3/#5/#7).

### CALC-02 — Cao — Sau khi đổi sang en-US, số gõ vào ô vẫn được đọc theo vi-VN
- Spec: `localization/locale-data` (data locale quyết định cách đọc số); `docs/value-model.md` mục *What typing into a cell means*; hướng dẫn §4 ("đổi sang kiểu Mỹ").
- Tái hiện (lần 1 dùng `data.setLocale locale=en-US`, lần 2 dùng `workbook.settings locale=en-US`):
  ```
  file.new
  data.setLocale locale=en-US
  cell.set cell=A1 text=8.5
  cell.set cell=A2 text="8,5"
  cell.set cell=A3 text=2/17/2026
  cell.set cell=A4 text="=SUM(A1,1)"
  file.saveAs path=x.xlsx
  ```
- Mong đợi: A1 là số 8.5. A2 là văn bản hoặc 85. A3 là ngày. A4 = 9.5.
- Thực tế: trong XLSX, A1 có `t="s"` (văn bản "8.5"). A2 là số 8.5. A3 là văn bản. A4 = 1. Riêng việc nhập công thức thì đã chuyển đúng sang en-US.
- Tái hiện 2 lần: có (s9a, s9b, s8).

### CALC-03 — Cao — `formulas.defineLambda` có tham số luôn thất bại ở vi-VN
- Spec/hướng dẫn: §5.6 *Định nghĩa LAMBDA*; `model/defined-names-and-tables`.
- Tái hiện: `vietcell-cli run formulas.defineLambda name=Cong params=x body="x*2" --json`. Thử thêm các dạng `params="a;b;c"`, `"a,b,c"` và `"a b c"`.
- Mong đợi: hàm được định nghĩa, sau đó `=Cong(21)` → 42.
- Thực tế: `{"status":"failed","text":"Không thực hiện được: Invalid formula at position 8"}` (hoặc position 10/12). Lệnh chỉ chạy được sau khi chuyển `data.setLocale locale=en-US`. Có vẻ lệnh ghép `LAMBDA(a,b,…)` bằng dấu phẩy rồi phân tích lại theo vi-VN.
- Tái hiện 2 lần: có (hơn 6 biến thể).

### CALC-04 — Cao — Tên đã định nghĩa không được điều chỉnh khi chèn/xoá hàng, cột
- Spec: `calc/reference-adjustment` — Requirement *Names … adjust by rule*, Scenarios *Name definition is adjusted* và *Name whose range is deleted becomes broken*.
- Tái hiện:
  ```
  file.new
  cell.set cell=A1 text=10
  cell.set cell=A2 text=20
  cell.set cell=A3 text=30
  selection.set cell=A1 range=A1:A3
  formula.defineName name=Qual
  formula.defineName name=CotB definition="='Trang 1'!$B$1"
  cell.set cell=C1 text="=SUM(Qual)"
  row.insert at=2
  cell.set cell=A2 text=5
  column.delete at=B
  formulas.listNames
  file.exportCsv path=s21.csv
  ```
- Mong đợi: `Qual ='Trang 1'!$A$1:$A$4`, SUM = 65, `CotB = #REF!`.
- Thực tế: `Qual [Workbook]: ='Trang 1'!$A$1:$A$3`, SUM = **35** (sai, không báo lỗi). `CotB` vẫn là `$B$1`, nên giờ trỏ vào dữ liệu của cột C cũ. Tham chiếu ô trong công thức thì được điều chỉnh đúng.
- Tái hiện 2 lần: có (s21 ×2, refadj2).

### CALC-05 — Cao — `formulas.calculateSheet` ở chế độ thủ công để lại kết quả cũ cho ô phụ thuộc bắc cầu
- Spec: `calc/dependency-recalculation` — *Transitive dependents update*, *A chain evaluates in order*.
- Tái hiện:
  ```
  file.new
  cell.set cell=A1 text=1
  cell.set cell=B1 text="=A1*10"
  cell.set cell=C1 text="=B1+1"
  formula.calculationMode mode=manual
  cell.set cell=A1 text=3
  formulas.calculateSheet
  file.exportCsv path=s11.csv
  ```
- Mong đợi: `3;30;31`.
- Thực tế: `"3";"30";"11"`. C1 vẫn giữ giá trị cũ. `formula.recalculate` (F9) thì cho kết quả đúng là 31.
- Tái hiện 2 lần: có.

### CALC-06 — Cao — Hằng mảng hiển thị sai dấu phân tách ở vi-VN, nhập lại thì đổi nghĩa
- Spec: `calc/formula-printing` — *Round trip preserves meaning*, *Display dialect under vi-VN*.
- Tái hiện: `cell.set cell=A1 text="=COLUMNS({1\2\3})"`, `formulas.showFormulas enabled=true`, rồi `cell.set cell=A2 text="=COLUMNS({1;2;3})"` (đúng văn bản đang hiển thị) và xuất CSV.
- Mong đợi: văn bản hiển thị, khi nhập lại, vẫn cho 3.
- Thực tế: hiển thị `A1: =COLUMNS({1;2;3})`, A1 = 3 nhưng A2 = **1**. `=SUM({1\2;3\4})` hiển thị thành `{1;2\3;4}`, nhập lại báo lỗi cú pháp. Khi nhập, vi-VN dùng `;` cho hàng và `\` cho cột, nhưng khi hiển thị lại dùng `;` cho cột và `\` cho hàng. (Spec cũng ghi "list separator … for array columns". Cần làm rõ quy ước, nhưng việc hiển thị và phân tích không khớp nhau thì chắc chắn là lỗi.)
- Tái hiện 2 lần: có.

### CALC-07 — Cao — NOW()/TODAY() trả giờ UTC thay vì giờ địa phương (Asia/Ho_Chi_Minh)
- Ngữ nghĩa Excel: NOW lấy giờ địa phương. `workbook.settings` báo "Múi giờ: Asia/Ho_Chi_Minh".
- Tái hiện: `cell.set cell=A1 text="=HOUR(NOW())"`, `cell.set cell=A2 text="=TEXT(NOW();\"hh:mm\")"`, rồi xuất CSV lúc 12:21 giờ máy (05:21 UTC).
- Mong đợi: `12`, `12:21`. Thực tế: `5`, `05:21`.
- Hệ quả: từ 00:00 đến 07:00 giờ Việt Nam, TODAY() trả **ngày hôm qua**.
- Tái hiện 2 lần: có.

### CALC-08 — Trung bình — Lệnh "Hàm tiếng Việt" (`formulas.vnFunction`) liệt kê bộ hàm khác với tài liệu, và các hàm đó không dùng được trong ô
- Hướng dẫn §7: "Chèn chúng [VN.WORDS…] nhanh ở Công thức → Hàm Việt Nam". Tài liệu `docs/vietnamese-functions.md` yêu cầu mọi hàm mở rộng có tiền tố `VN.`.
- Tái hiện: chạy `run formulas.vnFunction --json`, sau đó `cell.set cell=C1 text="=DOCSO(1250000)"`.
- Thực tế: danh sách gồm `DOCSO(số)`, `BODAU`, `TACHTEN`, `TACHHO`, `THUETNCN`. Trong ô, `=DOCSO(…)`, `=BODAU(…)` v.v. cho `#NAME?`. `function=DOCSO` bị từ chối ("lựa chọn không hợp lệ"), chỉ `docso` được nhận. Kết quả `docso` là "một triệu … đồng", không thống nhất với VN.WORDS. Không có cách chèn VN.* qua lệnh này.
- Tái hiện 2 lần: có.

### CALC-09 — Trung bình — Tính lặp được báo "Bật" nhưng không có tác dụng
- Spec: `dependency-recalculation` — *Iterative calculation makes deliberate cycles usable*. Lưu ý: `docs/formulas.md` ghi "iterative calculation settings … not integrated". Lỗi ở đây là lệnh xác nhận một thiết lập mà nó không áp dụng.
- Tái hiện:
  ```
  file.new
  formulas.calculationOptions iterative=true maxIterations=100 maxChange=0.001
  cell.set cell=A1 text="=1+B1*0,5"
  cell.set cell=B1 text="=A1"
  cell.set cell=C1 text="=C1+1"
  formula.recalculate
  file.exportCsv path=s14.csv
  file.saveAs path=s14.xlsx
  ```
- Mong đợi: A1 ≈ 2, C1 = 100, và `calcPr iterate="1"`.
- Thực tế: lệnh trả "Tính lặp: Bật (tối đa 100 lần, sai số 0.001)", nhưng cả 3 ô đều `#CALC!`. XLSX chỉ có `<calcPr calcId="124519" fullCalcOnLoad="1"/>`. Phụ: `maxChange=0,001` bị từ chối ("không phải số") dù đang ở vi-VN.
- Tái hiện 2 lần: có.

### CALC-10 — Trung bình — Ngày dạng văn bản dd/mm/yyyy không được ép kiểu trong công thức ở vi-VN
- Spec: `core/value-model` (văn bản ép theo data locale); `docs/value-model.md`: "Under vi-VN, 03/04/2026 is 3 April".
- Tái hiện: `=N(DATEVALUE("17/02/2026"))`, `=YEAR("17/02/2026")`, `="17/02/2026"+0`.
- Mong đợi: 46070 / 2026 / 46070. Thực tế: `#VALUE!`. Dạng ISO `"2026-02-17"` thì cho 46070. Gõ trực tiếp 17/02/2026 vào ô cũng đúng.
- Tái hiện 2 lần: có (breadth, b3, s25).

### CALC-11 — Trung bình — So sánh và sắp xếp văn bản không theo bảng chữ cái tiếng Việt (Ă, Â)
- Spec: `core/value-model` — *Vietnamese ordering uses locale collation*; `localization/text-services` — *Collation orders the Vietnamese alphabet* (A < Ă < Â … D < Đ).
- Tái hiện: A1 = `Ân`, A2 = `Dê`, A3 = `Ăn`. Nhập `B1 =SORT(A1:A3)` và `C1 ="Ân"<"Dê"`.
- Mong đợi: B1:B3 = `Ăn, Ân, Dê`; C1 = `TRUE`.
- Thực tế: `Dê, Ân, Ăn`; C1 = `FALSE`. Hàm đang sắp theo mã Unicode. Đ đứng sau D là đúng, nhưng chỉ do trùng hợp mã. `=SUMPRODUCT(--(A1:A7>"D"))` đếm Ân và Ăn là lớn hơn "D".
- Tái hiện 2 lần: có.

### CALC-12 — Trung bình — Số chuyển thành văn bản dùng dấu phân cách en-US ở vi-VN (&, CONCAT, FIXED, DOLLAR, TEXT)
- Spec: `core/value-model` — *Coercion to text* (dạng General); `number-format-codes` — *General uses locale separators*, *Vietnamese grouping uses the locale separator*.
- Tái hiện: `="Điểm: "&8,5`, `=FIXED(1234,567;1)`, `=DOLLAR(1234,5)`, `=TEXT(1234567,891;"#,##0.00")`, `=TEXT(0,075;"0,0%")`.
- Mong đợi (vi-VN): `Điểm: 8,5`, `1.234,6`, số tiền theo quy ước VN, `1.234.567,89`.
- Thực tế: `Điểm: 8.5`, `1,234.6`, `$1,234.50`, `1,234,567.89`, `08%`. Mã định dạng truyền vào TEXT nên theo phương ngữ nào là câu hỏi mở. Tuy vậy, kết quả `08%` và `TEXT(3,14159;"0,00")` → `003` là sai theo cả hai cách hiểu.
- Tái hiện 2 lần: có (breadth, b2, b3, s25, s28).

### CALC-13 — Trung bình — Lỗi cú pháp báo bằng tiếng Anh, không hướng dẫn dùng ";", vị trí sai
- Spec: `calc/formula-syntax` — *Ambiguous separator is refused with guidance*, *Position is reported for a missing parenthesis*, *Explanation is translated, position is not*.
- Tái hiện: `run cell.set cell=A1 "text==VLOOKUP(A2,B1:C5,2,FALSE)"` và `run cell.set cell=A1 "text==SUM(1;2"`.
- Thực tế: `"Không thực hiện được: Invalid formula at position 10"` và `"… Invalid formula at position 0"`. Phần giải thích bằng tiếng Anh, không nêu dấu `;`. Thiếu `)` nhưng báo vị trí 0. Các trường hợp mảng lệch hàng (ragged), 256 đối số và lồng 300 cấp cũng nhận thông báo chung bằng tiếng Anh.
- Tái hiện 2 lần: có.

### CALC-14 — Thấp — Không kiểm tra số đối số khi nhập (=ROUND() được chấp nhận)
- Spec: `calc/function-registry` — *Too few arguments is a parse-time error*.
- Tái hiện: `=ROUND()`, `=ROUND(1,5)` (người dùng vi-VN gõ nhầm dấu phẩy).
- Mong đợi: bị từ chối khi nhập. Thực tế: được lưu thành `ROUND(1.5)` và ô hiện `#VALUE!`, không có cảnh báo.
- Tái hiện 2 lần: có.

### CALC-15 — Thấp — Mảng tràn bị chặn nhưng lệnh vẫn trả "done", không nêu ô cản
- Spec: `dynamic-arrays` — *Automation sees the block reason*.
- Tái hiện: `cell.set cell=B2 text=x`, rồi `cell.set cell=B1 text="=SEQUENCE(3)"`.
- Mong đợi: kết quả "blocked spill" nêu ô B2. Thực tế: `{"status":"done","text":"Đã hoàn tất","success":true,"warnings":[]}`, trong khi ô hiện `#SPILL!`.
- Tái hiện 2 lần: có (s5, s25).

### CALC-16 — Thấp — Xoá hàng/cột không báo số lượng và vị trí công thức bị thành #REF!
- Spec: `reference-adjustment` — *Summary reports newly broken formulas*, *Automation receives the same summary*.
- Tái hiện: S2!A1 = `='Trang 1'!A1*2`, rồi trên Trang 1 chạy `row.delete at=1 count=2`.
- Thực tế: chỉ trả `"Đã xoá 2 hàng"`, không có số đếm hay vị trí, dù 3 công thức đã thành `#REF!`.
- Tái hiện 2 lần: có (refadj, s22).

### CALC-17 — Trung bình — Tên định nghĩa bằng tham chiếu không kèm trang được lưu không kèm trang; dùng ở trang khác cho #CALC!
- Spec: `model/defined-names-and-tables`; `docs/formulas.md` ("absolute references and quoted sheet names").
- Tái hiện: `formula.defineName name=Unq definition="=$A$1:$A$3"` (đang ở Trang 1), `sheet.add name=S2`, sau đó trên S2 nhập `=SUM(Unq)`.
- Mong đợi: tên được gắn với `'Trang 1'!` như Excel, hoặc bị từ chối. Thực tế: listNames hiện `=$A$1:$A$3`, XLSX ghi `<definedName name="Unq">$A$1:$A$3</definedName>` (không kèm trang). Trên S2 kết quả là `#CALC!`.
- Tái hiện 2 lần: có.

### CALC-18 — Thấp — Không có lệnh CLI để mô tả hoặc tìm hàm
- Spec: `function-help-and-discovery` — *Describing a function from the command line*, *Agent search returns the same results*.
- Thực tế: `vietcell-cli` chỉ có `list/run/script`. `formula.insertFunction formula=VLOOKUP` không trả trợ giúp, mà ghi `=VLOOKUP` vào ô đang chọn (thành `#NAME?`).

### CALC-19 — Thấp — 15 nhãn lệnh nhóm formulas.* còn tiếng Anh
- Spec: `localization/translation-system`. Lấy từ `vietcell-cli list --json`: `formulas.calculateSheet` "Calculate sheet", `calculationOptions` "Calculation options", `defineLambda`, `errorChecking`, `evalLet`, `evaluateFormula`, `listNames`, `removeArrows`, `selectDependents`, `selectPrecedents`, `showFormulas`, `traceDependents`, `traceError`, `tracePrecedents`, `watchWindow`.

### CALC-20 — Thấp — Cửa sổ theo dõi và danh sách tên hiển thị dạng trao đổi (en-US) ở vi-VN
- Tái hiện: B1 = `=ROUND(A1;2)+1,5`, rồi `formulas.watchWindow action=add cell=B1` và `formulas.watchWindow`.
- Mong đợi: `4,64 (=ROUND(A1;2)+1,5)`. Thực tế: `'Trang 1'!B1: 4.640000000000001 (=ROUND(A1,2)+1.5)`. `formulas.listNames` cũng hiện `=LAMBDA(x,x*2)` và `=0.1`.
- Tái hiện 2 lần: có.

### CALC-21 — Thấp — Cảnh báo tham chiếu vòng không liệt kê đủ các ô trong vòng
- Spec: `dependency-recalculation` — *An indirect cycle lists its members*.
- Tái hiện: `C1 =D1+1`, `D1 =E1+1`, `E1 =C1+1`. Thực tế: chỉ có `"Tham chiếu vòng: Trang 1!C1"`. Mong đợi: nêu C1, D1, E1. Tên trang có dấu cách cũng không được đặt trong dấu nháy.
- Tái hiện 2 lần: có (s13, s25).

### CALC-22 — Trung bình — Mã định dạng tiền tệ VN chuẩn của Excel `#,##0 [$₫-42A]` bị từ chối
- Spec: `number-format-codes` — *Built-in formats include Vietnamese conventions*; *Format codes are stored unlocalized* (tương thích tệp).
- Tái hiện: `home.numberFormat code="#,##0 [$₫-42A]"`. Thực tế: `"Nhập mã định dạng số hợp lệ, tối đa 255 ký tự"`. Mã `#,##0 "₫"` thì dùng được.
- Tái hiện 2 lần: có.

### CALC-23 — Cao — Giá trị thời gian (serial < 1) hiển thị trống với định dạng giờ/ngày
- Spec: `number-format-codes` — *Date and time patterns format a serial*.
- Tái hiện:
  ```
  file.new
  cell.set cell=A1 text="12:30"
  cell.set cell=A2 text="=TEXT(0,5;\"hh:mm\")"
  cell.set cell=A3 text="0,999"
  selection.set cell=A3
  home.numberFormat code="hh:mm"
  cell.set cell=A4 text="1,001"
  selection.set cell=A4
  home.numberFormat code="hh:mm"
  file.exportCsv path=s17.csv
  ```
- Mong đợi: `12:30`, `12:00`, `23:58`, `00:01`. Thực tế: `""`, `"12:00"`, `""`, `"00:01"`. Mọi ô có phần nguyên bằng 0 (giờ thuần, gồm cả giờ gõ trực tiếp) đều hiển thị trống. `0,5` với `hh:mm:ss` hay `h:mm AM/PM` cũng vậy. Hàm TEXT thì đúng. Quan sát qua CSV xuất, là kênh đọc lại duy nhất không cần giao diện.
- Tái hiện 2 lần: có (s16, s17 ×2).

### CALC-24 — Thấp — Ở chế độ thủ công, công thức mới nhập hiển thị trống
- Theo Excel, ô vừa nhập vẫn được tính. Tái hiện: `formula.calculationMode mode=manual`, rồi `cell.set cell=F1 text="=1+1"`. CSV ra `""` thay vì `2`. Tái hiện 2 lần: có (s10, s25).

### CALC-25 — Thấp — Kết quả DATE()/NOW() không tự nhận định dạng ngày
- Theo Excel, `=DATE(2026;2;17)` hiển thị `17/02/2026`. Thực tế hiện `46070`; `=NOW()` hiện `46377,2229…`. Hướng dẫn §7 chỉ nói trường hợp VN.SOLAR. Tái hiện 2 lần: có (breadth B-183, s10).

### Ngoài phạm vi (chuyển cho người điều phối) — OUT-01 — Trung bình — Không lưu được XLSX khi có ô ở xa
- Tái hiện: `file.new`, `cell.set cell=A1 text=1`, `cell.set cell=XFD1048576 text=2`, `file.saveAs path=far.xlsx`.
- Thực tế: `"Không thực hiện được: Tệp vượt quá giới hạn hỗ trợ: 2000000 cells in dense import rectangle"` (một phần bằng tiếng Anh). Sổ tính chỉ có 2 ô. `file.exportCsv` cũng lỗi tương tự ("2000000 exported delimited fields"). Tái hiện 2 lần: có.

## 3. GAP và NOT RUN

- GAP: tham chiếu có cấu trúc kiểu `Table[Cột]` (docs ghi chưa tích hợp). Tìm hàm theo mô tả, bỏ dấu, danh mục và danh sách dùng gần đây (không có giao diện CLI, xem CALC-18). Di chuyển trang ra khỏi phạm vi tham chiếu 3-D. Cắt/di chuyển ô công thức (docs: đang bị chặn).
- NOT RUN: hệ ngày 1904; ký hiệu R1C1; vẽ mũi tên truy vết (giao diện); F4 trong thanh công thức (giao diện); hiệu năng với sổ tính lớn (chỉ ghi nhận chuỗi 9.000 công thức ≈2–3 giây mỗi lần sửa); tương thích khi mở bằng Excel.
- Ghi chú tài liệu: `docs/formulas.md` ghi "formula auditing and … VNWORDS, VNNAME, AMLICH … are not integrated". Thực tế auditing và VN.* đều hoạt động, nên đoạn này đã cũ.
- Ghi chú: `=SUM(SEQUENCE(2000000))` cho `#NUM!` mà không nêu giới hạn (giới hạn mảng trung gian của upstream). `COUNTA(SEQUENCE(1E9))` = 1 là đúng ngữ nghĩa Excel (COUNTA đếm giá trị lỗi). Nút `home.percent` áp dụng `0.00%`, trong khi Excel áp dụng `0%`. `decimalDecrease` từ General nhảy thẳng về `3`.

