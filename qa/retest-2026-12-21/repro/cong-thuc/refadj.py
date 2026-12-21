import sys; sys.path.insert(0,'py'); from harness import *; from xl import cells
L=["file.new"]
for i in range(1,6): L.append(f"cell.set cell=A{i} text={i*10}")
L+=["cell.set cell=C1 text=2",
 'cell.set cell=B1 text="=A1*$C$1"',
 "edit.fill direction=down range=B1:B5",
 'cell.set cell=E1 text="=$A1+A$1"',
 "edit.fill direction=right range=E1:F1",
 "edit.fill direction=down range=E1:E2",
 "selection.set cell=B1","edit.copy","selection.set cell=D3","edit.paste",
 'cell.set cell=H2 text="=A1+5"',
 "selection.set cell=H2","edit.copy","selection.set cell=H1","edit.paste",
 'cell.set cell=I1 text="=SUM(A1:A5)"',
 'cell.set cell=I2 text="=A4"',
 'cell.set cell=I3 text="=A2"',
 'cell.set cell=I4 text="=SUM(A:A)"',
 "file.saveAs path=ra1.xlsx",
 "row.insert at=3",
 "file.saveAs path=ra2.xlsx",
 "row.delete at=2",
 "file.saveAs path=ra3.xlsx",
]
runv(L)
for f in ("ra1","ra2","ra3"):
    print("==",f)
    for k,v in cells(Q+"\\"+f+".xlsx").items():
        if v[0]: print(" ",k,v[:2])
