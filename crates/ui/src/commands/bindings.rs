use vietcell_i18n::t;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathKind {
    Toolbar,
    Editor,
    Grid,
    SheetMenu,
    SheetTab,
}
#[derive(Clone, Copy, Debug)]
pub struct Binding {
    pub command: &'static str,
    pub label: &'static str,
    pub kind: PathKind,
}
pub const BINDINGS: &[Binding] = &[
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
        command: "selection.set",
        label: t!("Select cell"),
        kind: PathKind::Grid,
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
