"""QA độc lập vòng 2: dò hồi quy qua vietcell-cli sau bản sửa QA-PSE-01/02.

Chạy: python r2_probe.py <vietcell-cli.exe> <thư-mục-làm-việc>
Mỗi ca là một kịch bản riêng; CLI dừng ở lệnh thất bại đầu tiên. Kỳ vọng:
  ok        -> mọi dòng thành công
  fail@N    -> dòng N (đếm từ 1) thất bại vì lý do có chữ "bảo vệ", các dòng trước thành công
  partial@N -> dòng N trả trạng thái partial
  observe   -> chỉ ghi lại
Nếu kịch bản kết thúc bằng file.exportCsv thì in nội dung CSV.
"""
import json, os, subprocess, sys, csv
CLI, WORK = sys.argv[1], sys.argv[2]
os.makedirs(WORK, exist_ok=True)
with open(os.path.join(WORK, "in.csv"), "w", encoding="utf-8") as f:
    f.write("99,98\n")
with open(os.path.join(WORK, "in1.csv"), "w", encoding="utf-8") as f:
    f.write("77\n")

B = ["cell.set cell=A1 text=10", "cell.set cell=A2 text=20", "cell.set cell=A3 text=30", "cell.set cell=B1 text=khoá"]
UNL = "review.lockCell range=A1:J10 locked=false"
P = "review.protectSheet"
C = []
def add(name, lines, expect):
    C.append((name, lines, expect))

# 1) Vùng mở khoá hoàn toàn trên trang bảo vệ: phải chạy được
U = [
    ("bold", ["selection.set cell=A1 range=A1:A3", "home.bold"]),
    ("clearFormat", ["selection.set cell=A1 range=A1:A3", "home.clearFormat"]),
    ("clearFormat_default_noop", ["selection.set cell=D1 range=D1", "home.clearFormat"]),
    ("numberFormat", ["selection.set cell=A1 range=A1:A3", "home.numberFormat code=0.00"]),
    ("fillColor", ["selection.set cell=A1 range=A1:A3", "home.fillColor colour=#FFFF00"]),
    ("borders", ["selection.set cell=A1 range=A1:A3", "home.borders preset=all"]),
    ("fillDown", ["selection.set cell=A1 range=A1:A3", "home.fillDown"]),
    ("fill_series", ["edit.fill direction=down range=A1:A4"]),
    ("clear", ["selection.set cell=A1 range=A1:A3", "home.clear"]),
    ("cut_paste", ["selection.set cell=A1 range=A1", "edit.cut", "selection.set cell=C1 range=C1", "edit.paste useInternal=true"]),
    ("copy_paste", ["selection.set cell=A1 range=A1:A3", "edit.copy", "selection.set cell=C1 range=C1", "edit.paste useInternal=true"]),
    ("paste_text", ["selection.set cell=C1 range=C1", "edit.paste \"text=1\t2\""]),
    ("pasteSpecial_formats", ["selection.set cell=A1 range=A1", "home.bold", "edit.copy", "selection.set cell=C1 range=C1", "edit.pasteSpecial what=formats"]),
    ("replace", ["edit.replace query=khoá replacement=mở ignoreAccents=false"]),
    ("sort", ["data.sort keys=A:desc range=A1:A3 expand=no"]),
    ("merge", ["selection.set cell=A1 range=A1:B1", "home.mergeCells"]),
    ("merge_unmerge", ["selection.set cell=A1 range=A1:B1", "home.mergeCells", "home.unmergeCells"]),
    ("textToColumns", ["cell.set cell=C1 text=a,b", "data.textToColumns range=C1 mode=delimited delimiter=, overwrite=true"]),
    ("cf", ["home.conditionalFormat kind=greaterThan value=5 fill=FF0000 range=A1:A3"]),
    ("cf_twice", ["home.conditionalFormat kind=greaterThan value=5 fill=FF0000 range=A1:A3", "home.conditionalFormat kind=greaterThan value=5 fill=FF0000 range=A1:A3"]),
    ("validation", ["data.validation range=A1:A3 kind=integer min=0 max=100 mode=stop"]),
    ("hyperlink", ["selection.set cell=A1 range=A1", "insert.hyperlink url=https://example.com"]),
    ("note", ["selection.set cell=A1 range=A1", "insert.note text=ghi"]),
    ("checkbox", ["insert.checkbox range=D1:D2", "cell.toggleCheckbox cell=D1"]),
    ("table", ["insert.table range=A1:B3"]),
    ("formatAsTable", ["home.formatAsTable range=A1:B3"]),
    ("autoSum", ["selection.set cell=A4 range=A4", "home.autoSum"]),
    ("flashFill", ['cell.set cell=C1 "text=Nguyen An"', 'cell.set cell=C2 "text=Tran Binh"', "cell.set cell=D1 text=An", "data.flashFill range=D1:D2"]),
    ("trimWhitespace", ['cell.set cell=C1 "text=  a  b "', "data.trimWhitespace range=C1"]),
    ("removeDuplicates", ["cell.set cell=A4 text=10", "data.removeDuplicates range=A1:A4"]),
    ("formatPainter", ["selection.set cell=A1 range=A1", "home.bold", "selection.set cell=C1 range=C1", "edit.formatPainter source=A1"]),
    ("cellStyle", ["selection.set cell=A1 range=A1:A3", "home.cellStyle name=Good"]),
    ("importCsv_unlocked_target", ["file.importCsv path=in.csv \"sheet=Trang 1\""]),
]
for n, lines in U:
    add("unlocked:" + n, B + [UNL, P] + lines + ["file.exportCsv path=r2.csv"], "ok")

# 2) Trang không bảo vệ: mọi thứ, kể cả lệnh không đổi gì, phải chạy được
N = U + [
    ("cf_same_rule_twice", ["home.conditionalFormat kind=greaterThan value=5 fill=FF0000 range=A1", "home.conditionalFormat kind=greaterThan value=5 fill=FF0000 range=A1"]),
    ("numberFormat_same", ["selection.set cell=A1 range=A1", "home.numberFormat code=0.0", "home.numberFormat code=0.0"]),
    ("sort_sorted", ["data.sort keys=A range=A1:A3 expand=no"]),
    ("clear_empty", ["selection.set cell=D1 range=D1", "home.clear"]),
    ("importCsv", ["file.importCsv path=in.csv \"sheet=Trang 1\""]),
    ("importCsv_default", ["file.importCsv path=in.csv"]),
    ("importCsv_newSheet", ["file.importCsv path=in.csv sheet=Nhap"]),
]
for n, lines in N:
    add("unprot:" + n, B + lines + ["file.exportCsv path=r2.csv"], "ok")

# 3) Nhập CSV
add("csv:protected_locked", B + [P, "file.importCsv path=in.csv \"sheet=Trang 1\""], "fail@6")
add("csv:protected_default_sheet", B + [P, "file.importCsv path=in.csv"], "fail@6")
add("csv:protected_newSheet", B + [P, "file.importCsv path=in.csv sheet=Nhap", "sheet.activate sheet=Nhap", "file.exportCsv path=r2.csv"], "ok")
add("csv:protected_partly_unlocked", B + ["review.lockCell range=A1 locked=false", P, "file.importCsv path=in.csv \"sheet=Trang 1\""], "fail@7")
add("csv:protected_only_unlocked_cell", B + ["review.lockCell range=A1 locked=false", P, "file.importCsv path=in1.csv \"sheet=Trang 1\"", "file.exportCsv path=r2.csv"], "observe")
add("csv:other_sheet_protected_target_unprotected", B + ["sheet.add name=S2", "review.protectSheet \"sheet=Trang 1\"", "file.importCsv path=in.csv sheet=S2", "sheet.activate sheet=S2", "file.exportCsv path=r2.csv"], "ok")
add("csv:workbook_protected_newSheet", B + ["review.protectWorkbook on=true password=x", "file.importCsv path=in.csv sheet=Nhap"], "observe")

# 4) Nhiều vùng chọn
add("multi:locked_and_unlocked_bold", B + ["review.lockCell range=C1:C3 locked=false", P, "selection.set cell=A1 range=A1:A2,C1:C2", "home.bold"], "fail@8")
add("multi:all_unlocked_bold", B + ["review.lockCell range=A1:A3 locked=false", "review.lockCell range=C1:C3 locked=false", P, "selection.set cell=A1 range=A1:A2,C1:C2", "home.bold", "file.exportCsv path=r2.csv"], "ok")
add("multi:all_unlocked_clear", B + ["review.lockCell range=A1:A3 locked=false", "review.lockCell range=C1:C3 locked=false", P, "selection.set cell=A1 range=A1:A2,C1:C2", "home.clear", "file.exportCsv path=r2.csv"], "ok")
add("multi:locked_and_unlocked_clear", B + ["review.lockCell range=C1:C3 locked=false", P, "selection.set cell=C1 range=C1:C2,A1:A2", "home.clear"], "fail@8")
add("multi:locked_second_area_fillColor", B + ["review.lockCell range=A1:A3 locked=false", P, "selection.set cell=A1 range=A1:A2,E5", "home.fillColor colour=#FFFF00"], "fail@8")
add("multi:unprotected_bold", B + ["selection.set cell=A1 range=A1:A2,C1:C2", "home.bold", "file.exportCsv path=r2.csv"], "ok")

# 5) Trang khác
add("sheet:protect_S1_edit_S2", B + [P, "sheet.add name=S2", "sheet.activate sheet=S2", "cell.set cell=A1 text=5", "selection.set cell=A1 range=A1:A3", "home.bold", "home.clearFormat", "home.fillDown", "file.exportCsv path=r2.csv"], "ok")
add("sheet:protect_S2_edit_S1", B + ["sheet.add name=S2", "review.protectSheet sheet=S2", "sheet.activate \"sheet=Trang 1\"", "selection.set cell=A1 range=A1:A3", "home.bold", "home.clearFormat", "home.clear", "file.exportCsv path=r2.csv"], "ok")
add("sheet:protect_S2_then_activate_S2_edit", B + ["sheet.add name=S2", "review.protectSheet sheet=S2", "sheet.activate sheet=S2", "cell.set cell=A1 text=5"], "fail@8")
add("sheet:protect_S2_cf_on_S1_range", B + ["sheet.add name=S2", "review.protectSheet sheet=S2", "sheet.activate \"sheet=Trang 1\"", "home.conditionalFormat kind=greaterThan value=5 fill=FF0000 range=A1:A3", "data.validation range=A1 kind=integer min=0 max=100 mode=stop", "insert.table range=A1:B3"], "ok")
add("sheet:formula_ref_locked_other_sheet", B + [P, "sheet.add name=S2", "sheet.activate sheet=S2", "cell.set cell=A1 \"text=='Trang 1'!A1*2\"", "file.exportCsv path=r2.csv"], "ok")
add("sheet:copy_from_protected_paste_unprotected", B + [P, "selection.set cell=A1 range=A1:A3", "edit.copy", "sheet.add name=S2", "sheet.activate sheet=S2", "selection.set cell=A1 range=A1", "edit.paste useInternal=true", "file.exportCsv path=r2.csv"], "ok")
add("sheet:copy_unprotected_paste_protected_locked", B + ["sheet.add name=S2", "sheet.activate sheet=S2", "cell.set cell=A1 text=1", "selection.set cell=A1 range=A1", "edit.copy", "sheet.activate \"sheet=Trang 1\"", P, "selection.set cell=A1 range=A1", "edit.paste useInternal=true"], "fail@13")
add("sheet:cut_from_unprotected_to_protected_locked", B + ["sheet.add name=S2", "sheet.activate sheet=S2", "cell.set cell=A1 text=1", "selection.set cell=A1 range=A1", "edit.cut", "sheet.activate \"sheet=Trang 1\"", P, "selection.set cell=A1 range=A1", "edit.paste useInternal=true"], "fail@13")

# 6) Dán một phần
add("paste:partial_row", B + ["review.lockCell range=B1 locked=false", P, "selection.set cell=A1 range=A1", "edit.paste \"text=7\t8\""], "partial@8")
add("paste:all_locked", B + [P, "selection.set cell=A1 range=A1", "edit.paste \"text=7\t8\""], "fail@7")
add("paste:all_unlocked", B + [UNL, P, "selection.set cell=A1 range=A1", "edit.paste \"text=7\t8\"", "file.exportCsv path=r2.csv"], "ok")
add("paste:internal_partial", B + ["review.lockCell range=B1 locked=false", "cell.set cell=E1 text=x", "cell.set cell=F1 text=y", "selection.set cell=E1 range=E1:F1", "edit.copy", P, "selection.set cell=A1 range=A1", "edit.paste useInternal=true"], "observe")
add("paste:pasteSpecial_partial", B + ["review.lockCell range=B1 locked=false", P, "selection.set cell=A1 range=A1", "edit.pasteSpecial \"text=7\t8\""], "observe")

# 7) Lỗi vòng 1, chạy lại
add("r1:clearFormat_spec_fixture", B + [P, "selection.set cell=A1 range=A1", "home.clearFormat"], "fail@7")
add("r1:cf_same_rule", ["cell.set cell=A1 text=10", "home.conditionalFormat kind=greaterThan value=5 fill=FF0000 range=A1", P, "home.conditionalFormat kind=greaterThan value=5 fill=FF0000 range=A1"], "fail@4")
add("r1:mixed_clearFormat", B + ["review.lockCell range=A2 locked=false", P, "selection.set cell=A1 range=A1:A2", "home.clearFormat"], "fail@8")
add("r1:mixed_numfmt_same", B + ["review.lockCell range=A2 locked=false", "selection.set cell=A1 range=A1", "home.numberFormat code=0.0", P, "selection.set cell=A1 range=A1:A2", "home.numberFormat code=0.0"], "fail@10")
add("r1:mixed_alignBottom", B + ["review.lockCell range=A2 locked=false", "selection.set cell=A2 range=A2", "home.alignTop", P, "selection.set cell=A1 range=A1:A2", "home.alignBottom"], "fail@10")
add("r1:unlocked_clearFormat_relock", B + ["review.lockCell range=A2 locked=false", P, "selection.set cell=A2 range=A2", "home.clearFormat", "cell.set cell=A2 text=22"], "observe")
add("r1:unlocked_formatPainter_relock", B + ["review.lockCell range=A2 locked=false", "selection.set cell=D5 range=D5", "home.bold", P, "selection.set cell=A2 range=A2", "edit.formatPainter source=D5", "cell.set cell=A2 text=22"], "observe")
add("r1:unlocked_cellStyle_relock", B + ["review.lockCell range=A2 locked=false", P, "selection.set cell=A2 range=A2", "home.cellStyle name=Good", "cell.set cell=A2 text=22"], "observe")
add("r1:unlocked_pasteFormats_relock", B + ["review.lockCell range=A2 locked=false", "selection.set cell=D5 range=D5", "home.bold", "edit.copy", P, "selection.set cell=A2 range=A2", "edit.pasteSpecial what=formats", "cell.set cell=A2 text=22"], "observe")
add("r1:rowFormat_default", B + [P, "row.format range=A1 size=40"], "observe")
add("r1:rowHide_default", B + [P, "row.format range=A1 visibility=hidden"], "observe")
add("r1:columnFormat_default", B + [P, "column.format range=A1 size=30"], "observe")
add("r1:filter_default", B + [P, "data.filter range=A1:A3"], "observe")
add("r1:group_default", B + [P, "data.group rows=2:3"], "observe")
add("r1:versionRestore", B + ["history.versionSave label=v1", "cell.set cell=A1 text=99", P, "history.versionRestore id=1", "cell.set cell=A1 text=5"], "observe")
add("r1:undo_protectSheet_pw", B + ["review.protectSheet password=abc", "history.undo", "cell.set cell=A1 text=5"], "observe")
add("r1:undo_protectWorkbook_pw", ["review.protectWorkbook on=true password=xyz", "history.undo", "sheet.add name=Moi"], "observe")
add("r1:sparkline", ["cell.set cell=A1 text=1", "cell.set cell=B1 text=2", "cell.set cell=C1 text=3", P, "sparkline.insert source=A1:C1 destination=F1"], "observe")
add("r1:reprotect_workbook_newpw", ["review.protectWorkbook on=true password=xyz", "review.protectWorkbook on=true password=moi", "review.protectWorkbook on=false password=moi"], "observe")

rows = []
for name, lines, expect in C:
    lines = "\n".join(lines).split("\n")
    script = "\n".join(lines) + "\n"
    p = os.path.join(WORK, "r2.csv")
    if os.path.exists(p):
        os.remove(p)
    r = subprocess.run([CLI, "script", "--json"], input=script.encode("utf-8"), capture_output=True, cwd=WORK)
    outs = [json.loads(l) for l in r.stdout.decode("utf-8").splitlines() if l.strip().startswith("{")]
    last = outs[-1] if outs else {}
    summary = f"{len(outs)}/{len(lines)} dòng; cuối: [{last.get('status')}] {last.get('text')}"
    csvtxt = ""
    if os.path.exists(p):
        with open(p, encoding="utf-8-sig") as f:
            csvtxt = " / ".join(";".join(c for c in r if c) for r in csv.reader(f, delimiter=";") if any(r))[:140]
    if expect == "ok":
        v = "ĐẠT" if len(outs) == len(lines) and all(o.get("success") for o in outs) else "LỖI"
    elif expect.startswith("fail@"):
        k = int(expect[5:])
        good = len(outs) == k and not last.get("success") and all(o.get("success") for o in outs[:-1])
        v = ("ĐẠT" if "bảo vệ" in (last.get("text") or "") else "KHÔNG-KẾT-LUẬN") if good else "LỖI"
    elif expect.startswith("partial@"):
        k = int(expect[8:])
        v = "ĐẠT" if len(outs) == k and last.get("status") == "partial" else "LỖI"
    else:
        v = "QUAN-SÁT"
    rows.append((v, name, summary, csvtxt))
    print(f"{v}\t{name}\t{summary}\t{csvtxt}", flush=True)
print("TỔNG:", len(rows), {k: sum(1 for r in rows if r[0] == k) for k in ("ĐẠT", "LỖI", "QUAN-SÁT", "KHÔNG-KẾT-LUẬN")})
