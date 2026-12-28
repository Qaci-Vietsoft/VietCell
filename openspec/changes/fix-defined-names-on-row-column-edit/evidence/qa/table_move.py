"""Regression probe for base scenario "Structured reference survives a table move" (agent QA, 2026-12-29).

Usage: python -I table_move.py <cli.exe> <workdir> <out-log>
The table is moved by inserting rows above it and columns to its left (the only "move" available
headless besides cut/paste); a name over the table column is checked at the same time.
"""
import json, os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import harness as H

L = ["file.new", "cell.set cell=B2 text=Diem", "cell.set cell=B3 text=1", "cell.set cell=B4 text=2",
     "cell.set cell=B5 text=4", "insert.table range=B2:B5 header=true name=Bang",
     "formula.defineName name=CotDiem definition=\"='Trang 1'!$B$3:$B$5\"",
     "cell.set cell=F1 text=\"=SUM(Bang[Diem])\"", "cell.set cell=F2 text=\"=SUM(CotDiem)\"",
     "row.insert at=1 count=3", "column.insert at=A count=2", "cell.set cell=D7 text=100",
     "formulas.listNames", "file.saveAs path=t-after.xlsx",
     "history.undo", "history.undo", "formulas.listNames", "file.saveAs path=t-undo.xlsx"]


def main():
    exe, work, out = sys.argv[1:4]
    H.setup(exe, work)
    res, err, rc = H.run(L)
    with open(out, "w", encoding="utf-8", newline="\n") as log:
        log.write(f"cli: {exe}\n")
        for c, r in H.show(L, res):
            log.write(f"> {c}\n  {json.dumps(r, ensure_ascii=False)[:400]}\n")
        for f in ("t-after.xlsx", "t-undo.xlsx"):
            x = H.xlsx(f)
            log.write(f"{f}: names={x['names']}\n")
            for sh, cells in x["cells"].items():
                log.write(f"  {sh}: { {k: v for k, v in cells.items() if v[0] or v[1]} }\n")
    print("written", out)


if __name__ == "__main__":
    main()
