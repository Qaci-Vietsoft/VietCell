"""QA độc lập: dò hộp đen mọi đường ghi ô qua vietcell-cli trên trang tính đã bảo vệ.

Quy tắc kết luận: bị từ chối chỉ tính ĐẠT khi lý do nêu "bảo vệ"; từ chối vì lý do khác
(tham số sai, lỗi riêng của lệnh) là KHÔNG-KẾT-LUẬN. Thành công khi kỳ vọng từ chối là LỖI.

Chạy: python cli_probe.py <đường-dẫn-vietcell-cli.exe> <thư-mục-làm-việc> [lọc-tên]
Mỗi phép thử là một kịch bản riêng (phiên mới), CLI dừng ở lệnh thất bại đầu tiên.
"""
import json, os, subprocess, sys, csv

CLI, WORK = sys.argv[1], sys.argv[2]
FILTER = sys.argv[3] if len(sys.argv) > 3 else ""
os.makedirs(WORK, exist_ok=True)

BASE = [
    "cell.set cell=A1 text=10",
    "cell.set cell=A2 text=20",
    "cell.set cell=A3 text=30",
    "cell.set cell=B1 text=khoá",
]
PROTECT = "review.protectSheet"
UNLOCK_A = "review.lockCell range=A1:A10 locked=false"
UNLOCK_A2 = "review.lockCell range=A2 locked=false"

# (tên, lệnh trước bảo vệ, dòng bảo vệ, vùng chọn, lệnh thử, kỳ vọng)
P = []
def add(name, cmd, sel="A1", pre=(), protect=PROTECT, expect="refuse"):
    P.append((name, list(pre), protect, sel, cmd, expect))

# --- Locked A1, default options: every write path must refuse -------------------------------
W = [
    ("cell.set", "cell.set cell=A1 text=5", "A1", ()),
    ("paste", "edit.paste text=777", "A1", ()),
    ("pasteSpecial", "edit.pasteSpecial text=777", "A1", ()),
    ("replace", "edit.replace query=10 replacement=11", "A1", ()),
    ("replace_text", "edit.replace query=khoá replacement=mở ignoreAccents=false", "A1", ()),
    ("fill_down", "edit.fill direction=down range=A1:A3", "A1:A3", ()),
    ("fill_series", "edit.fill direction=series range=A1:A3", "A1:A3", ()),
    ("fillDown_ribbon", "home.fillDown", "A1:A2", ()),
    ("fillRight_ribbon", "home.fillRight", "A1:B1", ()),
    ("clear", "home.clear", "A1", ()),
    ("clearFormat", "home.clearFormat", "A1", ()),
    ("cut", "edit.cut", "A1", ()),
    ("sort", "data.sort keys=A range=A1:A3", "A1:A3", ()),
    ("mergeCells", "home.mergeCells", "A1:B1", ()),
    ("mergeCenter", "home.mergeCenter", "A1:B1", ()),
    ("mergeAcross", "home.mergeAcross", "A1:B2", ()),
    ("unmergeCells", "home.unmergeCells", "A1:B1", ("selection.set cell=A1 range=A1:B1", "home.mergeCells")),
    ("textToColumns", "data.textToColumns range=C1 mode=delimited delimiter=,", "C1", ("cell.set cell=C1 text=a,b",)),
    ("bold", "home.bold", "A1", ()),
    ("italic", "home.italic", "A1", ()),
    ("underline", "home.underline", "A1", ()),
    ("doubleUnderline", "home.doubleUnderline", "A1", ()),
    ("strikethrough", "home.strikethrough", "A1", ()),
    ("fontName", "home.fontName font=Arial", "A1", ()),
    ("fontSize", "home.fontSize size=20", "A1", ()),
    ("increaseFontSize", "home.increaseFontSize", "A1", ()),
    ("decreaseFontSize", "home.decreaseFontSize", "A1", ()),
    ("fontColor", "home.fontColor colour=#FF0000", "A1", ()),
    ("fillColor", "home.fillColor colour=#FFFF00", "A1", ()),
    ("borders", "home.borders preset=all", "A1", ()),
    ("alignLeft", "home.alignLeft", "A1", ()),
    ("alignCenter", "home.alignCenter", "A1", ()),
    ("alignRight", "home.alignRight", "A1", ()),
    ("alignTop", "home.alignTop", "A1", ()),
    ("alignMiddle", "home.alignMiddle", "A1", ()),
    ("alignBottom", "home.alignBottom", "A1", ()),
    ("wrapText", "home.wrapText", "A1", ()),
    ("shrinkToFit", "home.shrinkToFit", "A1", ()),
    ("orientation", "home.orientation angle=45", "A1", ()),
    ("increaseIndent", "home.increaseIndent", "A1", ()),
    ("decreaseIndent", "home.decreaseIndent", "A1", ()),
    ("currency", "home.currency", "A1", ()),
    ("percent", "home.percent", "A1", ()),
    ("decimalIncrease", "home.decimalIncrease", "A1", ()),
    ("decimalDecrease", "home.decimalDecrease", "A1", ()),
    ("numberFormat", "home.numberFormat code=0.00%", "A1", ()),
    ("cellStyle", "home.cellStyle name=Good", "A1", ()),
    ("formatPainter", "edit.formatPainter source=D5", "A1", ("selection.set cell=D5 range=D5", "home.bold")),
    ("conditionalFormat", "home.conditionalFormat kind=greaterThan value=5 fill=#FF0000 range=A1", "A1", ()),
    ("manageRules_add", "home.manageRules action=add kind=greaterThan value=5 fill=#FF0000 range=A1", "A1", ()),
    ("clearRules", "home.clearRules scope=selection", "A1", ("home.conditionalFormat kind=greaterThan value=5 fill=#FF0000 range=A1",)),
    ("validation", "data.validation range=A1 kind=whole min=1 max=100", "A1", ()),
    ("hyperlink", "insert.hyperlink url=https://example.com", "A1", ()),
    ("removeHyperlink", "insert.removeHyperlink", "A1", ("insert.hyperlink url=https://example.com",)),
    ("note", "insert.note text=ghi", "A1", ()),
    ("removeNote", "insert.removeNote", "A1", ("insert.note text=ghi",)),
    ("checkbox", "insert.checkbox range=A1", "A1", ()),
    ("toggleCheckbox", "cell.toggleCheckbox cell=E1", "E1", ("insert.checkbox range=E1",)),
    ("insertTable", "insert.table range=A1:B3", "A1:B3", ()),
    ("formatAsTable", "home.formatAsTable range=A1:B3", "A1:B3", ()),
    ("symbol", "insert.symbol symbol=Ω", "A1", ()),
    ("autoSum", "home.autoSum", "A4", ()),
    ("insertFunction", "formula.insertFunction formula==SUM(A2:A3)", "A1", ()),
    ("flashFill_data", "data.flashFill range=C1:C3", "C1:C3", ("cell.set cell=C1 text=x",)),
    ("flashFill_edit", "edit.flashFill range=C1:C3", "C1:C3", ("cell.set cell=C1 text=x",)),
    ("trimWhitespace", "data.trimWhitespace range=C1", "C1", ('cell.set cell=C1 "text=  a  b  "',)),
    ("removeDuplicates", "data.removeDuplicates range=A1:A4", "A1:A4", ("cell.set cell=A4 text=10",)),
    ("subtotal", "data.subtotal range=A1:B3", "A1:B3", ()),
    ("consolidate", "data.consolidate sources=A1:A3 destination=F1", "A1", ("cell.set cell=F1 text=keep",)),
    ("describe", "analysis.describe range=A1:A3 destination=F1", "A1", ("cell.set cell=F1 text=keep",)),
    ("goalSeek", "whatif.goalSeek targetCell=G1 targetValue=50 changingCell=A1", "A1", ("cell.set cell=G1 text==A1*2",)),
    ("solver", "solver.run objective=G1 goal=value value=50 variables=A1", "A1", ("cell.set cell=G1 text==A1*2",)),
    ("scenarioApply", "whatif.scenarioApply name=S1", "A1", ("whatif.scenarioSave name=S1 cells=A1 values=99",)),
    ("dataTable", "whatif.dataTable range=F1:G3 columnInput=A1", "F1", ("cell.set cell=G1 text==A1*2", "cell.set cell=F2 text=1", "cell.set cell=F3 text=2")),
    ("changeSpelling", "review.changeSpelling cell=B1 from=khoá to=khoa all=false", "B1", ()),
    ("translate", "review.translate range=B1 destination=B1", "B1", ()),
    ("pivotCreate", "pivot.create source=A1:B3 destination=F1 values=A", "A1", ("cell.set cell=F1 text=keep",)),
    ("advancedFilter_copy", "data.advancedFilter range=A1:A3 copyTo=F1 mode=copy", "A1", ("cell.set cell=F1 text=keep",)),
    ("sparkline", "sparkline.insert source=A1:A3 destination=F1", "A1", ()),
    ("rowFormat", "row.format range=1 size=40", "A1", ()),
    ("columnFormat", "column.format range=A size=30", "A1", ()),
    ("rowInsert", "row.insert at=2", "A1", ()),
    ("rowDelete", "row.delete at=2", "A1", ()),
    ("columnInsert", "column.insert at=B", "A1", ()),
    ("columnDelete", "column.delete at=B", "A1", ()),
    ("filter", "data.filter range=A1:A3", "A1:A3", ()),
    ("group", "data.group rows=2:3", "A1", ()),
    ("newComment", "review.newComment cell=A1 text=bl", "A1", ()),
    ("convertToComments", "review.convertToComments", "A1", ("insert.note text=ghi",)),
    ("importCsv", "file.importCsv path=in.csv sheet=\"Trang 1\"", "A1", ()),
    ("tableTotalRow", "table.totalRow enabled=true", "A1", None),  # special
    ("allowEditRanges_add", "review.allowEditRanges action=add title=R range=A1", "A1", ()),
    ("lockCell_unlock", "review.lockCell range=A1 locked=false", "A1", ()),
]
for name, cmd, sel, pre in W:
    if pre is None:
        continue
    add("locked:" + name, cmd, sel, pre)

# --- Same writes on unlocked cells must still work --------------------------------------------
UNL = ["cell.set", "paste", "replace", "fill_down", "fillDown_ribbon", "clear", "clearFormat", "cut", "sort",
       "bold", "numberFormat", "fontColor", "fillColor", "borders", "conditionalFormat", "validation",
       "hyperlink", "note", "checkbox", "symbol", "insertFunction", "currency", "wrapText", "alignCenter"]
for name, cmd, sel, pre in W:
    if name in UNL:
        add("unlocked:" + name, cmd, sel, tuple(pre) + (UNLOCK_A,), expect="allow")

# --- Mixed range A1 locked, A2 unlocked -------------------------------------------------------
for name, cmd in [("fill_down", "edit.fill direction=down range=A1:A2"), ("fillDown_ribbon", "home.fillDown"),
                  ("clear", "home.clear"), ("clearFormat", "home.clearFormat"), ("bold", "home.bold"),
                  ("numberFormat", "home.numberFormat code=0.00%"), ("fillColor", "home.fillColor colour=#FFFF00"),
                  ("cut", "edit.cut"), ("sort", "data.sort keys=A range=A1:A2"),
                  ("replace", "edit.replace query=0 replacement=9 range=A1:A2"),
                  ("validation", "data.validation range=A1:A2 kind=whole min=1 max=100"),
                  ("conditionalFormat", "home.conditionalFormat kind=greaterThan value=5 fill=#FF0000 range=A1:A2")]:
    add("mixed:" + name, cmd, "A1:A2", (UNLOCK_A2,))
add("mixed:paste_partial", "edit.paste \"text=7\n8\"", "A1:A2", (UNLOCK_A2,), expect="allow")

# --- Protection options ------------------------------------------------------------------------
add("opt:formatCells_bold", "home.bold", "A1", protect=PROTECT + " formatCells=true", expect="allow")
add("opt:formatCells_fillColor", "home.fillColor colour=#FFFF00", "A1", protect=PROTECT + " formatCells=true", expect="allow")
add("opt:formatCells_numberFormat", "home.numberFormat code=0.00%", "A1", protect=PROTECT + " formatCells=true", expect="allow")
add("opt:formatCells_value", "cell.set cell=A1 text=5", "A1", protect=PROTECT + " formatCells=true")
add("opt:formatCells_clear", "home.clear", "A1", protect=PROTECT + " formatCells=true")
add("opt:formatCells_paste", "edit.paste text=5", "A1", protect=PROTECT + " formatCells=true")
add("opt:formatCells_merge", "home.mergeCells", "A1:B1", protect=PROTECT + " formatCells=true")
add("opt:formatCells_rowFormat", "row.format range=1 size=40", "A1", protect=PROTECT + " formatCells=true")
add("opt:formatRows_rowFormat", "row.format range=1 size=40", "A1", protect=PROTECT + " formatRows=true", expect="allow")
add("opt:formatRows_bold", "home.bold", "A1", protect=PROTECT + " formatRows=true")
add("opt:formatColumns_columnFormat", "column.format range=A size=30", "A1", protect=PROTECT + " formatColumns=true", expect="allow")
add("opt:formatColumns_bold", "home.bold", "A1", protect=PROTECT + " formatColumns=true")
add("opt:insertRows_insert", "row.insert at=5", "A1", protect=PROTECT + " insertRows=true", expect="allow")
add("opt:insertRows_delete", "row.delete at=5", "A1", protect=PROTECT + " insertRows=true")
add("opt:insertColumns_insert", "column.insert at=E", "A1", protect=PROTECT + " insertColumns=true", expect="allow")
add("opt:deleteRows_delete", "row.delete at=5", "A1", protect=PROTECT + " deleteRows=true", expect="allow")
add("opt:deleteColumns_delete", "column.delete at=E", "A1", protect=PROTECT + " deleteColumns=true", expect="allow")
add("opt:autofilter_filter", "data.filter range=A1:A3", "A1:A3", protect=PROTECT + " autofilter=true", expect="allow")
add("opt:autofilter_bold", "home.bold", "A1", protect=PROTECT + " autofilter=true")
add("opt:sort_unlocked", "data.sort keys=A range=A1:A3", "A1:A3", pre=(UNLOCK_A,), protect=PROTECT + " sort=true", expect="allow")
add("opt:sort_locked", "data.sort keys=A range=A1:A3", "A1:A3", protect=PROTECT + " sort=true", expect="observe")
add("opt:sort_value", "cell.set cell=A1 text=5", "A1", protect=PROTECT + " sort=true")

# --- Password-protected sheet: same refusal ----------------------------------------------------
add("pw:bold", "home.bold", "A1", protect=PROTECT + " password=abc")
add("pw:unprotect_wrong", "review.unprotectSheet password=sai", "A1", protect=PROTECT + " password=abc")
add("pw:unprotect_ok_then_bold", "home.bold", "A1", pre=(), protect=PROTECT + " password=abc\nreview.unprotectSheet password=abc", expect="allow")


# --- Vòng 2: sửa tham số và thử thêm các trường hợp biên ---------------------------------------
NOPROT = "selection.set cell=A1 range=A1"  # không bảo vệ (đối chứng)
ALL_UNLOCK = "review.lockCell range=A1:J10 locked=false"
FMT = ("selection.set cell=A1 range=A1", "home.numberFormat code=0.0", "home.alignTop", "home.increaseIndent", "home.bold")
R2 = [
    ("fill_series2", "edit.fill direction=down range=A1:A4", "A1:A4", ()),
    ("fill_up", "edit.fill direction=up range=A1:A3", "A1:A3", ()),
    ("sort2", "data.sort keys=A:desc range=A1:A3 expand=no", "A1:A3", ()),
    ("sort_expand", "data.sort keys=A:desc range=A1:A3 expand=yes", "A1:A3", ()),
    ("validation2", "data.validation range=A1 kind=integer min=0 max=100 mode=stop", "A1", ()),
    ("symbol2", "insert.symbol symbol=Ω", "D1", ()),
    ("manageRules_delete", "home.manageRules action=delete index=1", "A1", ("home.conditionalFormat kind=greaterThan value=5 fill=FF0000 range=A1",)),
    ("pivotCreate2", "pivot.create source=H1:I2 destination=F1 rows=Tên values=Số", "A1", ("cell.set cell=H1 text=Tên", "cell.set cell=I1 text=Số", "cell.set cell=H2 text=a", "cell.set cell=I2 text=1", "cell.set cell=F1 text=keep")),
    ("sparkline2", "sparkline.insert source=A1:C1 destination=F1", "A1", ()),
    ("rowFormat2", "row.format range=A1 size=40", "A1", ()),
    ("columnFormat2", "column.format range=A1 size=30", "A1", ()),
    ("rowHide", "row.format range=A1 visibility=hidden", "A1", ()),
    ("translate_dest", "review.translate range=B1 destination=F1", "B1", ("cell.set cell=F1 text=keep",)),
    ("translate_text_dest", "review.translate text=hello from=en to=vi destination=F1", "F1", ("cell.set cell=F1 text=keep",)),
    ("flashFill_pattern", "data.flashFill range=D1:D3", "D1:D3", ('cell.set cell=C1 "text=Nguyen An"', 'cell.set cell=C2 "text=Tran Binh"', 'cell.set cell=C3 "text=Le Cuong"', "cell.set cell=D1 text=An")),
    ("flashFill_edit_pattern", "edit.flashFill range=D1:D3", "D1:D3", ('cell.set cell=C1 "text=Nguyen An"', 'cell.set cell=C2 "text=Tran Binh"', 'cell.set cell=C3 "text=Le Cuong"', "cell.set cell=D1 text=An")),
    ("clearFormat_fmt", "home.clearFormat", "A1", FMT),
    ("alignBottom_fmt", "home.alignBottom", "A1", FMT),
    ("decreaseIndent_fmt", "home.decreaseIndent", "A1", FMT),
    ("bold_toggle_off_fmt", "home.bold", "A1", FMT),
    ("paste_internal", "edit.paste useInternal=true", "A1", ("cell.set cell=C5 text=x", "selection.set cell=C5 range=C5", "edit.copy")),
    ("pasteSpecial_add", "edit.pasteSpecial what=values operation=add", "A1", ("cell.set cell=C5 text=1", "selection.set cell=C5 range=C5", "edit.copy")),
    ("pasteSpecial_formats", "edit.pasteSpecial what=formats", "A1", ("cell.set cell=C5 text=1", "selection.set cell=C5 range=C5", "home.bold", "edit.copy")),
    ("cut_unlocked_paste_locked", "edit.paste useInternal=true", "A1", ("review.lockCell range=A2 locked=false", "selection.set cell=A2 range=A2", "edit.cut")),
    ("importCsv_newSheet_name", "file.importCsv path=in.csv sheet=Nhap", "A1", ()),
    ("whole_sheet_select_bold", "home.bold", "A1:J20", ()),
    ("equation", "insert.equation text=x+1 anchor=A1", "A1", ()),
    ("textbox", "object.insertTextBox text=hi anchor=A1", "A1", ()),
    ("smartChip", "object.insertSmartChip kind=link label=x target=https://example.com anchor=A1", "A1", ()),
    ("defineName", "formula.defineName name=Ten definition=A1", "A1", ()),
    ("recalculate", "formula.recalculate", "A1", ()),
    ("scenarioSave", "whatif.scenarioSave name=S2 cells=A1 values=5", "A1", ()),
    ("versionRestore", "history.versionRestore id=1", "A1", ("history.versionSave label=v1", "cell.set cell=A1 text=99")),
    ("trimWhitespace_locked_A1", "data.trimWhitespace range=A1:A3", "A1:A3", ()),
]
for name, cmd, sel, pre in R2:
    add("locked2:" + name, cmd, sel, pre, expect="observe" if name in ("importCsv_newSheet_name", "equation", "textbox", "smartChip", "defineName", "recalculate", "scenarioSave") else "refuse")
# đối chứng không bảo vệ (để tách lỗi tham số khỏi lỗi bảo vệ)
for name, cmd, sel, pre in [("replace_number", "edit.replace query=10 replacement=11", "A1", ()),
                            ("fill_down", "edit.fill direction=down range=A1:A3", "A1:A3", ()),
                            ("translate_dest", "review.translate range=B1 destination=F1", "B1", ("cell.set cell=F1 text=keep",)),
                            ("flashFill_pattern", "data.flashFill range=D1:D3", "D1:D3", ('cell.set cell=C1 "text=Nguyen An"', 'cell.set cell=C2 "text=Tran Binh"', 'cell.set cell=C3 "text=Le Cuong"', "cell.set cell=D1 text=An")),
                            ("symbol2", "insert.symbol symbol=Ω", "D1", ())]:
    add("unprot:" + name, cmd, sel, pre, protect=NOPROT, expect="observe")
# ô mở khoá phải ghi được
for name, cmd, sel, pre in [("replace_text", "edit.replace query=khoá replacement=mở ignoreAccents=false", "A1", ()),
                            ("fill_series2", "edit.fill direction=down range=A1:A4", "A1:A4", ()),
                            ("sort2", "data.sort keys=A:desc range=A1:A3 expand=no", "A1:A3", ()),
                            ("validation2", "data.validation range=A1 kind=integer min=0 max=100 mode=stop", "A1", ()),
                            ("symbol2", "insert.symbol symbol=Ω", "D1", ()),
                            ("textToColumns", "data.textToColumns range=C1 mode=delimited delimiter=, overwrite=true", "C1", ("cell.set cell=C1 text=a,b",)),
                            ("mergeCells", "home.mergeCells", "A1:B1", ()),
                            ("insertTable", "insert.table range=A1:B3", "A1:B3", ()),
                            ("autoSum", "home.autoSum", "A4", ()),
                            ("flashFill_pattern", "data.flashFill range=D1:D3", "D1:D3", ('cell.set cell=C1 "text=Nguyen An"', 'cell.set cell=C2 "text=Tran Binh"', 'cell.set cell=C3 "text=Le Cuong"', "cell.set cell=D1 text=An")),
                            ("paste_internal", "edit.paste useInternal=true", "A1", ("cell.set cell=C5 text=x", "selection.set cell=C5 range=C5", "edit.copy")),
                            ("toggleCheckbox", "cell.toggleCheckbox cell=E1", "E1", ("insert.checkbox range=E1",)),
                            ("translate_dest", "review.translate range=B1 destination=F1", "B1", ("cell.set cell=F1 text=keep",))]:
    add("unlocked2:" + name, cmd, sel, tuple(pre) + (ALL_UNLOCK,), expect="allow")
# vùng lẫn ô khoá/ô mở khoá
add("mixed2:paste_partial_row", "edit.paste \"text=7\t8\"", "A1", ("review.lockCell range=B1 locked=false",), expect="observe")
add("mixed2:replace_both", "edit.replace query=mười replacement=x", "A1", ("cell.set cell=A2 text=mười", "cell.set cell=A3 text=mười", UNLOCK_A2), expect="refuse")
add("mixed2:replace_only_unlocked", "edit.replace query=mười replacement=x", "A1", ("cell.set cell=A2 text=mười", UNLOCK_A2), expect="allow")
add("mixed2:sort2", "data.sort keys=A:desc range=A1:A2 expand=no", "A1:A2", (UNLOCK_A2,))
add("mixed2:fill_up", "edit.fill direction=up range=A1:A2", "A1:A2", (UNLOCK_A2,))
add("mixed2:textToColumns", "data.textToColumns range=A2 mode=delimited delimiter=, overwrite=true", "A2", ("cell.set cell=A2 text=x,y", UNLOCK_A2))
add("mixed2:mergeCells", "home.mergeCells", "A1:A2", (UNLOCK_A2,))
add("mixed2:insertTable", "insert.table range=A1:A2", "A1:A2", (UNLOCK_A2,))
add("mixed2:hyperlink", "insert.hyperlink url=https://example.com", "A1:A2", (UNLOCK_A2,))
add("mixed2:checkbox", "insert.checkbox range=A1:A2", "A1:A2", (UNLOCK_A2,))
# tuỳ chọn bảo vệ, vòng 2
add("opt2:formatRows_rowFormat", "row.format range=A1 size=40", "A1", protect=PROTECT + " formatRows=true", expect="allow")
add("opt2:formatColumns_columnFormat", "column.format range=A1 size=30", "A1", protect=PROTECT + " formatColumns=true", expect="allow")
add("opt2:default_rowFormat", "row.format range=A1 size=40", "A1")
add("opt2:default_columnFormat", "column.format range=A1 size=30", "A1")
add("opt2:formatCells_columnFormat", "column.format range=A1 size=30", "A1", protect=PROTECT + " formatCells=true")
add("opt2:sort_unlocked", "data.sort keys=A:desc range=A1:A3 expand=no", "A1:A3", pre=(UNLOCK_A,), protect=PROTECT + " sort=true", expect="allow")
add("opt2:sort_locked", "data.sort keys=A:desc range=A1:A3 expand=no", "A1:A3", protect=PROTECT + " sort=true", expect="observe")
add("opt2:formatCells_clearFormat", "home.clearFormat", "A1", pre=FMT, protect=PROTECT + " formatCells=true", expect="allow")
add("opt2:formatCells_conditionalFormat", "home.conditionalFormat kind=greaterThan value=5 fill=FF0000 range=A1", "A1", protect=PROTECT + " formatCells=true", expect="observe")
add("opt2:formatCells_validation", "data.validation range=A1 kind=integer min=0 max=100 mode=stop", "A1", protect=PROTECT + " formatCells=true", expect="observe")
add("opt2:formatCells_hyperlink", "insert.hyperlink url=https://example.com", "A1", protect=PROTECT + " formatCells=true", expect="observe")
add("opt2:formatCells_clearContents_keepsValue", "home.clear", "A1", protect=PROTECT + " formatCells=true")
add("opt2:formatCells_formatPainter", "edit.formatPainter source=D5", "A1", pre=("selection.set cell=D5 range=D5", "home.bold"), protect=PROTECT + " formatCells=true", expect="allow")
add("opt2:autofilter_default_filter", "data.filter range=A1:A3", "A1:A3", expect="observe")

def run(name, pre, protect, sel, cmd, expect):
    safe = name.replace(":", "_").replace(".", "_")
    a = sel.split(":")[0]
    lines = BASE + pre + [protect, f"selection.set cell={a} range={sel}", cmd]
    lines = "\n".join(lines).split("\n")
    probe_index = len(lines) - 1
    tail = [f"file.exportCsv path={safe}.csv"]
    script = "\n".join(lines + tail) + "\n"
    with open(os.path.join(WORK, safe + ".txt"), "w", encoding="utf-8") as f:
        f.write(script)
    r = subprocess.run([CLI, "script", "--json"], input=script.encode("utf-8"), capture_output=True, cwd=WORK)
    outs = [json.loads(l) for l in r.stdout.decode("utf-8").splitlines() if l.strip().startswith("{")]
    if len(outs) <= probe_index:
        last = outs[-1] if outs else {}
        return name, "SETUP-FAIL", f"dòng {len(outs)}: {lines[len(outs)-1] if outs else ''} -> {last.get('text')}", ""
    o = outs[probe_index]
    got = "allow" if o.get("success") else "refuse"
    csvtxt = ""
    p = os.path.join(WORK, safe + ".csv")
    if os.path.exists(p):
        with open(p, encoding="utf-8-sig") as f:
            csvtxt = " / ".join(",".join(r) for r in csv.reader(f) if any(r))[:120]
        os.remove(p)
    text = o.get("text") or ""
    names_protection = "bảo vệ" in text
    if expect == "observe":
        verdict = "QUAN-SÁT"
    elif expect == "refuse":
        if got == "allow":
            verdict = "LỖI"
        else:
            verdict = "ĐẠT" if names_protection else "KHÔNG-KẾT-LUẬN"
    else:  # allow
        if got == "allow":
            verdict = "ĐẠT"
        else:
            verdict = "LỖI" if names_protection else "KHÔNG-KẾT-LUẬN"
    return name, verdict, f"{got}: {o.get('text')}", csvtxt

with open(os.path.join(WORK, "in.csv"), "w", encoding="utf-8") as f:
    f.write("99,98\n")
rows = []
for spec in P:
    if FILTER and FILTER not in spec[0]:
        continue
    rows.append(run(*spec))
for name, verdict, txt, csvtxt in rows:
    print(f"{verdict}\t{name}\t{txt}\t{csvtxt}")
print("TỔNG:", len(rows), "ĐẠT:", sum(r[1] == "ĐẠT" for r in rows), "LỖI:", sum(r[1] == "LỖI" for r in rows),
      "SETUP-FAIL:", sum(r[1] == "SETUP-FAIL" for r in rows), "QUAN-SÁT:", sum(r[1] == "QUAN-SÁT" for r in rows),
      "KHÔNG-KẾT-LUẬN:", sum(r[1] == "KHÔNG-KẾT-LUẬN" for r in rows))
