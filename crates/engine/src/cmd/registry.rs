//! The registry: every command VietCell has, listable at run time.
//!
//! Listable is the point. An interface draws its controls from this; the command line offers what
//! is in it; an agent discovers what VietCell can do by reading it rather than by being told.
//! None of the three knows about the others, and none can offer a command the others cannot.
//!
//! Registration **refuses a duplicate identifier** rather than replacing the earlier command.
//! Replacing silently would mean two crates each believing they own `home.bold` and the winner
//! depending on registration order, which is the kind of defect that only shows up in the field.

use std::collections::BTreeMap;
use std::fmt;

use vietcell_i18n::Catalogue;

use super::outcome::AliasUse;
use crate::cmd::spec::{CommandId, CommandSpec, Enabled, ParamSpec, State};

/// Why a command could not be registered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistryError {
    /// Something is already registered under that identifier.
    DuplicateId {
        id: CommandId,
    },
    InvalidAlias {
        reason: String,
    },
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidAlias { reason } => f.write_str(reason),
            Self::DuplicateId { id } => write!(
                f,
                "`{id}` is already registered; two commands cannot share an identifier, because \
                 which one ran would depend on registration order",
            ),
        }
    }
}

impl core::error::Error for RegistryError {}

/// One command as a listing shows it.
///
/// The label and the description are **translated**; the identifier, the parameter names and
/// their kinds are not. That split is the whole contract: a person reads the first, an automation
/// client addresses the second, and neither changes when the other does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listing {
    pub id: String,
    pub label: String,
    pub description: String,
    pub menu: Option<Vec<String>>,
    pub shortcut: Option<String>,
    pub params: Vec<ParamListing>,
    pub enabled: Enabled,
    pub undoable: bool,
    pub recordable: bool,
}

/// One parameter as a listing shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamListing {
    pub name: String,
    pub kind: String,
    /// Translated.
    pub label: String,
    pub required: bool,
    pub default: Option<String>,
    pub choices: Vec<String>,
}

impl ParamListing {
    fn of(spec: &ParamSpec, catalogue: &Catalogue) -> Self {
        Self {
            name: spec.name.to_owned(),
            kind: spec.kind.as_str().to_owned(),
            label: catalogue.translate(spec.label).to_owned(),
            required: spec.is_required(),
            default: spec.default.map(str::to_owned),
            choices: spec.choices.iter().map(|c| (*c).to_owned()).collect(),
        }
    }
}

/// Every command VietCell has.
#[derive(Clone, Debug, Default)]
pub struct Registry {
    commands: BTreeMap<CommandId, CommandSpec>,
    aliases: BTreeMap<String, CommandId>,
}

impl Registry {
    /// An empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a command.
    ///
    /// # Errors
    ///
    /// [`RegistryError::DuplicateId`] when something is already registered under that
    /// identifier. The earlier command is kept, so a registration mistake cannot quietly
    /// replace working behaviour.
    pub fn register(&mut self, spec: CommandSpec) -> Result<(), RegistryError> {
        if self.commands.contains_key(&spec.id) || self.aliases.contains_key(spec.id.as_str()) {
            return Err(RegistryError::DuplicateId { id: spec.id });
        }
        self.commands.insert(spec.id.clone(), spec);
        Ok(())
    }

    /// Register several commands, stopping at the first duplicate.
    ///
    /// # Errors
    ///
    /// As [`Registry::register`]. Commands registered before the failure stay registered; the
    /// caller is building a registry at start-up, and a half-built one with a named error is
    /// more useful than an empty one with the same error.
    pub fn register_all(
        &mut self,
        specs: impl IntoIterator<Item = CommandSpec>,
    ) -> Result<(), RegistryError> {
        for spec in specs {
            self.register(spec)?;
        }
        Ok(())
    }

    /// The command under an identifier.
    pub fn get(&self, id: &CommandId) -> Option<&CommandSpec> {
        self.commands.get(id)
    }

    /// The command under an identifier written as text, which is how the command line and an
    /// agent address one.
    pub fn find(&self, id: &str) -> Option<&CommandSpec> {
        self.commands.values().find(|spec| spec.id.as_str() == id)
    }

    /// Alias targets must already be canonical commands. This forbids cycles and dangling ids.
    pub fn add_alias(&mut self, retired: &str, current: &str) -> Result<(), RegistryError> {
        CommandId::new(retired).map_err(|e| RegistryError::InvalidAlias {
            reason: e.to_string(),
        })?;
        if self.find(retired).is_some() || self.aliases.contains_key(retired) {
            return Err(RegistryError::InvalidAlias {
                reason: format!("`{retired}` is already registered"),
            });
        }
        let target = self
            .find(current)
            .ok_or_else(|| RegistryError::InvalidAlias {
                reason: format!("`{current}` is not a canonical command"),
            })?
            .id
            .clone();
        self.aliases.insert(retired.to_owned(), target);
        Ok(())
    }

    /// Resolve a canonical or retired id; the invocation reports any alias that it used.
    pub fn resolve(&self, id: &str) -> Option<(&CommandSpec, Option<AliasUse>)> {
        if let Some(spec) = self.find(id) {
            return Some((spec, None));
        }
        let target = self.aliases.get(id)?;
        self.get(target).map(|spec| {
            (
                spec,
                Some(AliasUse {
                    retired: id.to_owned(),
                    current: target.as_str().to_owned(),
                }),
            )
        })
    }

    /// How many commands are registered.
    pub fn len(&self) -> usize {
        self.commands.len()
    }

    /// Whether none are.
    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    /// Every identifier, in order.
    pub fn ids(&self) -> Vec<&CommandId> {
        self.commands.keys().collect()
    }

    /// Every command, in identifier order.
    pub fn specs(&self) -> impl Iterator<Item = &CommandSpec> {
        self.commands.values()
    }

    /// Every command in one area.
    pub fn in_area(&self, area: &str) -> impl Iterator<Item = &CommandSpec> {
        self.commands
            .values()
            .filter(move |spec| spec.id.area() == area)
    }

    /// List every command, with its label translated and its enablement resolved for a state.
    pub fn list(&self, catalogue: &Catalogue, state: State) -> Vec<Listing> {
        self.commands
            .values()
            .map(|spec| Listing {
                id: spec.id.as_str().to_owned(),
                label: catalogue.translate(spec.label).to_owned(),
                description: catalogue.translate(spec.description).to_owned(),
                menu: spec.menu.map(|path| {
                    path.segments()
                        .iter()
                        .map(|segment| catalogue.translate(segment).to_owned())
                        .collect()
                }),
                shortcut: spec.shortcut.map(|s| s.to_string()),
                params: spec
                    .params
                    .iter()
                    .map(|param| ParamListing::of(param, catalogue))
                    .collect(),
                enabled: spec.enabled_in(state),
                undoable: spec.is_undoable(),
                recordable: spec.is_recordable(),
            })
            .collect()
    }

    /// Every English string the registry declares, which is what the catalogue must cover.
    ///
    /// Labels, descriptions, menu segments, parameter labels and enablement reasons. A command's
    /// strings are declarations rather than `t!` call sites, so this is how they reach a
    /// translation report.
    pub fn translatable_strings(&self) -> Vec<&'static str> {
        let mut found: Vec<&'static str> = Vec::new();
        let mut push = |text: &'static str| {
            if !text.is_empty() && !found.contains(&text) {
                found.push(text);
            }
        };
        for spec in self.commands.values() {
            push(spec.label);
            push(spec.description);
            for segment in spec.menu.map(|p| p.segments()).unwrap_or(&[]) {
                push(segment);
            }
            for param in spec.params {
                push(param.label);
            }
        }
        found.sort_unstable();
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cmd::outcome::Outcome;
    use crate::cmd::params::ValidatedParams;
    use crate::cmd::spec::{
        MenuPath, ParamKind, Recording, Shortcut, Undo, Workspace, always, needs_selection,
    };

    fn id(text: &str) -> CommandId {
        match CommandId::new(text) {
            Ok(id) => id,
            Err(e) => unreachable!("`{text}` must be an identifier: {e}"),
        }
    }

    fn run(_w: &mut dyn Workspace, _p: &ValidatedParams) -> Outcome {
        Outcome::Done
    }

    const BOLD_PARAMS: &[ParamSpec] = &[
        ParamSpec::required("range", ParamKind::Range, "Range"),
        ParamSpec::optional("bold", ParamKind::Logical, "Bold", "true"),
    ];

    fn bold() -> CommandSpec {
        CommandSpec {
            id: id("home.bold"),
            label: "Bold",
            description: "Make the selected text bold",
            menu: Some(MenuPath(&["Home", "Font"])),
            shortcut: Some(Shortcut::control("B")),
            params: BOLD_PARAMS,
            enabled: needs_selection,
            undo: Undo::Undoable,
            recording: Recording::Recordable,
            run,
        }
    }

    fn set_values() -> CommandSpec {
        CommandSpec {
            id: id("range.setValues"),
            label: "Set range values",
            description: "Write values into a range",
            menu: None,
            shortcut: None,
            params: &[],
            enabled: always,
            undo: Undo::Undoable,
            recording: Recording::Recordable,
            run,
        }
    }

    fn registry() -> Registry {
        let mut registry = Registry::new();
        match registry.register_all([bold(), set_values()]) {
            Ok(()) => registry,
            Err(e) => unreachable!("the fixture must register: {e}"),
        }
    }

    fn vietnamese() -> Catalogue {
        let entries = r#"
"Bold" = "Đậm"
"Make the selected text bold" = "Làm đậm chữ đã chọn"
"Home" = "Trang chủ"
"Font" = "Phông chữ"
"Range" = "Vùng"
"Select a cell or range first" = "Hãy chọn một ô hoặc một vùng trước"
"#;
        match Catalogue::load("vi-VN", entries) {
            Ok(catalogue) => catalogue,
            Err(e) => unreachable!("the fixture catalogue must load: {e}"),
        }
    }

    #[test]
    fn every_registered_identifier_is_unique() {
        let registry = registry();
        let ids = registry.ids();
        let mut unique: Vec<&str> = ids.iter().map(|id| id.as_str()).collect();
        let total = unique.len();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), total, "two commands share an identifier");
        assert_eq!(total, 2);
    }

    #[test]
    fn registering_a_duplicate_is_refused_and_the_first_command_is_kept() {
        let mut registry = registry();
        let mut replacement = bold();
        replacement.label = "Something else";

        let error = registry
            .register(replacement)
            .expect_err("`home.bold` is taken");
        assert_eq!(
            error,
            RegistryError::DuplicateId {
                id: id("home.bold"),
            },
        );
        assert_eq!(
            registry.find("home.bold").map(|spec| spec.label),
            Some("Bold"),
            "replacing silently would make which command runs depend on registration order",
        );
        assert_eq!(registry.len(), 2, "and nothing was added");
    }

    #[test]
    fn the_registry_can_be_listed_with_labels_and_parameters() {
        let registry = registry();
        let state = State {
            has_document: true,
            selected_cells: 1,
            ..State::default()
        };
        let listings = registry.list(&Catalogue::source(), state);

        assert_eq!(listings.len(), 2);
        let bold = listings
            .iter()
            .find(|l| l.id == "home.bold")
            .unwrap_or_else(|| unreachable!("home.bold is listed"));

        assert_eq!(bold.label, "Bold");
        assert_eq!(bold.description, "Make the selected text bold");
        assert_eq!(bold.shortcut.as_deref(), Some("Ctrl+B"));
        assert_eq!(
            bold.menu.as_deref(),
            Some(["Home", "Font"].map(str::to_owned).as_slice())
        );
        assert!(bold.undoable);
        assert!(bold.recordable);
        assert_eq!(bold.enabled, Enabled::Yes);

        assert_eq!(bold.params.len(), 2, "both parameters are listed");
        let range = bold
            .params
            .iter()
            .find(|p| p.name == "range")
            .unwrap_or_else(|| unreachable!("the range parameter is listed"));
        assert_eq!(range.kind, "range");
        assert!(range.required);
        assert_eq!(range.default, None);

        let flag = bold
            .params
            .iter()
            .find(|p| p.name == "bold")
            .unwrap_or_else(|| unreachable!("the bold parameter is listed"));
        assert!(!flag.required);
        assert_eq!(
            flag.default.as_deref(),
            Some("true"),
            "a listing shows the default, which is why it is declared rather than buried",
        );
    }

    #[test]
    fn a_listing_translates_the_label_and_leaves_the_identifier_alone() {
        let registry = registry();
        let state = State {
            has_document: true,
            selected_cells: 1,
            ..State::default()
        };
        let listings = registry.list(&vietnamese(), state);
        let bold = listings
            .iter()
            .find(|l| l.id == "home.bold")
            .unwrap_or_else(|| unreachable!("home.bold is listed"));

        assert_eq!(bold.label, "Đậm", "what a person reads is translated");
        assert_eq!(bold.description, "Làm đậm chữ đã chọn");
        assert_eq!(
            bold.menu.as_deref(),
            Some(["Trang chủ", "Phông chữ"].map(str::to_owned).as_slice()),
            "including the menu path, which a person also reads",
        );
        assert_eq!(
            bold.id, "home.bold",
            "while the identifier is unchanged, so a saved script keeps working",
        );
        assert_eq!(
            bold.shortcut.as_deref(),
            Some("Ctrl+B"),
            "and so is the shortcut",
        );

        let range = bold
            .params
            .iter()
            .find(|p| p.name == "range")
            .unwrap_or_else(|| unreachable!("the range parameter is listed"));
        assert_eq!(range.label, "Vùng", "a parameter's label is translated");
        assert_eq!(range.name, "range", "its name is not");
        assert_eq!(range.kind, "range", "nor its kind");
    }

    #[test]
    fn an_untranslated_label_falls_back_to_english_in_a_listing() {
        let registry = registry();
        let listings = registry.list(&vietnamese(), State::default());
        let set_values = listings
            .iter()
            .find(|l| l.id == "range.setValues")
            .unwrap_or_else(|| unreachable!("range.setValues is listed"));
        assert_eq!(
            set_values.label, "Set range values",
            "a missing translation shows readable English, not a blank or a key",
        );
    }

    #[test]
    fn a_listing_resolves_enablement_for_the_state_it_is_asked_about() {
        let registry = registry();

        let nothing_open = registry.list(&Catalogue::source(), State::default());
        let bold = nothing_open
            .iter()
            .find(|l| l.id == "home.bold")
            .unwrap_or_else(|| unreachable!("listed"));
        assert_eq!(
            bold.enabled,
            Enabled::No {
                reason: "No workbook is open",
            },
            "so the interface can grey the control out and say why",
        );

        let ready = State {
            has_document: true,
            selected_cells: 4,
            ..State::default()
        };
        let enabled = registry.list(&Catalogue::source(), ready);
        let bold = enabled
            .iter()
            .find(|l| l.id == "home.bold")
            .unwrap_or_else(|| unreachable!("listed"));
        assert!(bold.enabled.is_yes());
    }

    #[test]
    fn a_command_is_findable_by_its_identifier_as_text() {
        let registry = registry();
        assert_eq!(
            registry.find("home.bold").map(|s| s.label),
            Some("Bold"),
            "which is how the command line and an agent address one",
        );
        assert!(registry.find("home.nonexistent").is_none());
        assert!(registry.get(&id("range.setValues")).is_some());
    }

    #[test]
    fn commands_can_be_listed_by_area() {
        let registry = registry();
        assert_eq!(registry.in_area("home").count(), 1);
        assert_eq!(registry.in_area("range").count(), 1);
        assert_eq!(registry.in_area("nothing").count(), 0);
    }

    #[test]
    fn an_empty_registry_is_empty_rather_than_broken() {
        let registry = Registry::new();
        assert!(registry.is_empty());
        assert_eq!(registry.len(), 0);
        assert_eq!(
            registry.list(&Catalogue::source(), State::default()),
            Vec::new()
        );
        assert_eq!(registry.translatable_strings(), Vec::<&str>::new());
    }

    #[test]
    fn the_registry_reports_every_string_a_catalogue_must_cover() {
        // A command's strings are declarations, not `t!` call sites, so a source scan cannot
        // find them. This is how they reach a translation report instead.
        let strings = registry().translatable_strings();
        for expected in [
            "Bold",
            "Make the selected text bold",
            "Home",
            "Font",
            "Range",
            "Set range values",
        ] {
            assert!(
                strings.contains(&expected),
                "`{expected}` is declared by a command and must be reported: {strings:?}",
            );
        }
        let mut unique = strings.clone();
        unique.dedup();
        assert_eq!(unique.len(), strings.len(), "each string is reported once");
    }

    #[test]
    fn registering_several_stops_at_the_first_duplicate_and_keeps_the_rest() {
        let mut registry = Registry::new();
        let error = registry
            .register_all([bold(), set_values(), bold()])
            .expect_err("the third is a duplicate");
        assert_eq!(
            error,
            RegistryError::DuplicateId {
                id: id("home.bold"),
            },
        );
        assert_eq!(
            registry.len(),
            2,
            "a half-built registry with a named error beats an empty one with the same error",
        );
    }
}
