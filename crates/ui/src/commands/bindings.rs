use vietcell_i18n::t;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathKind {
    Toolbar,
    Editor,
    Grid,
    SheetMenu,
    SheetTab,
    FileMenu,
    Ribbon,
    RecoveryDialog,
}
#[derive(Clone, Copy, Debug)]
pub struct Binding {
    pub command: &'static str,
    pub label: &'static str,
    pub kind: PathKind,
}
pub const BINDINGS: &[Binding] = &[
    Binding {
        command: "row.format",
        label: t!("Format rows"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "column.format",
        label: t!("Format columns"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "edit.findAll",
        label: t!("Find all"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "edit.replace",
        label: t!("Replace"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "edit.goTo",
        label: t!("Go To..."),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "edit.goToSpecial",
        label: t!("Go To Special..."),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "edit.fill",
        label: t!("Fill series"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.sort",
        label: t!("Sort rows"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.removeDuplicates",
        label: t!("Remove duplicates"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "file.recoveryRecord",
        label: t!("Record recovery copy"),
        kind: PathKind::FileMenu,
    },
    Binding {
        command: "file.recoveryList",
        label: t!("Recover unsaved work"),
        kind: PathKind::FileMenu,
    },
    Binding {
        command: "file.recoveryRestore",
        label: t!("Restore recovery copy"),
        kind: PathKind::RecoveryDialog,
    },
    Binding {
        command: "file.recoveryDefer",
        label: t!("Keep recovery copy for later"),
        kind: PathKind::RecoveryDialog,
    },
    Binding {
        command: "print.printers",
        label: t!("List system printers"),
        kind: PathKind::FileMenu,
    },
    Binding {
        command: "print.submit",
        label: t!("Print"),
        kind: PathKind::FileMenu,
    },
    Binding {
        command: "page.setup",
        label: t!("Page setup"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "page.printArea",
        label: t!("Set print area from selection"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "page.setBackground",
        label: t!("Background"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "page.clearBackground",
        label: t!("Clear Background"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "print.preview",
        label: t!("Print preview"),
        kind: PathKind::FileMenu,
    },
    Binding {
        command: "file.exportPdf",
        label: t!("Export PDF"),
        kind: PathKind::FileMenu,
    },
    Binding {
        command: "file.formats",
        label: t!("Supported file formats"),
        kind: PathKind::FileMenu,
    },
    Binding {
        command: "insert.note",
        label: t!("Edit note"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "insert.removeNote",
        label: t!("Remove note"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "formula.defineName",
        label: t!("Defined names"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "formula.deleteName",
        label: t!("Delete defined name"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "formula.calculationMode",
        label: t!("Calculation mode"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.autoSum",
        label: t!("Auto sum"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "formula.insertFunction",
        label: t!("Insert function"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "formula.recalculate",
        label: t!("Recalculate workbook"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "edit.copy",
        label: t!("Copy"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "edit.cut",
        label: t!("Cut"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "edit.paste",
        label: t!("Paste"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "edit.pasteSpecial",
        label: t!("Paste Special..."),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "edit.find",
        label: t!("Find"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "edit.formatPainter",
        label: t!("Copy formatting"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.clearFormat",
        label: t!("Clear formatting"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.fillRight",
        label: t!("Fill right"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "insert.hyperlink",
        label: t!("Link"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "insert.symbol",
        label: t!("Insert symbol"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.numberFormat",
        label: t!("Custom format"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.setLocale",
        label: t!("Spreadsheet settings"),
        kind: PathKind::FileMenu,
    },
    Binding {
        command: "assist.connect",
        label: t!("Connect the AI assistant"),
        kind: PathKind::FileMenu,
    },
    Binding {
        command: "insert.removeHyperlink",
        label: t!("Remove link"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "file.fromTemplate",
        label: t!("New from template"),
        kind: PathKind::FileMenu,
    },
    Binding {
        command: "home.bold",
        label: t!("Bold"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.italic",
        label: t!("Italic"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.underline",
        label: t!("Underline"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.alignLeft",
        label: t!("Align left"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.alignCenter",
        label: t!("Align centre"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.alignRight",
        label: t!("Align right"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.wrapText",
        label: t!("Wrap text"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.fillColor",
        label: t!("Fill colour"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.fontColor",
        label: t!("Font colour"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.fontName",
        label: t!("Font name"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.fontSize",
        label: t!("Font size"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.borders",
        label: t!("Borders"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.currency",
        label: t!("Currency"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.percent",
        label: t!("Percent"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.decimalIncrease",
        label: t!("More decimals"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.decimalDecrease",
        label: t!("Fewer decimals"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.clear",
        label: t!("Clear"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.fillDown",
        label: t!("Fill down"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "file.open",
        label: t!("Open workbook"),
        kind: PathKind::FileMenu,
    },
    Binding {
        command: "file.save",
        label: t!("Save workbook"),
        kind: PathKind::FileMenu,
    },
    Binding {
        command: "file.saveAs",
        label: t!("Save workbook as"),
        kind: PathKind::FileMenu,
    },
    Binding {
        command: "file.exportCsv",
        label: t!("Export CSV or TSV"),
        kind: PathKind::FileMenu,
    },
    Binding {
        command: "file.exportOds",
        label: t!("Export active sheet as ODS"),
        kind: PathKind::FileMenu,
    },
    Binding {
        command: "sheet.activate",
        label: t!("Select sheet"),
        kind: PathKind::SheetTab,
    },
    Binding {
        command: "sheet.add",
        label: t!("Insert sheet"),
        kind: PathKind::SheetMenu,
    },
    Binding {
        command: "sheet.rename",
        label: t!("Rename sheet"),
        kind: PathKind::SheetMenu,
    },
    Binding {
        command: "sheet.move",
        label: t!("Move sheet"),
        kind: PathKind::SheetMenu,
    },
    Binding {
        command: "sheet.copy",
        label: t!("Copy sheet"),
        kind: PathKind::SheetMenu,
    },
    Binding {
        command: "sheet.delete",
        label: t!("Delete sheet"),
        kind: PathKind::SheetMenu,
    },
    Binding {
        command: "sheet.visibility",
        label: t!("Sheet visibility"),
        kind: PathKind::SheetMenu,
    },
    Binding {
        command: "sheet.tabColour",
        label: t!("Tab colour"),
        kind: PathKind::SheetMenu,
    },
    Binding {
        command: "file.new",
        label: t!("New workbook"),
        kind: PathKind::Toolbar,
    },
    Binding {
        command: "history.undo",
        label: t!("Undo"),
        kind: PathKind::Toolbar,
    },
    Binding {
        command: "history.redo",
        label: t!("Redo"),
        kind: PathKind::Toolbar,
    },
    Binding {
        command: "document.close",
        label: t!("Close document"),
        kind: PathKind::Toolbar,
    },
    Binding {
        command: "cell.set",
        label: t!("Cell input"),
        kind: PathKind::Editor,
    },
    Binding {
        command: "assist.formula.draft",
        label: t!("Draft formula from description"),
        kind: PathKind::Editor,
    },
    Binding {
        command: "selection.set",
        label: t!("Select cell"),
        kind: PathKind::Grid,
    },
    Binding {
        command: "view.normal",
        label: t!("Normal view"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "view.pageBreakPreview",
        label: t!("Page Break Preview"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "view.pageLayout",
        label: t!("Page layout"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "view.gridlines",
        label: t!("Gridlines"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "view.headings",
        label: t!("Headings"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "view.zoom",
        label: t!("Zoom"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "view.zoom100",
        label: t!("Zoom 100%"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "view.freezeTopRow",
        label: t!("Freeze Top Row"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "view.freezeFirstColumn",
        label: t!("Freeze First Column"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "view.unfreezePanes",
        label: t!("Unfreeze Panes"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.alignTop",
        label: t!("Top align"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.alignMiddle",
        label: t!("Middle align"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.alignBottom",
        label: t!("Bottom align"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.mergeCells",
        label: t!("Merge cells"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.mergeAcross",
        label: t!("Merge across"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.mergeCenter",
        label: t!("Merge and centre"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.unmergeCells",
        label: t!("Unmerge cells"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.orientation",
        label: t!("Text orientation"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.conditionalFormat",
        label: t!("Conditional formatting"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.clearRules",
        label: t!("Clear rules"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.formatAsTable",
        label: t!("Format table"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.cellStyle",
        label: t!("Cell styles"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.increaseFontSize",
        label: t!("Increase font size"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.decreaseFontSize",
        label: t!("Decrease font size"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.strikethrough",
        label: t!("Strikethrough"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.filter",
        label: t!("Filter"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.clearFilter",
        label: t!("Clear"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.reapply",
        label: t!("Reapply"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.textToColumns",
        label: t!("Text to columns"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.flashFill",
        label: t!("Flash fill"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.trimWhitespace",
        label: t!("Trim whitespace"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.columnStats",
        label: t!("Column statistics"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.validation",
        label: t!("Data validation"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.group",
        label: t!("Group"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.ungroup",
        label: t!("Ungroup"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.subtotal",
        label: t!("Subtotal"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "review.spelling",
        label: t!("Spelling"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "review.workbookStatistics",
        label: t!("Workbook statistics"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "review.checkAccessibility",
        label: t!("Check accessibility"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "review.translate",
        label: t!("Translate"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "review.newComment",
        label: t!("New comment"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "review.protectSheet",
        label: t!("Protect sheet"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "review.protectWorkbook",
        label: t!("Protect workbook"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "formulas.tracePrecedents",
        label: t!("Trace Precedents"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "formulas.traceDependents",
        label: t!("Trace Dependents"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "formulas.removeArrows",
        label: t!("Remove Arrows"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "formulas.showFormulas",
        label: t!("Show Formulas"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "formulas.errorChecking",
        label: t!("Error Checking"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "formulas.evaluateFormula",
        label: t!("Evaluate Formula"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "formulas.watchWindow",
        label: t!("Watch Window"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "formulas.calculationOptions",
        label: t!("Calculation Options"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "formulas.calculateSheet",
        label: t!("Calculate Sheet"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "formulas.vnFunction",
        label: t!("Vietnamese functions"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "row.insert",
        label: t!("Insert rows"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "row.delete",
        label: t!("Delete rows"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "column.insert",
        label: t!("Insert columns"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "column.delete",
        label: t!("Delete columns"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "insert.checkbox",
        label: t!("Checkbox"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "insert.table",
        label: t!("Table"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "insert.equation",
        label: t!("Equation"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "object.insertImage",
        label: t!("Insert image"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "object.insertShape",
        label: t!("Insert shape"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "object.insertIcon",
        label: t!("Insert icon"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "object.insertSmartChip",
        label: t!("Smart Chip"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "object.insertTextBox",
        label: t!("Text box"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "object.insertWordArt",
        label: t!("WordArt"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "pageLayout.theme",
        label: t!("Themes"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "pageLayout.breaks",
        label: t!("Page breaks"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "page.setHeaderFooter",
        label: t!("Header & Footer"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "cell.toggleCheckbox",
        label: t!("Checkbox {address}"),
        kind: PathKind::Grid,
    },
    Binding {
        command: "view.freezePanes",
        label: t!("Freeze panes"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "macro.record",
        label: t!("Record action"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "macro.play",
        label: t!("Replay action"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "chart.insert",
        label: t!("Chart"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "sparkline.insert",
        label: t!("Sparklines"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "pivot.create",
        label: t!("Pivot table"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "pivot.recommend",
        label: t!("Recommended PivotTables"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.analyzeData",
        label: t!("Analyze data"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "whatif.goalSeek",
        label: t!("Goal Seek"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "analysis.forecastSheet",
        label: t!("Forecast Sheet"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "table.rename",
        label: t!("Rename table"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "table.resize",
        label: t!("Resize table"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "table.convertToRange",
        label: t!("Convert to range"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "table.headerRow",
        label: t!("Header row"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "table.totalRow",
        label: t!("Total row"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "table.firstColumn",
        label: t!("First column"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "table.lastColumn",
        label: t!("Last column"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "table.bandedRows",
        label: t!("Banded rows"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "table.bandedColumns",
        label: t!("Banded columns"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "table.style",
        label: t!("Table style"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "table.totalFunction",
        label: t!("Total function"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "review.previousComment",
        label: t!("Previous comment"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "review.nextComment",
        label: t!("Next comment"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "review.replyComment",
        label: t!("Reply to comment"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "review.resolveComment",
        label: t!("Resolve comment"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "review.deleteComment",
        label: t!("Delete comment"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "review.showComments",
        label: t!("Show comments"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "review.convertToComments",
        label: t!("Convert to comments"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "review.unprotectSheet",
        label: t!("Unprotect sheet"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "review.allowEditRanges",
        label: t!("Allow edit ranges"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "review.lockCell",
        label: t!("Lock cells"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.advancedFilter",
        label: t!("Advanced"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.filterBy",
        label: t!("Filter by"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.filterView",
        label: t!("Filter views"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.cleanupSuggestions",
        label: t!("Cleanup suggestions"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.consolidate",
        label: t!("Consolidate"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.relationship",
        label: t!("Create Relationship"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.hideDetail",
        label: t!("Hide Detail"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.showDetail",
        label: t!("Show Detail"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.showLevels",
        label: t!("Show outline levels"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "data.outlineSettings",
        label: t!("Outline settings"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.manageRules",
        label: t!("Manage rules"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.newCellStyle",
        label: t!("New cell style"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.increaseIndent",
        label: t!("Increase indent"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.decreaseIndent",
        label: t!("Decrease indent"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.doubleUnderline",
        label: t!("Double underline"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "home.shrinkToFit",
        label: t!("Shrink to fit"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "formulas.listNames",
        label: t!("List names"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "formulas.defineLambda",
        label: t!("Define LAMBDA"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "formulas.evalLet",
        label: t!("Evaluate LET"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "formulas.traceError",
        label: t!("Trace Error"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "formulas.selectPrecedents",
        label: t!("Select Precedents"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "formulas.selectDependents",
        label: t!("Select Dependents"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "analysis.describe",
        label: t!("Descriptive Statistics"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "whatif.dataTable",
        label: t!("Data Table"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "whatif.scenarioSave",
        label: t!("Save Scenario"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "whatif.scenarioApply",
        label: t!("Apply Scenario"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "whatif.scenarioDelete",
        label: t!("Delete Scenario"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "solver.run",
        label: t!("Solver"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "view.split",
        label: t!("Split"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "view.sheetView",
        label: t!("Sheet view"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "view.customViews",
        label: t!("Custom Views"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "sparkline.clear",
        label: t!("Clear sparkline"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "workbook.settings",
        label: t!("Workbook settings"),
        kind: PathKind::FileMenu,
    },
    Binding {
        command: "history.versionSave",
        label: t!("Save version"),
        kind: PathKind::FileMenu,
    },
    Binding {
        command: "history.versionList",
        label: t!("Version history"),
        kind: PathKind::FileMenu,
    },
    Binding {
        command: "history.versionRestore",
        label: t!("Restore version"),
        kind: PathKind::FileMenu,
    },
    Binding {
        command: "automation.script",
        label: t!("Command script"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "collab.share",
        label: t!("Share"),
        kind: PathKind::FileMenu,
    },
    Binding {
        command: "collab.lockRange",
        label: t!("Lock range"),
        kind: PathKind::FileMenu,
    },
    Binding {
        command: "review.addToDictionary",
        label: t!("Add to dictionary"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "review.changeSpelling",
        label: t!("Change spelling"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "pivot.refresh",
        label: t!("Refresh PivotTable"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "pivot.update",
        label: t!("Update PivotTable"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "pivot.delete",
        label: t!("Delete PivotTable"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "pivot.insertChart",
        label: t!("PivotChart"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "object.update",
        label: t!("Update object"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "object.delete",
        label: t!("Delete object"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "chart.update",
        label: t!("Update chart"),
        kind: PathKind::Ribbon,
    },
    Binding {
        command: "chart.delete",
        label: t!("Delete chart"),
        kind: PathKind::Ribbon,
    },
];
pub fn label(command: &str) -> &'static str {
    BINDINGS
        .iter()
        .find(|b| b.command == command)
        .map_or(command_fallback(), |b| b.label)
}
fn command_fallback() -> &'static str {
    t!("Command")
}
