"""Extra edge cases for RT-CALC-04 (agent QA evidence, 2026-12-29).

Usage: python -I extra.py <cli.exe> <workdir> <out-log>
E1 relative/mixed names imported from an XLSX (defineName refuses them), compared with an oracle
   cell formula using the same reference.
E2 unqualified name `=$A$3:$A$6`, union name, names touching the last grid row, a name that refers
   to another name; row.insert on Trang 1 and on Trang 2.
E3 several commands then a chain of undo/redo.
"""
import json, os, re, shutil, sys, zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import harness as H


def dump(log, title, L, res):
    log.write(f"\n=== {title}\n")
    for c, r in H.show(L, res):
        st = r.get("status")
        if c.startswith("formulas.listNames"):
            log.write(f"> {c}\n")
            for ln in (r.get("text") or json.dumps(r, ensure_ascii=False)).splitlines():
                log.write(f"    {ln}\n")
        elif st in ("done", "done-with-text", "done-with-warnings"):
            log.write(f"> {c}  [{st}]{' ' + r['text'] if st == 'done-with-text' else ''}\n")
        else:
            log.write(f"> {c}  [{st}] {json.dumps(r, ensure_ascii=False)[:300]}\n")


def cellsdump(log, f, sheets=None):
    x = H.xlsx(f)
    log.write(f"  {f}: names={x['names']}\n")
    for sh, cells in x["cells"].items():
        if sheets and sh not in sheets:
            continue
        log.write(f"    {sh}: { {k: v for k, v in cells.items() if v[0]} }\n")


def inject_names(src, dst, extra_xml):
    zin = zipfile.ZipFile(src)
    zout = zipfile.ZipFile(dst, "w", zipfile.ZIP_DEFLATED)
    for item in zin.infolist():
        data = zin.read(item.filename)
        if item.filename == "xl/workbook.xml":
            s = data.decode("utf-8")
            if "<definedNames>" in s:
                s = s.replace("<definedNames>", "<definedNames>" + extra_xml, 1)
            else:
                s = s.replace("</sheets>", "</sheets><definedNames>" + extra_xml + "</definedNames>", 1)
            data = s.encode("utf-8")
        zout.writestr(item, data)
    zout.close()


def main():
    exe, work, out = sys.argv[1:4]
    H.setup(exe, work)
    log = open(out, "w", encoding="utf-8", newline="\n")
    log.write(f"cli: {exe}\n")

    # E1: base file, then inject relative/mixed names
    L = ["file.new"] + [f"cell.set cell=A{i} text={2 ** (i - 1)}" for i in range(1, 11)]
    L += ["sheet.add name=O", "sheet.activate sheet=O",
          "cell.set cell=A1 text=\"=SUM('Trang 1'!A3:A6)\"",
          "cell.set cell=A2 text=\"=SUM('Trang 1'!$A3:$A6)\"",
          "cell.set cell=A3 text=\"=SUM('Trang 1'!A$3:A$6)\"",
          "sheet.activate sheet=\"Trang 1\"", "file.saveAs path=e1-base.xlsx"]
    res, err, rc = H.run(L)
    dump(log, "E1 setup", L, res)
    inject_names(os.path.join(work, "e1-base.xlsx"), os.path.join(work, "e1-rel.xlsx"),
                 '<definedName name="RelN">\'Trang 1\'!A3:A6</definedName>'
                 '<definedName name="MixC">\'Trang 1\'!$A3:$A6</definedName>'
                 '<definedName name="MixR">\'Trang 1\'!A$3:A$6</definedName>')
    L = ["file.open path=e1-rel.xlsx", "formulas.listNames", "sheet.activate sheet=\"Trang 1\"",
         "row.insert at=4 count=2", "formulas.listNames", "file.saveAs path=e1-after.xlsx allowConversion=true",
         "history.undo", "formulas.listNames",
         "history.redo", "column.insert at=A", "formulas.listNames",
         "file.saveAs path=e1-after2.xlsx allowConversion=true"]
    res, err, rc = H.run(L)
    dump(log, "E1 relative/mixed names imported from XLSX", L, res)
    for f in ("e1-after.xlsx", "e1-after2.xlsx"):
        try:
            cellsdump(log, f, ["O"])
        except Exception as e:
            log.write(f"  {f}: {e}\n")

    # E2
    L = ["file.new"] + [f"cell.set cell=A{i} text={2 ** (i - 1)}" for i in range(1, 11)]
    L += ["sheet.add name=\"Trang 2\"", "sheet.activate sheet=\"Trang 1\"",
          "formula.defineName name=Unq definition=\"=$A$3:$A$6\"",
          "formula.defineName name=UnqT2 scope=\"Trang 2\" definition=\"=$A$3:$A$6\"",
          "formula.defineName name=Uni definition=\"=('Trang 1'!$A$3:$A$4;'Trang 1'!$A$8)\"",
          "formula.defineName name=LastRow definition=\"='Trang 1'!$A$1048576\"",
          "formula.defineName name=FullH definition=\"='Trang 1'!$B$1:$B$1048576\"",
          "formula.defineName name=NearEnd definition=\"='Trang 1'!$C$1048570:$C$1048575\"",
          "formula.defineName name=Base definition=\"='Trang 1'!$A$5\"",
          "formula.defineName name=Alias definition=\"=Base*2\"",
          "cell.set cell=E1 text=\"=SUM(Unq)\"",
          "cell.set cell=E2 text=\"=SUM(Uni)\"",
          "cell.set cell=E3 text=\"=Alias\"",
          "cell.set cell=F1 text=\"=SUM($A$3:$A$6)\"",
          "cell.set cell=F2 text=\"=SUM(('Trang 1'!$A$3:$A$4;'Trang 1'!$A$8))\"",
          "cell.set cell=F3 text=\"=SUM('Trang 1'!$A$1048576)\"",
          "cell.set cell=F4 text=\"=SUM('Trang 1'!$B$1:$B$1048576)\"",
          "cell.set cell=F5 text=\"=SUM('Trang 1'!$C$1048570:$C$1048575)\"",
          "formulas.listNames",
          "row.insert at=4 count=2", "formulas.listNames", "file.saveAs path=e2-t1.xlsx",
          "history.undo", "formulas.listNames",
          "sheet.activate sheet=\"Trang 2\"", "row.insert at=1 count=3", "formulas.listNames",
          "file.saveAs path=e2-t2.xlsx", "history.undo", "formulas.listNames",
          "sheet.activate sheet=\"Trang 1\"", "row.delete at=1048570 count=7", "formulas.listNames",
          "file.saveAs path=e2-delend.xlsx"]
    res, err, rc = H.run(L)
    dump(log, "E2 unqualified/union/grid-edge/alias names", L, res)
    for f in ("e2-t1.xlsx", "e2-t2.xlsx", "e2-delend.xlsx"):
        try:
            cellsdump(log, f)
        except Exception as e:
            log.write(f"  {f}: {e}\n")

    # E3 undo/redo chain
    L = ["file.new"] + [f"cell.set cell=A{i} text={2 ** (i - 1)}" for i in range(1, 11)]
    L += ["formula.defineName name=Vung definition=\"='Trang 1'!$B$3:$D$6\"",
          "cell.set cell=H1 text=\"=SUM(Vung)\"",
          "formulas.listNames",
          "row.insert at=4", "column.insert at=C count=2", "row.delete at=3", "column.delete at=B count=5",
          "formulas.listNames",
          "history.undo", "formulas.listNames",
          "history.undo", "formulas.listNames",
          "history.undo", "formulas.listNames",
          "history.undo", "formulas.listNames",
          "history.redo", "history.redo", "history.redo", "history.redo", "formulas.listNames",
          "history.undo", "history.undo", "formulas.listNames"]
    res, err, rc = H.run(L)
    dump(log, "E3 undo/redo chain", L, res)
    log.close()
    print("written", out)


if __name__ == "__main__":
    main()
