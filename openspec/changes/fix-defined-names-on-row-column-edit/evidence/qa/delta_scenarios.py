"""Black-box CLI checks of the delta scenarios of RT-CALC-04 (agent QA evidence, 2026-12-29).

Usage: python -I delta_scenarios.py <cli.exe> <workdir> <out-log>
S1 = "Names follow row and column commands" (exact retest repro, R-13/R-14) + undo/redo/save/reopen.
S2 = "Name definition is adjusted" (insert inside) and "Name whose range is deleted becomes broken".
S3 = "Sheet-scoped names and other sheets" + one undo.
"""
import json, os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import harness as H

SCRIPTS = {
    "S1-names-follow-row-and-column-commands": [
        "file.new",
        "cell.set cell=A1 text=10",
        "cell.set cell=A2 text=20",
        "cell.set cell=A3 text=30",
        "selection.set cell=A1 range=A1:A3",
        "formula.defineName name=Qual",
        "formula.defineName name=CotB definition=\"='Trang 1'!$B$1\"",
        "cell.set cell=C1 text=\"=SUM(Qual)\"",
        "cell.set cell=C2 text=\"=CotB\"",
        "cell.set cell=B1 text=7",
        "cell.set cell=C3 text=99",
        "formulas.listNames",
        "row.insert at=2",
        "cell.set cell=A2 text=5",
        "formulas.listNames",
        "file.saveAs path=s1-after-insert.xlsx",
        "column.delete at=B",
        "formulas.listNames",
        "file.saveAs path=s1-after-delete.xlsx",
        "file.exportCsv path=s1-after-delete.csv",
        "history.undo",
        "formulas.listNames",
        "file.saveAs path=s1-undo1.xlsx",
        "history.redo",
        "formulas.listNames",
        "file.saveAs path=s1-redo1.xlsx",
        "file.open path=s1-after-delete.xlsx",
        "formulas.listNames",
        "formula.recalculate",
        "file.saveAs path=s1-reopen.xlsx allowConversion=true",
        "cell.set cell=A3 text=1000",
        "formula.recalculate",
        "file.saveAs path=s1-reopen-edit.xlsx allowConversion=true",
        "formulas.listNames",
    ],
    "S2-insert-inside-and-delete-all": [
        "file.new",
        "cell.set cell=A1 text=1",
        "cell.set cell=A2 text=2",
        "cell.set cell=A3 text=4",
        "cell.set cell=A4 text=8",
        "formula.defineName name=Vung definition=\"='Trang 1'!$A$1:$A$4\"",
        "formula.defineName name=Mot definition=\"='Trang 1'!$A$3\"",
        "cell.set cell=C1 text=\"=SUM(Vung)\"",
        "cell.set cell=C2 text=\"=Mot\"",
        "row.insert at=3 count=2",
        "cell.set cell=A3 text=100",
        "cell.set cell=A4 text=200",
        "formulas.listNames",
        "file.saveAs path=s2-after-insert.xlsx",
        "row.delete at=5",
        "formulas.listNames",
        "file.saveAs path=s2-after-delete.xlsx",
        "history.undo",
        "formulas.listNames",
        "history.undo",
        "formulas.listNames",
        "file.saveAs path=s2-undo2.xlsx",
    ],
    "S3-sheet-scoped-and-other-sheets": [
        "file.new",
        "sheet.add name=\"Trang 2\"",
        "sheet.activate sheet=\"Trang 1\"",
        "cell.set cell=A3 text=mark",
        "formula.defineName name=SoTinh_T1 definition=\"='Trang 1'!$A$1:$A$5\"",
        "formula.defineName name=Pham_T1 scope=\"Trang 1\" definition=\"='Trang 1'!$B$4\"",
        "formula.defineName name=Pham_T2_T1 scope=\"Trang 2\" definition=\"='Trang 1'!$C$4\"",
        "formula.defineName name=SoTinh_T2 definition=\"='Trang 2'!$A$1:$A$5\"",
        "formula.defineName name=Pham_T2 scope=\"Trang 2\" definition=\"='Trang 2'!$B$4\"",
        "formula.defineName name=Pham_T1_T2 scope=\"Trang 1\" definition=\"='Trang 2'!$D$3:$D$6\"",
        "formulas.listNames",
        "row.insert at=3 count=2",
        "formulas.listNames",
        "history.undo",
        "formulas.listNames",
        "history.redo",
        "formulas.listNames",
        "file.saveAs path=s3-redo.xlsx",
        "file.saveAs path=s3-redo-copy.xlsx",
        "file.open path=s3-redo.xlsx",
        "formulas.listNames",
    ],
}


def main():
    exe, work, out = sys.argv[1:4]
    H.setup(exe, work)
    with open(out, "w", encoding="utf-8", newline="\n") as log:
        log.write(f"cli: {exe}\n")
        for sid, L in SCRIPTS.items():
            res, err, rc = H.run(L)
            log.write(f"\n=== {sid} (rc={rc})\n")
            if err.strip():
                log.write(f"stderr: {err.strip()}\n")
            for c, r in H.show(L, res):
                st = r.get("status")
                txt = r.get("text")
                log.write(f"> {c}\n  [{st}]" + (f" {json.dumps(r, ensure_ascii=False)}" if st not in ("done",) or txt else "") + "\n")
            for f in sorted(os.listdir(work)):
                if f.startswith(sid[:2].lower() + "-") and f.endswith(".xlsx"):
                    x = H.xlsx(f)
                    log.write(f"  {f}: names={x['names']}\n")
                    for sh, cells in x["cells"].items():
                        nonempty = {k: v for k, v in cells.items() if v[0] or v[1]}
                        log.write(f"    {sh}: {nonempty}\n")
            for f in sorted(os.listdir(work)):
                if f.startswith(sid[:2].lower() + "-") and f.endswith(".csv"):
                    log.write(f"  {f}: {open(os.path.join(work, f), encoding='utf-8-sig').read()!r}\n")
    print("written", out)


if __name__ == "__main__":
    main()
