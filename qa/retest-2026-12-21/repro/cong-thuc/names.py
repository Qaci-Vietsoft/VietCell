import sys; sys.path.insert(0,'py'); from harness import *; from xl import cells
L=["file.new"]
for i in range(1,6): L.append(f"cell.set cell=A{i} text={i*10}")
L+=["selection.set cell=A1 range=A1:A5",
 "formula.defineName name=DiemToan",
 'formula.defineName name=Thue definition="=0,1"',
 'formula.defineName name=NhanDoi definition="=LAMBDA(x;x*2)"',
 'cell.set cell=B1 text="=SUM(DiemToan;1,5)"',
 'cell.set cell=B2 text="=100*Thue"',
 'cell.set cell=B3 text="=NhanDoi(21)"',
 'cell.set cell=B6 text="=SUM(KhongCo)"',
 'cell.set cell=B7 text="=Diemtoan"',
 "sheet.add name=S2",
 'formula.defineName name=Thue scope=S2 definition="=0,2"',
 "sheet.activate sheet=S2",
 'cell.set cell=A1 text="=100*Thue"',
 'cell.set cell=A2 text="=SUM(DiemToan)"',
 'sheet.activate sheet="Trang 1"',
 "formulas.listNames",
 'formulas.evalLet formula="=LET(x;5;x*2)"',
 'formulas.evalLet formula="=LAMBDA(x;x+1)(2)"',
 'formulas.evalLet formula="=LET(x;1,5;y;2;x*y)"',
 "file.exportCsv path=n1.csv",
 "file.saveAs path=n1.xlsx",
 'formula.deleteName name=Thue scope=S2',
 'sheet.activate sheet=S2',
 "file.exportCsv path=n2.csv",
 'sheet.activate sheet="Trang 1"',
 'formula.deleteName name=DiemToan',
 "file.exportCsv path=n3.csv",
 "history.undo",
 "file.exportCsv path=n4.csv",
 'sheet.rename sheet="Trang 1" name="Dữ liệu"',
 "formulas.listNames",
 "file.saveAs path=n5.xlsx",
 'sheet.delete sheet="Dữ liệu"',
 "formulas.listNames",
 "file.saveAs path=n6.xlsx",
]
runv(L)
for f in ("n1","n2","n3","n4"): print(f, [r[:2] for r in read_csv(f+".csv")])
for f in ("n1","n5","n6"):
    import zipfile,re
    w=zipfile.ZipFile(Q+"\\"+f+".xlsx").read("xl/workbook.xml").decode()
    print(f, re.findall(r"<sheet [^>]*>",w), re.findall(r"<definedName[^>]*>.*?</definedName>",w))
    for sh in ("sheet1","sheet2"):
        try:
            for k,v in cells(Q+"\\"+f+".xlsx",sh).items():
                if v[0]: print(" ",sh,k,v[:2])
        except Exception as e: pass
