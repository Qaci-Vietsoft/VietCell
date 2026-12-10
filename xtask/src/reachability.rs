//! Every registered command must be reachable from a surface, or carry a recorded reason it is
//! not.
//!
//! A command the interface cannot reach is not a smaller feature; it is a feature a person
//! cannot use, while the registry, the command line and the agent all report it as present. The
//! check compares three things that can each be right while the others are wrong: what the
//! registry holds, what the interface binds, and what is recorded as deliberately absent.
//!
//! The command line and the agent interface reach the whole registry by construction, because
//! they take an identifier. Only the interface needs a binding, so only the interface can be
//! short of one.

use std::{collections::BTreeMap, fmt, path::Path};

use serde::Deserialize;

#[derive(Debug)]
pub struct Error(String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error {
    fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

/// One row of the interface's binding table, as its source declares it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binding {
    pub command: String,
    /// Whether the label went through the translation macro rather than being written inline.
    pub label_is_key: bool,
    /// The sort of control that reaches it, which is also what makes it a path.
    pub kind: String,
}

/// One recorded absence.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Absence {
    pub command: String,
    pub surface: String,
    #[serde(default)]
    pub reason: String,
    /// The change that is to provide the path, when one is owed.
    ///
    /// Absent means the absence is final: a control would be the wrong thing to build, now or
    /// ever. Present means the opposite -- the path is owed, and this names who owes it. The
    /// two look identical in a count and are opposites in meaning: one is a decision, the
    /// other is a debt. A debt a reader cannot tell apart from a decision is a backlog the
    /// check absorbs silently, which is the one thing this check exists to prevent.
    #[serde(default)]
    pub until: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Records {
    #[serde(default)]
    absent: Vec<Absence>,
}

/// What the check concluded about one command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// A control reaches it and a test activates that control.
    ReachableAndDemonstrated,
    /// A control reaches it, but nothing proves the control works.
    BoundButUndemonstrated,
    /// No control reaches it, and none ever should: the absence is the decision.
    AbsentByDesign,
    /// No control reaches it yet, and a named change owes the path.
    AbsentPendingChange,
}

impl Status {
    pub const fn label(self) -> &'static str {
        match self {
            Self::ReachableAndDemonstrated => "reachable and demonstrated",
            Self::BoundButUndemonstrated => "bound but undemonstrated",
            Self::AbsentByDesign => "absent by design",
            Self::AbsentPendingChange => "absent pending a named change",
        }
    }
}

/// Something the check found wrong.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Violation {
    /// Registered, no control, no record.
    NoPath { command: String, surface: String },
    /// Both bound and recorded absent: one of the two is out of date.
    BoundAndRecordedAbsent { command: String },
    /// A record for a command the registry no longer holds.
    OrphanRecord { command: String },
    /// A record with nothing in its reason.
    RecordWithoutReason { command: String },
    /// A record waiting on a change that does not exist.
    AbsenceNamesUnknownChange { command: String, change: String },
    /// A record waiting on a change that has already landed, so the path is overdue.
    AbsenceWaitsOnFinishedChange { command: String, change: String },
    /// A binding whose label is written inline instead of being a translation key.
    LabelIsLiteral { command: String },
    /// A command whose only way in is typing its identifier, which is not an interface path.
    IdentifierOnly { command: String },
    /// Bound, but no test activates the control.
    Undemonstrated { command: String },
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoPath { command, surface } => write!(
                f,
                "`{command}` has no path from the {surface} and no recorded reason; bind it to a \
                 control or record in reachability.toml why there is none"
            ),
            Self::BoundAndRecordedAbsent { command } => write!(
                f,
                "`{command}` is both bound to a control and recorded as absent; one of the two is \
                 stale"
            ),
            Self::OrphanRecord { command } => write!(
                f,
                "reachability.toml records `{command}`, which the registry no longer holds; \
                 delete the record"
            ),
            Self::RecordWithoutReason { command } => write!(
                f,
                "the record for `{command}` has no reason; an absence has to say why, or it is \
                 only an exemption"
            ),
            Self::AbsenceNamesUnknownChange { command, change } => write!(
                f,
                "the record for `{command}` waits on `{change}`, which is not a change in \
                 openspec/changes; a path owed by nobody is not owed at all"
            ),
            Self::AbsenceWaitsOnFinishedChange { command, change } => write!(
                f,
                "the record for `{command}` waits on `{change}`, which is archived: the path \
                 was due with that change and did not arrive. Bind the command to a control, or \
                 say which change owes it now"
            ),
            Self::LabelIsLiteral { command } => write!(
                f,
                "`{command}` is bound with a label written inline; a label is user-facing text \
                 and must be a translation key, or the control ships in English"
            ),
            Self::IdentifierOnly { command } => write!(
                f,
                "`{command}` can only be reached by typing its identifier, which is not a path \
                 from the interface: a person who does not know the identifier cannot find it"
            ),
            Self::Undemonstrated { command } => write!(
                f,
                "`{command}` is bound but no test activates its control, so the table could be \
                 accurate while the control does nothing"
            ),
        }
    }
}

/// Pull the binding table out of its source.
///
/// Read rather than linked, for two reasons: it keeps the interface toolkit out of the tooling
/// build, and whether a label is a translation key or an inline string is a property of the
/// source that a linked value has already lost.
pub fn parse_bindings(source: &str) -> Vec<Binding> {
    let mut out = Vec::new();
    // `struct Binding {` opens the declaration, not a row of the table.
    for block in source
        .split("Binding {")
        .skip(1)
        .zip(source.match_indices("Binding {").map(|(at, _)| at))
        .filter(|(_, at)| !source[..*at].trim_end().ends_with("struct"))
        .map(|(block, _)| block)
    {
        let Some(end) = block.find('}') else { continue };
        let Some(body) = block.get(..end) else {
            continue;
        };
        let field = |name: &str| -> Option<&str> {
            body.split(&format!("{name}:"))
                .nth(1)?
                .split(',')
                .next()
                .map(str::trim)
        };
        let Some(command) = field("command") else {
            continue;
        };
        let command = command.trim_matches('"').to_owned();
        let label = field("label").unwrap_or_default();
        let kind = field("kind")
            .unwrap_or_default()
            .rsplit("::")
            .next()
            .unwrap_or_default()
            .to_owned();
        out.push(Binding {
            command,
            label_is_key: label.starts_with("t!("),
            kind,
        });
    }
    out
}

/// Read the recorded absences.
pub fn parse_records(text: &str) -> Result<Vec<Absence>, Error> {
    let records: Records =
        toml::from_str(text).map_err(|e| Error::new(format!("reachability.toml: {e}")))?;
    Ok(records.absent)
}

/// A path kind that only lets someone in if they already know the identifier is not a path.
fn is_identifier_only(kind: &str) -> bool {
    kind.eq_ignore_ascii_case("identifier") || kind.eq_ignore_ascii_case("commandpalette")
}

/// Compare the three sources.
///
/// `demonstrated` holds the commands a test is known to activate. `open_changes` and
/// `archived_changes` are the change names a record may wait on: a record pointing outside
/// both names nobody, and one pointing into the archive names a change that has already had
/// its chance.
pub fn check(
    registered: &[String],
    bindings: &[Binding],
    records: &[Absence],
    demonstrated: &[String],
    open_changes: &[String],
    archived_changes: &[String],
) -> (BTreeMap<String, Status>, Vec<Violation>) {
    let mut statuses = BTreeMap::new();
    let mut violations = Vec::new();

    for record in records {
        if !registered.contains(&record.command) {
            violations.push(Violation::OrphanRecord {
                command: record.command.clone(),
            });
        }
        if record.reason.trim().is_empty() {
            violations.push(Violation::RecordWithoutReason {
                command: record.command.clone(),
            });
        }
        if let Some(change) = record.until.as_deref() {
            if archived_changes.iter().any(|c| c == change) {
                violations.push(Violation::AbsenceWaitsOnFinishedChange {
                    command: record.command.clone(),
                    change: change.to_owned(),
                });
            } else if !open_changes.iter().any(|c| c == change) {
                violations.push(Violation::AbsenceNamesUnknownChange {
                    command: record.command.clone(),
                    change: change.to_owned(),
                });
            }
        }
    }

    for command in registered {
        let bound = bindings.iter().find(|b| &b.command == command);
        let recorded = records.iter().find(|r| &r.command == command);
        match (bound, recorded) {
            (Some(_), Some(_)) => {
                violations.push(Violation::BoundAndRecordedAbsent {
                    command: command.clone(),
                });
            }
            (None, None) => {
                violations.push(Violation::NoPath {
                    command: command.clone(),
                    surface: "interface".to_owned(),
                });
            }
            (None, Some(record)) => {
                let status = if record.until.is_some() {
                    Status::AbsentPendingChange
                } else {
                    Status::AbsentByDesign
                };
                statuses.insert(command.clone(), status);
            }
            (Some(binding), None) => {
                if !binding.label_is_key {
                    violations.push(Violation::LabelIsLiteral {
                        command: command.clone(),
                    });
                }
                if is_identifier_only(&binding.kind) {
                    violations.push(Violation::IdentifierOnly {
                        command: command.clone(),
                    });
                }
                if demonstrated.contains(command) {
                    statuses.insert(command.clone(), Status::ReachableAndDemonstrated);
                } else {
                    statuses.insert(command.clone(), Status::BoundButUndemonstrated);
                    violations.push(Violation::Undemonstrated {
                        command: command.clone(),
                    });
                }
            }
        }
    }

    violations.sort();
    violations.dedup();
    (statuses, violations)
}

/// The command a demonstration test name refers to, by the naming convention.
///
/// `reaches_file_new` demonstrates `file.new`. The convention exists so the check can find the
/// test without a second table to keep in step with the first.
pub fn demonstrated_command(test_name: &str, registered: &[String]) -> Option<String> {
    let rest = test_name.strip_prefix("reaches_")?;
    registered
        .iter()
        .find(|command| flatten(command) == rest)
        .cloned()
}

/// A command identifier as a test name spells it: lowercase, words separated by underscores.
fn flatten(command: &str) -> String {
    let mut out = String::with_capacity(command.len() + 2);
    for ch in command.chars() {
        if ch == '.' {
            out.push('_');
        } else if ch.is_ascii_uppercase() {
            out.push('_');
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

/// Every `#[test] fn reaches_*` in the demonstration file.
pub fn parse_demonstrations(source: &str, registered: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut after_attribute = false;
    for line in source.lines() {
        let line = line.trim();
        if line == "#[test]" {
            after_attribute = true;
            continue;
        }
        if after_attribute {
            if let Some(rest) = line.strip_prefix("fn ")
                && let Some(name) = rest.split('(').next()
                && let Some(command) = demonstrated_command(name, registered)
            {
                out.push(command);
            }
            after_attribute = false;
        }
    }
    out
}

/// The change names in one directory: its subdirectories, less the archive itself.
///
/// A missing directory reads as no changes rather than as an error, so the check still runs in
/// a tree that has not adopted OpenSpec. The consequence is only that a record waiting on a
/// change is reported as naming an unknown one, which is the safe direction to be wrong in.
fn change_names(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out: Vec<String> = entries
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| name != "archive")
        .map(|name| {
            if dir.file_name().is_some_and(|part| part == "archive") {
                archived_change_name(&name).to_owned()
            } else {
                name
            }
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

/// OpenSpec archives changes as `YYYY-MM-DD-change-name`; records keep the original name.
fn archived_change_name(name: &str) -> &str {
    let dated = name.get(..11).is_some_and(|prefix| {
        prefix.chars().enumerate().all(|(at, ch)| {
            if matches!(at, 4 | 7 | 10) {
                ch == '-'
            } else {
                ch.is_ascii_digit()
            }
        })
    });
    if dated {
        name.get(11..)
            .filter(|rest| !rest.is_empty())
            .unwrap_or(name)
    } else {
        name
    }
}

/// Run the check over the repository. Returns the number of violations.
pub fn run(root: &Path) -> Result<usize, Error> {
    // The registry a surface actually sees: opening a session registers the session's own
    // commands -- history, document lifecycle -- on top of the workbook ones. Reading the
    // workbook registry alone would miss them and then call their absence records orphans.
    let registry = vietcell_engine::cmd::workbook::registry()
        .map_err(|e| Error::new(format!("the command registry does not build: {e}")))?;
    let session = vietcell_engine::Session::new(registry)
        .map_err(|e| Error::new(format!("a session over that registry does not open: {e}")))?;
    let registered: Vec<String> = session
        .registry()
        .specs()
        .map(|spec| spec.id.as_str().to_owned())
        .collect();

    let bindings_path = root.join("crates/ui/src/commands/bindings.rs");
    let bindings_source = std::fs::read_to_string(&bindings_path)
        .map_err(|e| Error::new(format!("could not read {}: {e}", bindings_path.display())))?;
    let bindings = parse_bindings(&bindings_source);

    let records_path = root.join("reachability.toml");
    let records = match std::fs::read_to_string(&records_path) {
        Ok(text) => parse_records(&text)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => {
            return Err(Error::new(format!(
                "could not read {}: {e}",
                records_path.display()
            )));
        }
    };

    let demonstrations_path = root.join("crates/ui/tests/it");
    let mut demonstrated = Vec::new();
    match std::fs::read_dir(&demonstrations_path) {
        Ok(entries) => {
            for entry in entries {
                let path = entry.map_err(|e| Error::new(e.to_string()))?.path();
                if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                    continue;
                }
                let source = std::fs::read_to_string(&path)
                    .map_err(|e| Error::new(format!("could not read {}: {e}", path.display())))?;
                demonstrated.extend(parse_demonstrations(&source, &registered));
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => {
            return Err(Error::new(format!(
                "could not read {}: {e}",
                demonstrations_path.display()
            )));
        }
    }
    demonstrated.sort();
    demonstrated.dedup();

    if registered.is_empty() {
        return Err(Error::new(
            "the registry holds no command, so there is nothing to check for reachability",
        ));
    }

    let changes_dir = root.join("openspec/changes");
    let open_changes = change_names(&changes_dir);
    let archived_changes = change_names(&changes_dir.join("archive"));

    let (statuses, violations) = check(
        &registered,
        &bindings,
        &records,
        &demonstrated,
        &open_changes,
        &archived_changes,
    );

    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    for status in statuses.values() {
        *counts.entry(status.label()).or_default() += 1;
    }
    println!(
        "reachability: {} command(s), {} binding(s), {} recorded absence(s)",
        registered.len(),
        bindings.len(),
        records.len(),
    );
    for (label, count) in &counts {
        println!("  {count:>3}  {label}");
    }
    // Name the debts. A count of commands waiting on a change says how much is owed but not by
    // whom, and a backlog nobody can see the shape of is the one that grows.
    let mut owed: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for record in &records {
        if let Some(change) = record.until.as_deref() {
            owed.entry(change).or_default().push(&record.command);
        }
    }
    for (change, commands) in &owed {
        println!(
            "  path owed by {change}: {} command(s) -- {}",
            commands.len(),
            commands.join(", "),
        );
    }
    for violation in &violations {
        eprintln!("  - {violation}");
    }
    Ok(violations.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registered() -> Vec<String> {
        ["file.new", "history.undo", "history.groupBegin"]
            .into_iter()
            .map(str::to_owned)
            .collect()
    }

    fn bound(command: &str) -> Binding {
        Binding {
            command: command.to_owned(),
            label_is_key: true,
            kind: "Toolbar".to_owned(),
        }
    }

    fn absent(command: &str) -> Absence {
        Absence {
            command: command.to_owned(),
            surface: "interface".to_owned(),
            reason: "a reason a reviewer can disagree with".to_owned(),
            until: None,
        }
    }

    /// A record that owes a path, naming the change that owes it.
    fn owed(command: &str, change: &str) -> Absence {
        Absence {
            until: Some(change.to_owned()),
            ..absent(command)
        }
    }

    /// The changes a record may name in these tests.
    fn open_changes() -> Vec<String> {
        vec!["ui-shell-and-accessibility".to_owned()]
    }

    /// `check` with the change lists most tests do not care about.
    fn checked(
        registered: &[String],
        bindings: &[Binding],
        records: &[Absence],
        demonstrated: &[String],
    ) -> (BTreeMap<String, Status>, Vec<Violation>) {
        check(
            registered,
            bindings,
            records,
            demonstrated,
            &open_changes(),
            &[],
        )
    }

    #[test]
    fn a_command_with_no_path_and_no_record_fails_naming_the_command_and_the_surface() {
        let (_, violations) = checked(&registered(), &[bound("file.new")], &[], &[]);
        let reported: Vec<String> = violations.iter().map(ToString::to_string).collect();
        assert!(
            reported
                .iter()
                .any(|v| v.contains("history.undo") && v.contains("interface")),
            "{reported:?}",
        );
    }

    #[test]
    fn a_recorded_absence_passes_and_is_reported_as_absent_rather_than_reachable() {
        let records = [absent("history.groupBegin")];
        let (statuses, violations) = checked(
            &registered(),
            &[bound("file.new"), bound("history.undo")],
            &records,
            &["file.new".to_owned(), "history.undo".to_owned()],
        );
        assert_eq!(violations, Vec::new(), "{violations:?}");
        assert_eq!(
            statuses.get("history.groupBegin"),
            Some(&Status::AbsentByDesign),
        );
        assert_eq!(
            statuses.get("file.new"),
            Some(&Status::ReachableAndDemonstrated),
        );
    }

    #[test]
    fn a_command_both_bound_and_recorded_absent_fails_as_stale() {
        let (_, violations) = checked(
            &registered(),
            &[bound("file.new")],
            &[
                absent("file.new"),
                absent("history.undo"),
                absent("history.groupBegin"),
            ],
            &["file.new".to_owned()],
        );
        assert!(
            violations.contains(&Violation::BoundAndRecordedAbsent {
                command: "file.new".to_owned(),
            }),
            "{violations:?}",
        );
    }

    #[test]
    fn a_record_for_a_command_the_registry_no_longer_holds_fails_as_an_orphan() {
        let (_, violations) = checked(&registered(), &[], &[absent("home.gone")], &[]);
        assert!(
            violations.contains(&Violation::OrphanRecord {
                command: "home.gone".to_owned(),
            }),
            "{violations:?}",
        );
    }

    #[test]
    fn a_record_with_no_reason_is_rejected() {
        let mut record = absent("history.groupBegin");
        record.reason = "   ".to_owned();
        let (_, violations) = checked(&registered(), &[], &[record], &[]);
        assert!(
            violations.contains(&Violation::RecordWithoutReason {
                command: "history.groupBegin".to_owned(),
            }),
            "{violations:?}",
        );
    }

    #[test]
    fn an_inline_label_and_an_identifier_only_path_each_fail_saying_why() {
        let mut inline = bound("file.new");
        inline.label_is_key = false;
        let mut typed = bound("history.undo");
        typed.kind = "Identifier".to_owned();
        let (_, violations) = checked(
            &registered(),
            &[inline, typed],
            &[absent("history.groupBegin")],
            &["file.new".to_owned(), "history.undo".to_owned()],
        );
        let reported: Vec<String> = violations.iter().map(ToString::to_string).collect();
        assert!(
            reported
                .iter()
                .any(|v| v.contains("file.new") && v.contains("translation key")),
            "an inline label must say why it does not count: {reported:?}",
        );
        assert!(
            reported
                .iter()
                .any(|v| v.contains("history.undo") && v.contains("not a path")),
            "an identifier-only path must say why it does not count: {reported:?}",
        );
    }

    #[test]
    fn a_documented_keyboard_shortcut_counts_as_a_path_and_reports_its_kind() {
        let mut shortcut = bound("history.undo");
        shortcut.kind = "Shortcut".to_owned();
        let (statuses, violations) = checked(
            &registered(),
            &[bound("file.new"), shortcut],
            &[absent("history.groupBegin")],
            &["file.new".to_owned(), "history.undo".to_owned()],
        );
        assert_eq!(violations, Vec::new(), "{violations:?}");
        assert_eq!(
            statuses.get("history.undo"),
            Some(&Status::ReachableAndDemonstrated),
            "a shortcut is a path",
        );
    }

    #[test]
    fn a_binding_with_no_demonstration_is_reported_distinctly_from_reachable_and_absent() {
        let (statuses, violations) = checked(
            &registered(),
            &[bound("file.new"), bound("history.undo")],
            &[absent("history.groupBegin")],
            &["file.new".to_owned()],
        );
        assert_eq!(
            statuses.get("history.undo"),
            Some(&Status::BoundButUndemonstrated),
        );
        assert_ne!(
            statuses.get("history.undo"),
            statuses.get("file.new"),
            "undemonstrated is not the same status as demonstrated",
        );
        assert_ne!(
            statuses.get("history.undo"),
            statuses.get("history.groupBegin"),
            "nor the same as absent by design",
        );
        assert!(
            violations.contains(&Violation::Undemonstrated {
                command: "history.undo".to_owned(),
            }),
            "{violations:?}",
        );
    }

    #[test]
    fn the_binding_table_is_read_from_its_source_with_the_label_kind_noted() {
        let source = r#"
pub const BINDINGS: &[Binding] = &[
    Binding { command: "file.new", label: t!("New workbook"), kind: PathKind::Toolbar },
    Binding { command: "history.undo", label: "Undo", kind: PathKind::Toolbar },
];
"#;
        let parsed = parse_bindings(source);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed.first().map(|b| b.label_is_key), Some(true));
        assert_eq!(parsed.get(1).map(|b| b.label_is_key), Some(false));
        assert_eq!(parsed.first().map(|b| b.kind.as_str()), Some("Toolbar"));
    }

    #[test]
    fn a_test_name_maps_to_the_command_it_demonstrates() {
        let registered = registered();
        assert_eq!(
            demonstrated_command("reaches_file_new", &registered).as_deref(),
            Some("file.new"),
        );
        assert_eq!(
            demonstrated_command("reaches_history_group_begin", &registered).as_deref(),
            Some("history.groupBegin"),
            "a camel-cased identifier is spelled with underscores in a test name",
        );
        assert_eq!(demonstrated_command("reaches_nothing", &registered), None);
        assert_eq!(demonstrated_command("some_other_test", &registered), None);
    }

    #[test]
    fn a_debt_and_a_decision_are_not_the_same_status() {
        let decided = checked(
            &registered(),
            &[bound("file.new"), bound("history.undo")],
            &[absent("history.groupBegin")],
            &["file.new".to_owned(), "history.undo".to_owned()],
        );
        let owing = checked(
            &registered(),
            &[bound("file.new"), bound("history.undo")],
            &[owed("history.groupBegin", "ui-shell-and-accessibility")],
            &["file.new".to_owned(), "history.undo".to_owned()],
        );

        assert_eq!(decided.1, Vec::new(), "{:?}", decided.1);
        assert_eq!(owing.1, Vec::new(), "{:?}", owing.1);

        let decided = decided.0.get("history.groupBegin").copied();
        let owing = owing.0.get("history.groupBegin").copied();
        assert_eq!(decided, Some(Status::AbsentByDesign));
        assert_eq!(owing, Some(Status::AbsentPendingChange));
        assert_ne!(
            decided, owing,
            "a path nobody should ever build and a path somebody owes would count as one              number, and a growing backlog would read as a growing set of decisions",
        );
    }

    #[test]
    fn a_debt_owed_by_nobody_fails() {
        let (_, violations) = checked(
            &registered(),
            &[bound("file.new"), bound("history.undo")],
            &[owed("history.groupBegin", "no-such-change")],
            &["file.new".to_owned(), "history.undo".to_owned()],
        );
        assert!(
            violations.contains(&Violation::AbsenceNamesUnknownChange {
                command: "history.groupBegin".to_owned(),
                change: "no-such-change".to_owned(),
            }),
            "a record may not wait on a change that does not exist: {violations:?}",
        );
    }

    #[test]
    fn a_debt_whose_change_has_landed_fails_as_overdue() {
        // The point of naming the change is that finishing it settles the debt. If the change
        // is archived and the command is still unbound, the path did not arrive and nothing
        // else would ever say so.
        let (_, violations) = check(
            &registered(),
            &[bound("file.new"), bound("history.undo")],
            &[owed("history.groupBegin", "ui-shell-and-accessibility")],
            &["file.new".to_owned(), "history.undo".to_owned()],
            &[],
            &["ui-shell-and-accessibility".to_owned()],
        );
        assert!(
            violations.contains(&Violation::AbsenceWaitsOnFinishedChange {
                command: "history.groupBegin".to_owned(),
                change: "ui-shell-and-accessibility".to_owned(),
            }),
            "an archived change cannot still owe a path: {violations:?}",
        );
    }

    #[test]
    fn dated_archives_match_the_change_named_by_an_absence() {
        assert_eq!(
            archived_change_name("2026-12-10-ui-shell-and-accessibility"),
            "ui-shell-and-accessibility"
        );
        for name in [
            "ui-shell-and-accessibility",
            "2026-custom-change",
            "2026-12-10-",
        ] {
            assert_eq!(archived_change_name(name), name);
        }
        let (_, violations) = check(
            &registered(),
            &[bound("file.new"), bound("history.undo")],
            &[owed("history.groupBegin", "ui-shell-and-accessibility")],
            &["file.new".to_owned(), "history.undo".to_owned()],
            &[],
            &[archived_change_name("2026-12-10-ui-shell-and-accessibility").to_owned()],
        );
        assert!(
            violations
                .iter()
                .any(|v| matches!(v, Violation::AbsenceWaitsOnFinishedChange { .. }))
        );
    }

    #[test]
    fn the_recorded_absences_in_this_repository_name_changes_that_exist() {
        // The records are data, and this is the one test that reads the real file: a reason
        // that names a change nobody can find is the failure mode the `until` field invites.
        let records = parse_records(include_str!("../../reachability.toml"))
            .expect("reachability.toml parses");
        let waiting: Vec<&Absence> = records.iter().filter(|r| r.until.is_some()).collect();
        assert!(
            !waiting.is_empty(),
            "no record owes a path, so this test compares nothing; delete it or the field",
        );
        for record in waiting {
            let change = record.until.as_deref().unwrap_or_default();
            let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("openspec/changes")
                .join(change);
            assert!(
                dir.is_dir(),
                "`{}` waits on `{change}`, which is not a directory under openspec/changes",
                record.command,
            );
        }
    }
}

/// Keeps `docs/architecture.md` honest about this check.
#[cfg(test)]
mod architecture_doc {
    const DOC: &str = include_str!("../../docs/architecture.md");
    const DISPATCH: &str = include_str!("main.rs");

    /// The section this check is described in, with runs of whitespace flattened so a phrase
    /// that happens to wrap across two lines still reads as one phrase. Where a document's
    /// lines break is not something a test should have an opinion about.
    fn section() -> String {
        DOC.split("## Reachability")
            .nth(1)
            .unwrap_or_default()
            .split("\n## ")
            .next()
            .unwrap_or_default()
            .split_whitespace()
            .collect::<Vec<&str>>()
            .join(" ")
    }

    #[test]
    fn the_documented_invocation_is_a_real_subcommand() {
        let body = section();
        assert!(
            body.contains("cargo xtask reachability"),
            "the section does not say how to run the check",
        );
        // The word the document tells a reader to type must be a word the program dispatches on.
        assert!(
            DISPATCH.contains("\"reachability\" =>"),
            "docs/architecture.md documents `cargo xtask reachability`, but xtask does not \
             dispatch that word",
        );
    }

    #[test]
    fn every_status_and_every_file_the_check_reads_is_named() {
        let body = section();
        for status in [
            super::Status::ReachableAndDemonstrated,
            super::Status::BoundButUndemonstrated,
            super::Status::AbsentByDesign,
            super::Status::AbsentPendingChange,
        ] {
            assert!(
                body.contains(status.label()),
                "the section never names the `{}` status, so a reader cannot tell what the \
                 check reports",
                status.label(),
            );
        }
        for path in [
            "reachability.toml",
            "crates/ui/src/commands/bindings.rs",
            "crates/ui/tests/it/reachability.rs",
            "openspec/changes",
        ] {
            assert!(
                body.contains(path),
                "the section never says the check reads {path}",
            );
        }
    }
}
