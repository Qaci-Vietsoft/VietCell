//! What a command declares about itself.
//!
//! Every field here exists because some caller needs it and cannot discover it any other way.
//! The interface needs the label, the menu placement and the shortcut to draw a control; it needs
//! the enablement predicate to grey one out. The command line and the agent interface need the
//! identifier and the parameter schema to offer the command without reading the source. The
//! history needs to know whether the command is undoable. A recording needs to know whether it
//! is recordable.
//!
//! None of that is deducible from a function body, which is why a command is a declaration.

use core::fmt;
use vietcell_i18n::t;

use crate::cmd::outcome::Outcome;
use crate::cmd::params::ValidatedParams;

/// Why an identifier is not one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IdError {
    /// Nothing at all.
    Empty,
    /// One segment. An identifier is namespaced by the area it belongs to, so `bold` is not an
    /// identifier and `home.bold` is.
    NotNamespaced { found: String },
    /// A segment with no characters, which a doubled or trailing dot produces.
    EmptySegment { found: String },
    /// A character that may not appear in an identifier.
    BadCharacter { found: char, in_segment: String },
    /// A segment starting with something other than a lowercase letter.
    BadSegmentStart { found: String },
}

impl fmt::Display for IdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("a command identifier cannot be empty"),
            Self::NotNamespaced { found } => write!(
                f,
                "`{found}` is not namespaced; write the area it belongs to first, as in \
                 `home.bold`",
            ),
            Self::EmptySegment { found } => write!(
                f,
                "`{found}` has an empty segment; a doubled or trailing dot is not a namespace",
            ),
            Self::BadCharacter { found, in_segment } => write!(
                f,
                "`{found}` cannot appear in a command identifier, and does in `{in_segment}`",
            ),
            Self::BadSegmentStart { found } => write!(
                f,
                "the segment `{found}` must start with a lowercase letter",
            ),
        }
    }
}

impl core::error::Error for IdError {}

/// A command's identifier: unique, stable, and the same in every language.
///
/// Namespaced by area, dot-separated, each segment starting with a lowercase letter:
/// `home.bold`, `data.sortAscending`, `cell.set`. The namespace is not decoration — a primitive
/// data operation keeps its own identifier regardless of where any menu happens to put it, which
/// is what lets an automation script survive a redesign of the interface.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CommandId(String);

impl CommandId {
    /// Validate an identifier.
    ///
    /// # Errors
    ///
    /// An [`IdError`] naming what is wrong with it.
    pub fn new(id: impl Into<String>) -> Result<Self, IdError> {
        let id = id.into();
        if id.is_empty() {
            return Err(IdError::Empty);
        }

        let segments: Vec<&str> = id.split('.').collect();
        if segments.len() < 2 {
            return Err(IdError::NotNamespaced { found: id });
        }
        for segment in &segments {
            if segment.is_empty() {
                return Err(IdError::EmptySegment { found: id });
            }
            if !segment
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_lowercase())
            {
                return Err(IdError::BadSegmentStart {
                    found: (*segment).to_owned(),
                });
            }
            if let Some(found) = segment.chars().find(|c| !c.is_ascii_alphanumeric()) {
                return Err(IdError::BadCharacter {
                    found,
                    in_segment: (*segment).to_owned(),
                });
            }
        }
        Ok(Self(id))
    }

    /// The identifier as written.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The area it belongs to: the part before the first dot.
    pub fn area(&self) -> &str {
        self.0.split('.').next().unwrap_or(&self.0)
    }
}

impl fmt::Display for CommandId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// What kind of value a parameter takes.
///
/// Deliberately small. A parameter whose kind is not here is a sign the command wants a structure
/// the automation surfaces could not express anyway.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ParamKind {
    /// A number.
    Number,
    /// Text.
    Text,
    /// True or false.
    Logical,
    /// A cell address in A1 notation.
    Cell,
    /// A range in A1 notation.
    Range,
    /// One of a closed set of names, listed in the parameter's declaration.
    Choice,
}

impl ParamKind {
    /// A stable name for the kind, for a listing an automation client reads. Not translated.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Number => "number",
            Self::Text => "text",
            Self::Logical => "logical",
            Self::Cell => "cell",
            Self::Range => "range",
            Self::Choice => "choice",
        }
    }
}

/// One parameter a command takes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamSpec {
    /// The name a caller supplies it under. Stable and untranslated, like the identifier.
    pub name: &'static str,
    /// What kind of value it takes.
    pub kind: ParamKind,
    /// The English text describing it, which is the translation key for its help.
    pub label: &'static str,
    /// The value used when the caller omits it. `None` means the parameter is required.
    ///
    /// A default is written here rather than inside the command body so a listing can show it
    /// and a result can report that it was applied.
    pub default: Option<&'static str>,
    /// For [`ParamKind::Choice`], the names it accepts. Empty for every other kind.
    pub choices: &'static [&'static str],
}

impl ParamSpec {
    /// A required parameter.
    pub const fn required(name: &'static str, kind: ParamKind, label: &'static str) -> Self {
        Self {
            name,
            kind,
            label,
            default: None,
            choices: &[],
        }
    }

    /// An optional parameter with the value used when it is omitted.
    pub const fn optional(
        name: &'static str,
        kind: ParamKind,
        label: &'static str,
        default: &'static str,
    ) -> Self {
        Self {
            name,
            kind,
            label,
            default: Some(default),
            choices: &[],
        }
    }

    /// A parameter that takes one of a closed set of names.
    pub const fn choice(
        name: &'static str,
        label: &'static str,
        choices: &'static [&'static str],
        default: Option<&'static str>,
    ) -> Self {
        Self {
            name,
            kind: ParamKind::Choice,
            label,
            default,
            choices,
        }
    }

    /// Whether the caller must supply it.
    pub const fn is_required(&self) -> bool {
        self.default.is_none()
    }
}

/// Where a command appears in the interface, as a path of translation keys.
///
/// Keys rather than text, because the path is shown to a person and a Vietnamese user must see a
/// Vietnamese path. `None` means the command has no menu placement — a primitive for automation,
/// or something reached only by shortcut.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MenuPath(pub &'static [&'static str]);

impl MenuPath {
    /// The segments, outermost first.
    pub const fn segments(self) -> &'static [&'static str] {
        self.0
    }
}

/// A keyboard shortcut, written in a stable untranslated form.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Shortcut {
    pub control: bool,
    pub shift: bool,
    pub alt: bool,
    /// The key, as a stable name: `B`, `F2`, `Enter`.
    pub key: &'static str,
}

impl Shortcut {
    /// A shortcut with a modifier combination.
    pub const fn new(control: bool, shift: bool, alt: bool, key: &'static str) -> Self {
        Self {
            control,
            shift,
            alt,
            key,
        }
    }

    /// Control and a key.
    pub const fn control(key: &'static str) -> Self {
        Self::new(true, false, false, key)
    }
}

impl fmt::Debug for Shortcut {
    /// The same as Display. A shortcut's identity *is* `Ctrl+B`; the derived form,
    /// `Shortcut { control: true, shift: false, alt: false, key: "B" }`, is four facts a reader
    /// has to reassemble, and it makes a failing assertion about a command unreadable.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self}")
    }
}

impl fmt::Display for Shortcut {
    /// `Ctrl+Shift+B`. Not translated: a shortcut is written the same way everywhere, and a
    /// recording that quoted a translated modifier name would stop working in another language.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.control {
            f.write_str("Ctrl+")?;
        }
        if self.shift {
            f.write_str("Shift+")?;
        }
        if self.alt {
            f.write_str("Alt+")?;
        }
        f.write_str(self.key)
    }
}

/// Whether a command changes the document, and so whether undo has anything to undo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Undo {
    /// Changes the document. One undo step per successful execution.
    #[default]
    Undoable,
    /// Changes only what is displayed. No undo step, so undoing after it does not swallow the
    /// edit before it.
    ViewOnly,
}

/// Whether a command belongs in a recording.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Recording {
    /// Recorded, so a script can replay it.
    #[default]
    Recordable,
    /// Not recorded. A command whose purpose is to interrupt a running script must never be
    /// recorded, or replaying the recording would stop its own run.
    Excluded,
}

/// Facts an enablement predicate reads.
///
/// A plain record rather than a borrow of the whole session, so a predicate cannot reach for
/// something it was not given and cannot change anything. It grows as predicates need more; each
/// field here is one some command actually asked for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct State {
    /// Whether a document is open at all.
    pub has_document: bool,
    /// Whether the open document has unsaved changes.
    pub modified: bool,
    /// Whether there is an undo step to take.
    pub can_undo: bool,
    /// Whether there is a redo step to take.
    pub can_redo: bool,
    /// How many cells the selection covers. Zero when nothing is selected.
    pub selected_cells: u64,
}

/// Whether a command can run, and why not when it cannot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Enabled {
    /// It can run.
    Yes,
    /// It cannot. `reason` is the English text explaining why, which is the translation key the
    /// interface shows and which assistive technology announces.
    No { reason: &'static str },
}

impl Enabled {
    /// Whether this is [`Enabled::Yes`].
    pub const fn is_yes(&self) -> bool {
        matches!(self, Self::Yes)
    }

    /// The reason it cannot run, when it cannot.
    pub const fn reason(&self) -> Option<&'static str> {
        match self {
            Self::Yes => None,
            Self::No { reason } => Some(reason),
        }
    }
}

/// What a command may do to the engine.
///
/// The seam between a command and the state it changes. It is small now and grows as commands
/// arrive: every method here is a capability some command needed, which is the opposite of an
/// interface assembled in advance against guesses.
pub trait Workspace {
    fn document_id(&self) -> Option<crate::session::DocumentId> {
        None
    }
    fn content_snapshot(&self) -> Option<std::sync::Arc<dyn crate::session::content::Content>> {
        None
    }
    fn recovery_store(&self) -> Option<std::sync::Arc<crate::io::autosave::Store>> {
        None
    }
    fn recovery_checkpoint(&self) -> Option<&crate::io::autosave::Checkpoint> {
        None
    }
    fn command_set_recovery_checkpoint(
        &mut self,
        _checkpoint: Option<crate::io::autosave::Checkpoint>,
    ) -> Result<(), &'static str> {
        Err(t!("No workbook is open"))
    }
    fn command_mark_recovered(&mut self) -> Result<(), &'static str> {
        Err(t!("No workbook is open"))
    }
    fn clipboard(&self) -> Option<&std::sync::Arc<crate::cmd::clipboard::Clipboard>> {
        None
    }
    fn command_set_clipboard(
        &mut self,
        _clipboard: std::sync::Arc<crate::cmd::clipboard::Clipboard>,
    ) -> Result<(), &'static str> {
        Err(t!("The clipboard is unavailable"))
    }
    /// The facts an enablement predicate reads.
    fn state(&self) -> State;

    /// Mutation primitives are for registered command bodies only. `xtask boundary` checks
    /// calls to the `command_` methods outside `cmd/`; clients use `Session::execute`.
    fn command_content_mut(&mut self) -> Option<&mut dyn crate::session::content::Content> {
        None
    }
    fn content(&self) -> Option<&dyn crate::session::content::Content> {
        None
    }
    fn selection(&self) -> Option<&crate::session::Selection> {
        None
    }
    fn date_system(&self) -> Option<vietcell_core::serial::DateSystem> {
        None
    }
    fn file(&self) -> Option<&crate::session::FileInfo> {
        None
    }
    fn document_for_source(&self, _path: &std::path::Path) -> Option<crate::session::DocumentId> {
        None
    }
    fn locale(&self) -> Option<&crate::locale::Selection> {
        None
    }
    /// The configured assistant, if one has been wired in. `None` is the default for every
    /// workspace that never called `Session::with_assist_hook`, which is every workspace in a
    /// test and every session until a client opts in.
    fn assist_hook(&self) -> Option<&std::sync::Arc<dyn crate::assist_hook::FormulaDraftHook>> {
        None
    }
    /// The hook that validates, stores and enables a pasted assistant credential, if one has
    /// been wired in. `None` is the default for every workspace that never called
    /// `Session::with_assist_connect_hook`.
    fn assist_connect_hook(
        &self,
    ) -> Option<&std::sync::Arc<dyn crate::assist_hook::AssistConnectHook>> {
        None
    }
    fn print_service(&self) -> Option<&std::sync::Arc<dyn crate::print_hook::PrintService>> {
        None
    }
    fn command_set_locale(
        &mut self,
        _selection: crate::locale::Selection,
    ) -> Result<(), &'static str> {
        Err(t!("The locale cannot be changed here"))
    }
    fn history_group_depth(&self) -> usize {
        0
    }
    fn command_set_file(&mut self, _file: crate::session::FileInfo) -> Result<(), &'static str> {
        Err(t!("No workbook is open"))
    }
    fn command_set_selection(
        &mut self,
        _selection: crate::session::Selection,
    ) -> Result<(), &'static str> {
        Err(t!("No workbook is open"))
    }
    fn command_open_document(
        &mut self,
        _content: std::sync::Arc<dyn crate::session::content::Content>,
        _selection: crate::session::Selection,
        _system: vietcell_core::serial::DateSystem,
    ) -> Result<crate::session::DocumentId, &'static str> {
        Err(t!("Document creation is unavailable"))
    }
    fn command_activate_document(
        &mut self,
        _id: crate::session::DocumentId,
    ) -> Result<(), &'static str> {
        Err(t!("No workbook is open"))
    }
    fn command_mark_saved(&mut self) -> Result<(), &'static str> {
        Err(t!("No workbook is open"))
    }
    fn command_close_document(
        &mut self,
        _decision: Option<crate::session::lifecycle::CloseDecision>,
    ) -> Result<(), &'static str> {
        Err(t!("No workbook is open"))
    }
    fn command_undo(&mut self) -> Result<(), &'static str> {
        Err(t!("Nothing to undo"))
    }
    fn command_redo(&mut self) -> Result<(), &'static str> {
        Err(t!("Nothing to redo"))
    }
    fn command_group_begin(&mut self) -> Result<(), &'static str> {
        Err(t!("No workbook is open"))
    }
    fn command_group_end(&mut self) -> Result<(), &'static str> {
        Err(t!("No undo group is open"))
    }
    fn command_group_rollback(&mut self) -> Result<(), &'static str> {
        Err(t!("No undo group is open"))
    }
    fn command_abort_groups(&mut self) -> usize {
        0
    }
}

/// Whether a command can run in a given state.
pub type EnablementFn = fn(State) -> Enabled;

/// What a command does.
pub type RunFn = fn(&mut dyn Workspace, &ValidatedParams) -> Outcome;

/// Everything a command declares about itself.
///
/// A function pointer rather than a closure for `enabled` and `run`, so a `CommandSpec` is plain
/// data: it can be a constant, compared, and listed without being executed.
#[derive(Clone)]
pub struct CommandSpec {
    /// Unique, stable, language-independent.
    pub id: CommandId,
    /// The English text of the label, which is its translation key.
    pub label: &'static str,
    /// The English text of the one-line description, which is its translation key.
    pub description: &'static str,
    /// Where it appears in the interface, if anywhere.
    pub menu: Option<MenuPath>,
    /// Its keyboard shortcut, if it has one.
    pub shortcut: Option<Shortcut>,
    /// The parameters it takes, in the order a listing shows them.
    pub params: &'static [ParamSpec],
    /// Whether it can run in a given state.
    pub enabled: EnablementFn,
    /// Whether it changes the document.
    pub undo: Undo,
    /// Whether it belongs in a recording.
    pub recording: Recording,
    /// What it does.
    pub run: RunFn,
}

impl CommandSpec {
    /// Whether every required parameter is one a caller must supply.
    pub fn required_params(&self) -> impl Iterator<Item = &ParamSpec> {
        self.params.iter().filter(|p| p.is_required())
    }

    /// The parameter under a name.
    pub fn param(&self, name: &str) -> Option<&ParamSpec> {
        self.params.iter().find(|p| p.name == name)
    }

    /// Whether it can run in this state.
    pub fn enabled_in(&self, state: State) -> Enabled {
        (self.enabled)(state)
    }

    /// Whether executing it should add an undo step.
    pub const fn is_undoable(&self) -> bool {
        matches!(self.undo, Undo::Undoable)
    }

    /// Whether it belongs in a recording.
    pub const fn is_recordable(&self) -> bool {
        matches!(self.recording, Recording::Recordable)
    }
}

impl fmt::Debug for CommandSpec {
    /// Written by hand because a function pointer's derived Debug is an address, which makes two
    /// otherwise identical specs look different and a test failure unreadable.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CommandSpec")
            .field("id", &self.id)
            .field("label", &self.label)
            .field("menu", &self.menu)
            .field("shortcut", &self.shortcut)
            .field("params", &self.params)
            .field("undo", &self.undo)
            .field("recording", &self.recording)
            .finish_non_exhaustive()
    }
}

/// A command can always run. The predicate to use when nothing can make it inapplicable.
pub fn always(_state: State) -> Enabled {
    Enabled::Yes
}

/// A command that needs an open document.
pub fn needs_document(state: State) -> Enabled {
    if state.has_document {
        Enabled::Yes
    } else {
        Enabled::No {
            reason: t!("No workbook is open"),
        }
    }
}

/// A command that needs something selected.
pub fn needs_selection(state: State) -> Enabled {
    match needs_document(state) {
        Enabled::No { reason } => Enabled::No { reason },
        Enabled::Yes if state.selected_cells == 0 => Enabled::No {
            reason: t!("Select a cell or range first"),
        },
        Enabled::Yes => Enabled::Yes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_identifier_is_namespaced_and_lowercase_started() {
        for good in [
            "home.bold",
            "data.sortAscending",
            "cell.set",
            "range.setValues",
            "automate.stopAction",
            "view.freeze.panes",
            "a.b",
            "home.bold2",
        ] {
            assert!(CommandId::new(good).is_ok(), "`{good}` is an identifier");
        }
    }

    #[test]
    fn an_identifier_that_is_not_namespaced_is_refused() {
        let error = CommandId::new("bold").expect_err("one segment is not namespaced");
        assert_eq!(
            error,
            IdError::NotNamespaced {
                found: "bold".to_owned(),
            },
        );
        assert!(
            error.to_string().contains("home.bold"),
            "the message should show what one looks like: {error}",
        );
    }

    #[test]
    fn a_malformed_identifier_is_refused_with_what_is_wrong() {
        /// Named so the array of cases below stays readable.
        type Expectation = fn(&IdError) -> bool;

        let cases: [(&str, Expectation); 7] = [
            ("", |e| matches!(e, IdError::Empty)),
            ("home.", |e| matches!(e, IdError::EmptySegment { .. })),
            (".bold", |e| matches!(e, IdError::EmptySegment { .. })),
            ("home..bold", |e| matches!(e, IdError::EmptySegment { .. })),
            ("Home.bold", |e| {
                matches!(e, IdError::BadSegmentStart { .. })
            }),
            ("home.Bold", |e| {
                matches!(e, IdError::BadSegmentStart { .. })
            }),
            ("home.bold-italic", |e| {
                matches!(e, IdError::BadCharacter { found: '-', .. })
            }),
        ];
        for (text, matches_expected) in cases {
            let error = CommandId::new(text)
                .err()
                .unwrap_or_else(|| unreachable!("`{text}` must be refused"));
            assert!(matches_expected(&error), "`{text}` gave {error:?}");
        }
    }

    #[test]
    fn an_identifier_reports_the_area_it_belongs_to() {
        let id = CommandId::new("data.sortAscending").expect("an identifier");
        assert_eq!(id.area(), "data");
        assert_eq!(id.as_str(), "data.sortAscending");
        assert_eq!(id.to_string(), "data.sortAscending");
    }

    #[test]
    fn an_identifier_is_the_same_whatever_the_language() {
        // There is nothing to vary: no locale is an input and no global is read. What a test can
        // check is that the identifier is plain ASCII, so nothing invites a localised spelling.
        let id = CommandId::new("home.bold").expect("an identifier");
        assert!(id.as_str().is_ascii());
    }

    #[test]
    fn a_required_parameter_has_no_default_and_an_optional_one_does() {
        let required = ParamSpec::required("range", ParamKind::Range, "Range");
        assert!(required.is_required());
        assert_eq!(required.default, None);

        let optional = ParamSpec::optional("bold", ParamKind::Logical, "Bold", "true");
        assert!(!optional.is_required());
        assert_eq!(
            optional.default,
            Some("true"),
            "the default is declared here, not buried in the command body, so a listing can \
             show it and a result can say it was applied",
        );
    }

    #[test]
    fn a_choice_parameter_lists_what_it_accepts() {
        const DIRECTIONS: &[&str] = &["up", "down", "left", "right"];
        let param = ParamSpec::choice("direction", "Direction", DIRECTIONS, Some("down"));
        assert_eq!(param.kind, ParamKind::Choice);
        assert_eq!(param.choices, DIRECTIONS);
        assert!(!param.is_required());
    }

    #[test]
    fn a_shortcut_is_written_the_same_way_in_every_language() {
        assert_eq!(Shortcut::control("B").to_string(), "Ctrl+B");
        assert_eq!(
            Shortcut::new(true, true, false, "B").to_string(),
            "Ctrl+Shift+B",
        );
        assert_eq!(
            Shortcut::new(true, true, true, "F2").to_string(),
            "Ctrl+Shift+Alt+F2",
        );
        assert_eq!(
            Shortcut::new(false, false, false, "Enter").to_string(),
            "Enter"
        );
        assert_eq!(
            format!("{:?}", Shortcut::control("B")),
            "Ctrl+B",
            "Debug reads the same as Display; the derived form is four facts to reassemble",
        );
        assert!(
            Shortcut::control("B").to_string().is_ascii(),
            "a recording quoting a translated modifier would stop working in another language",
        );
    }

    #[test]
    fn undo_and_recording_default_to_the_safe_answer() {
        assert_eq!(
            Undo::default(),
            Undo::Undoable,
            "forgetting to declare it should give an undo step, not lose one",
        );
        assert_eq!(
            Recording::default(),
            Recording::Recordable,
            "and should record, since a missing step in a recording is harder to notice than an \
             extra one",
        );
    }

    #[test]
    fn enablement_reports_a_reason_a_person_can_read() {
        let nothing_open = State::default();
        let refusal = needs_document(nothing_open);
        assert!(!refusal.is_yes());
        assert_eq!(refusal.reason(), Some("No workbook is open"));

        let open = State {
            has_document: true,
            ..State::default()
        };
        assert!(needs_document(open).is_yes());
        assert_eq!(always(nothing_open), Enabled::Yes);
    }

    #[test]
    fn a_selection_predicate_reports_the_first_thing_that_is_wrong() {
        let nothing = State::default();
        assert_eq!(
            needs_selection(nothing).reason(),
            Some("No workbook is open"),
            "with no document, the missing document is the reason, not the selection",
        );

        let open_nothing_selected = State {
            has_document: true,
            ..State::default()
        };
        assert_eq!(
            needs_selection(open_nothing_selected).reason(),
            Some("Select a cell or range first"),
        );

        let selected = State {
            has_document: true,
            selected_cells: 1,
            ..State::default()
        };
        assert!(needs_selection(selected).is_yes());
    }

    #[test]
    fn a_specs_debug_shows_its_identity_rather_than_a_function_address() {
        const PARAMS: &[ParamSpec] = &[ParamSpec::required("range", ParamKind::Range, "Range")];
        fn run(_w: &mut dyn Workspace, _p: &ValidatedParams) -> Outcome {
            Outcome::Done
        }
        let spec = CommandSpec {
            id: CommandId::new("home.bold").expect("an identifier"),
            label: "Bold",
            description: "Make the selected text bold",
            menu: Some(MenuPath(&["Home", "Font"])),
            shortcut: Some(Shortcut::control("B")),
            params: PARAMS,
            enabled: needs_selection,
            undo: Undo::Undoable,
            recording: Recording::Recordable,
            run,
        };

        let shown = format!("{spec:?}");
        for needle in ["home.bold", "Bold", "Ctrl+B", "range"] {
            assert!(shown.contains(needle), "{shown} must show {needle}");
        }
        assert!(
            !shown.contains("0x"),
            "a function address makes two identical specs look different: {shown}",
        );

        assert!(spec.is_undoable());
        assert!(spec.is_recordable());
        assert_eq!(spec.required_params().count(), 1);
        assert!(spec.param("range").is_some());
        assert!(spec.param("nonexistent").is_none());
    }

    #[test]
    fn a_command_with_no_menu_placement_is_expressible() {
        // A primitive for automation keeps its identifier regardless of any menu, which is what
        // lets a script survive a redesign of the interface.
        fn run(_w: &mut dyn Workspace, _p: &ValidatedParams) -> Outcome {
            Outcome::Done
        }
        let spec = CommandSpec {
            id: CommandId::new("range.setValues").expect("an identifier"),
            label: "Set range values",
            description: "Write values into a range",
            menu: None,
            shortcut: None,
            params: &[],
            enabled: needs_document,
            undo: Undo::Undoable,
            recording: Recording::Recordable,
            run,
        };
        assert_eq!(spec.menu, None);
        assert_eq!(spec.id.area(), "range");
    }

    #[test]
    fn a_menu_path_is_translation_keys_not_text() {
        let path = MenuPath(&["Home", "Font"]);
        assert_eq!(path.segments(), &["Home", "Font"]);
        // English source text, which is what the translation system keys on, so a Vietnamese
        // user sees a Vietnamese path.
        assert!(path.segments().iter().all(|s| s.is_ascii()));
    }

    #[test]
    fn a_parameter_kind_has_a_stable_untranslated_name() {
        let kinds = [
            (ParamKind::Number, "number"),
            (ParamKind::Text, "text"),
            (ParamKind::Logical, "logical"),
            (ParamKind::Cell, "cell"),
            (ParamKind::Range, "range"),
            (ParamKind::Choice, "choice"),
        ];
        for (kind, name) in kinds {
            assert_eq!(kind.as_str(), name);
            assert!(
                name.is_ascii(),
                "an automation client reads this in every locale"
            );
        }
        assert_eq!(kinds.len(), 6, "every kind is named");
    }
}
