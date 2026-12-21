import sys; sys.path.insert(0,'py'); from harness import *; from xl import cells
L=["file.new"]
for i in range(1,6): L.append(f"cell.set cell=A{i} text={i*10}")
L+=["cell.set cell=B1 text=1","cell.set cell=C1 text=2","cell.set cell=D1 text=3",
 'cell.set cell=F1 text="=SUM(A1:D1)"','cell.set cell=F2 text="=C1"','cell.set cell=F3 text="=B1"',
 'formula.defineName name=Vung definition="=$A$1:$A$5"',
 'formula.defineName name=Mot definition="=$B$1"',
 'cell.set cell=F4 text="=SUM(Vung)"','cell.set cell=F5 text="=Mot*10"',
 "sheet.add name=S2",
 "sheet.activate sheet=S2",
 'cell.set cell=A1 text="=\'Trang 1\'!A1*2"',
 'cell.set cell=A2 text="=SUM(\'Trang 1\'!A1:A5)"',
 'cell.set cell=A3 text="=INDIRECT(\\"\'Trang 1\'!A2\\")"',
 "sheet.add name=S3",
 "sheet.activate sheet=S3",
 'cell.set cell=A1 text="=SUM(\'Trang 1:S2\'!A1)"',
 'cell.set cell=A2 text="=S2!A1"',
 "sheet.activate sheet=\"Trang 1\"",
 "column.insert at=C",
 "row.insert at=3",
 "file.saveAs path=rb1.xlsx",
 "column.delete at=B",
 "row.delete at=1 count=7",
 "file.saveAs path=rb2.xlsx",
 "formulas.listNames",
]
runv(L)
for f in ("rb1","rb2"):
    print("==",f)
    for sh in ("sheet1","sheet2","sheet3"):
        try:
            for k,v in cells(Q+"\\"+f+".xlsx",sh).items():
                if v[0]: print(" ",sh,k,v[:2])
        except Exception as e: print(sh,e)
    import zipfile,re
    w=zipfile.ZipFile(Q+"\\"+f+".xlsx").read("xl/workbook.xml").decode()
    print(re.findall(r"<definedName[^>]*>.*?</definedName>",w))
