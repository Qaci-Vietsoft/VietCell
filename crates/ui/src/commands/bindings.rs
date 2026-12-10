use vietcell_i18n::t;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathKind {
    Toolbar,
    Editor,
    Grid,
}
#[derive(Clone, Copy, Debug)]
pub struct Binding {
    pub command: &'static str,
    pub label: &'static str,
    pub kind: PathKind,
}
pub const BINDINGS: &[Binding] = &[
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
