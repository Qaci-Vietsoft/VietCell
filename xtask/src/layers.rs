//! `cargo xtask layers` — checks the workspace against `layers.toml`.
//!
//! The check has two halves. [`check`] is pure: it takes the declared plan and a dependency
//! graph and returns every violation it finds, which is what the tests drive with fixture
//! graphs. [`run`] is the impure half: it reads `layers.toml`, asks cargo for the real graph,
//! and reports.
//!
//! Which dependency kinds count differs by rule, deliberately:
//!
//! - **Layer edges** count every kind, dev-dependencies included. A test in a layer-0 crate
//!   that reaches for the interface crate is the architectural mistake the layering exists to
//!   prevent, whether or not it ships.
//! - **The forbidden closure** counts normal and build dependencies only. The requirement is
//!   about what the engine resolves when it is built, and dev-dependencies are not resolved for
//!   a normal build.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;

/// Why the check could not run at all, as opposed to a violation it found.
#[derive(Debug)]
pub struct Error(String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

impl Error {
    fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

/// How one crate reaches another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DepKind {
    Normal,
    Build,
    Dev,
}

impl DepKind {
    /// Whether this kind is resolved for a normal build, which is what the forbidden-crate rule
    /// is about.
    fn in_normal_build(self) -> bool {
        matches!(self, Self::Normal | Self::Build)
    }
}

/// One crate in the dependency graph. External crates appear here too, with
/// `workspace_member` false, because the forbidden rule is transitive through them.
#[derive(Clone, Debug)]
pub struct Package {
    pub name: String,
    pub workspace_member: bool,
    pub deps: Vec<(String, DepKind)>,
}

/// Something the check found wrong. Each variant carries the names needed to fix it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Violation {
    /// The manifest puts one crate in more than one layer.
    DuplicateAssignment {
        crate_name: String,
        levels: Vec<u32>,
    },
    /// A workspace crate has no layer in the manifest.
    Unassigned { crate_name: String },
    /// Two crates in the same layer depend on each other.
    SameLayer {
        from: String,
        to: String,
        level: u32,
    },
    /// A crate depends on one in a higher layer.
    Upward {
        from: String,
        from_level: u32,
        to: String,
        to_level: u32,
    },
    /// A crate below the interface layer reaches a forbidden crate. `path` runs from the
    /// offending crate to the forbidden one.
    Forbidden {
        from: String,
        from_level: u32,
        category: String,
        path: Vec<String>,
    },
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateAssignment { crate_name, levels } => {
                let shown: Vec<String> = levels.iter().map(|l| format!("L{l}")).collect();
                write!(
                    f,
                    "`{crate_name}` is assigned {} layers ({}); every crate takes exactly one",
                    levels.len(),
                    shown.join(", "),
                )
            }
            Self::Unassigned { crate_name } => write!(
                f,
                "`{crate_name}` is a workspace crate with no layer in layers.toml; \
                 add it to the layer it belongs in",
            ),
            Self::SameLayer { from, to, level } => write!(
                f,
                "same-layer dependency: `{from}` -> `{to}`, both on L{level}; \
                 a crate may depend only on strictly lower layers",
            ),
            Self::Upward {
                from,
                from_level,
                to,
                to_level,
            } => write!(
                f,
                "upward dependency: `{from}` (L{from_level}) -> `{to}` (L{to_level})",
            ),
            Self::Forbidden {
                from,
                from_level,
                category,
                path,
            } => write!(
                f,
                "`{from}` (L{from_level}) reaches the forbidden {category} crate `{}`: {}",
                path.last().map_or("?", String::as_str),
                path.join(" -> "),
            ),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The declared plan
// ---------------------------------------------------------------------------------------------

#[derive(Debug, serde::Deserialize)]
struct RawManifest {
    #[serde(rename = "ui-layer")]
    ui_layer: u32,
    #[serde(rename = "tooling-layer")]
    tooling_layer: Option<u32>,
    #[serde(rename = "layer")]
    layers: Vec<RawLayer>,
    forbidden: BTreeMap<String, Vec<String>>,
    /// Named exceptions to the forbidden-crate rule: a category to the workspace crates
    /// permitted to reach it despite being below `ui-layer`. One node of the graph carries the
    /// thing that must not spread, instead of every crate quietly getting a pass.
    #[serde(default)]
    allow: BTreeMap<String, Vec<String>>,
}

#[derive(Debug, serde::Deserialize)]
struct RawLayer {
    level: u32,
    purpose: String,
    crates: Vec<String>,
}

/// `layers.toml`, parsed and indexed for lookup.
#[derive(Debug)]
pub struct Plan {
    ui_layer: u32,
    tooling_layer: Option<u32>,
    level_of: BTreeMap<String, u32>,
    purpose_of: BTreeMap<u32, String>,
    /// Forbidden crate name to the category it was listed under, so the report can say which
    /// kind of dependency was reached.
    forbidden: BTreeMap<String, String>,
    /// Category to the workspace crates exempted from the forbidden rule for it.
    allow: BTreeMap<String, BTreeSet<String>>,
    /// Problems with the manifest itself, found while indexing it. [`check`] reports these
    /// alongside what it finds in the graph.
    manifest_violations: Vec<Violation>,
}

impl Plan {
    /// Parse `layers.toml`.
    pub fn from_toml(text: &str) -> Result<Self, Error> {
        let raw: RawManifest =
            toml::from_str(text).map_err(|e| Error::new(format!("layers.toml: {e}")))?;

        let mut level_of: BTreeMap<String, u32> = BTreeMap::new();
        let mut purpose_of: BTreeMap<u32, String> = BTreeMap::new();
        let mut duplicates: BTreeMap<String, Vec<u32>> = BTreeMap::new();

        for layer in &raw.layers {
            if purpose_of
                .insert(layer.level, layer.purpose.clone())
                .is_some()
            {
                return Err(Error::new(format!(
                    "layers.toml declares layer {} twice; merge the two blocks",
                    layer.level,
                )));
            }
            for crate_name in &layer.crates {
                if let Some(previous) = level_of.insert(crate_name.clone(), layer.level) {
                    duplicates
                        .entry(crate_name.clone())
                        .or_insert_with(|| vec![previous])
                        .push(layer.level);
                }
            }
        }

        if !purpose_of.contains_key(&raw.ui_layer) {
            return Err(Error::new(format!(
                "layers.toml sets ui-layer = {} but declares no such layer",
                raw.ui_layer,
            )));
        }

        let mut forbidden: BTreeMap<String, String> = BTreeMap::new();
        for (category, names) in &raw.forbidden {
            for name in names {
                forbidden.insert(name.clone(), category.clone());
            }
        }

        let allow: BTreeMap<String, BTreeSet<String>> = raw
            .allow
            .iter()
            .map(|(category, crates)| (category.clone(), crates.iter().cloned().collect()))
            .collect();

        let manifest_violations = duplicates
            .into_iter()
            .map(|(crate_name, levels)| Violation::DuplicateAssignment { crate_name, levels })
            .collect();

        Ok(Self {
            ui_layer: raw.ui_layer,
            tooling_layer: raw.tooling_layer,
            level_of,
            purpose_of,
            forbidden,
            allow,
            manifest_violations,
        })
    }

    /// Whether a crate presents text to a person.
    ///
    /// At or above the interface layer, excluding the declared tooling layer. Both halves are
    /// needed, and the second was learned the hard way: tooling sits above the interface layer
    /// by number, so "at or above" alone put xtask in scope and flagged 317 of its own
    /// diagnostics and test fixtures as untranslated labels.
    ///
    /// Below the interface layer a string literal is usually an interchange contract -- an
    /// error's text, a function name, `A1` notation -- so flagging one there would be a defect
    /// rather than an improvement. A crate with no layer assignment answers `false`; the layer
    /// check already reports it, and guessing would be worse.
    pub fn is_user_facing(&self, crate_name: &str) -> bool {
        self.level_of
            .get(crate_name)
            .is_some_and(|&level| level >= self.ui_layer && Some(level) != self.tooling_layer)
    }

    /// The layers in ascending order, with their stated purpose and declared crates.
    pub fn table(&self) -> Vec<(u32, &str, Vec<&str>)> {
        self.purpose_of
            .iter()
            .map(|(&level, purpose)| {
                let mut crates: Vec<&str> = self
                    .level_of
                    .iter()
                    .filter(|&(_, &l)| l == level)
                    .map(|(name, _)| name.as_str())
                    .collect();
                crates.sort_unstable();
                (level, purpose.as_str(), crates)
            })
            .collect()
    }
}

// ---------------------------------------------------------------------------------------------
// The check
// ---------------------------------------------------------------------------------------------

/// Check a dependency graph against the declared plan. Pure, so the tests can drive it with
/// fixture graphs instead of real workspaces.
pub fn check(plan: &Plan, packages: &[Package]) -> Vec<Violation> {
    let mut found = plan.manifest_violations.clone();

    let by_name: BTreeMap<&str, &Package> = packages.iter().map(|p| (p.name.as_str(), p)).collect();

    let members = || packages.iter().filter(|p| p.workspace_member);

    // A workspace crate with no layer. Reported first because every later rule skips it: with
    // no declared level there is nothing to compare against.
    for package in members() {
        if !plan.level_of.contains_key(&package.name) {
            found.push(Violation::Unassigned {
                crate_name: package.name.clone(),
            });
        }
    }

    // Layer edges, between workspace crates only. An edge to an external crate carries no layer
    // meaning; the forbidden rule below is what governs those.
    for package in members() {
        let Some(&from_level) = plan.level_of.get(&package.name) else {
            continue;
        };
        for (dep_name, _kind) in &package.deps {
            let Some(target) = by_name.get(dep_name.as_str()) else {
                continue;
            };
            if !target.workspace_member {
                continue;
            }
            let Some(&to_level) = plan.level_of.get(dep_name) else {
                continue;
            };
            if to_level == from_level {
                found.push(Violation::SameLayer {
                    from: package.name.clone(),
                    to: dep_name.clone(),
                    level: from_level,
                });
            } else if to_level > from_level {
                found.push(Violation::Upward {
                    from: package.name.clone(),
                    from_level,
                    to: dep_name.clone(),
                    to_level,
                });
            }
        }
    }

    // Forbidden crates, transitively, from every workspace crate below the interface layer.
    for package in members() {
        let Some(&from_level) = plan.level_of.get(&package.name) else {
            continue;
        };
        if from_level >= plan.ui_layer {
            continue;
        }
        if let Some(path) = forbidden_path(plan, &by_name, &package.name) {
            let category = path
                .last()
                .and_then(|reached| plan.forbidden.get(reached.as_str()))
                .cloned()
                .unwrap_or_else(|| "forbidden".to_owned());
            found.push(Violation::Forbidden {
                from: package.name.clone(),
                from_level,
                category,
                path,
            });
        }
    }

    found.sort();
    found.dedup();
    found
}

/// Breadth-first search from `start` for any forbidden crate, returning the path that reaches
/// it. Breadth-first so the reported path is a shortest one, which is the most useful to read.
fn forbidden_path(
    plan: &Plan,
    by_name: &BTreeMap<&str, &Package>,
    start: &str,
) -> Option<Vec<String>> {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut came_from: BTreeMap<&str, &str> = BTreeMap::new();
    let mut queue: VecDeque<&str> = VecDeque::new();

    seen.insert(start);
    queue.push_back(start);

    while let Some(current) = queue.pop_front() {
        let Some(package) = by_name.get(current) else {
            continue;
        };
        for (dep_name, kind) in &package.deps {
            if !kind.in_normal_build() || !seen.insert(dep_name.as_str()) {
                continue;
            }
            came_from.insert(dep_name.as_str(), current);
            // A named exception is one crate exempted from one category, not a crate exempted
            // from the forbidden rule outright: a reach into a different forbidden category
            // through the same dependency is still reported.
            let exempt = plan
                .forbidden
                .get(dep_name)
                .is_some_and(|category| plan.allow.get(category).is_some_and(|a| a.contains(start)));
            if plan.forbidden.contains_key(dep_name) && !exempt {
                return Some(trace(&came_from, start, dep_name));
            }
            queue.push_back(dep_name.as_str());
        }
    }
    None
}

/// Walk `came_from` backwards from `end` to `start` and return the path forwards.
fn trace(came_from: &BTreeMap<&str, &str>, start: &str, end: &str) -> Vec<String> {
    let mut path = vec![end.to_owned()];
    let mut at = end;
    while at != start {
        let Some(&previous) = came_from.get(at) else {
            break;
        };
        path.push(previous.to_owned());
        at = previous;
    }
    path.reverse();
    path
}

// ---------------------------------------------------------------------------------------------
// Reading the real workspace
// ---------------------------------------------------------------------------------------------

/// Ask cargo for the resolved dependency graph of the whole workspace.
fn workspace_graph() -> Result<Vec<Package>, Error> {
    let output = std::process::Command::new(cargo())
        .args(["metadata", "--format-version", "1", "--all-features"])
        .output()
        .map_err(|e| Error::new(format!("could not run cargo metadata: {e}")))?;

    if !output.status.success() {
        return Err(Error::new(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr).trim(),
        )));
    }

    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|e| Error::new(format!("cargo metadata produced unreadable JSON: {e}")))?;

    parse_metadata(&metadata)
}

/// `cargo` honours the toolchain that invoked xtask, so prefer the environment cargo sets.
fn cargo() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned())
}

/// Turn `cargo metadata` output into the graph [`check`] wants.
///
/// The resolve graph is used rather than the declared dependency lists because it names what
/// actually resolved, including renamed and feature-gated crates.
fn parse_metadata(metadata: &serde_json::Value) -> Result<Vec<Package>, Error> {
    let packages = metadata
        .get("packages")
        .and_then(|p| p.as_array())
        .ok_or_else(|| Error::new("cargo metadata has no `packages` array"))?;

    let members: BTreeSet<&str> = metadata
        .get("workspace_members")
        .and_then(|m| m.as_array())
        .ok_or_else(|| Error::new("cargo metadata has no `workspace_members` array"))?
        .iter()
        .filter_map(|id| id.as_str())
        .collect();

    // id -> name, so resolve nodes (which speak in ids) can be named.
    let mut name_of_id: BTreeMap<&str, &str> = BTreeMap::new();
    for package in packages {
        let id = package.get("id").and_then(|v| v.as_str());
        let name = package.get("name").and_then(|v| v.as_str());
        if let (Some(id), Some(name)) = (id, name) {
            name_of_id.insert(id, name);
        }
    }

    let nodes = metadata
        .get("resolve")
        .and_then(|r| r.get("nodes"))
        .and_then(|n| n.as_array())
        .ok_or_else(|| Error::new("cargo metadata has no `resolve.nodes` array"))?;

    let mut graph: Vec<Package> = Vec::with_capacity(nodes.len());
    for node in nodes {
        let Some(id) = node.get("id").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(&name) = name_of_id.get(id) else {
            continue;
        };

        let mut deps: Vec<(String, DepKind)> = Vec::new();
        let node_deps = node.get("deps").and_then(|d| d.as_array());
        for dep in node_deps.into_iter().flatten() {
            let Some(dep_id) = dep.get("pkg").and_then(|v| v.as_str()) else {
                continue;
            };
            let Some(&dep_name) = name_of_id.get(dep_id) else {
                continue;
            };
            let kinds = dep.get("dep_kinds").and_then(|k| k.as_array());
            for kind in kinds.into_iter().flatten() {
                // A normal dependency reports `kind: null`; dev and build name themselves.
                let kind = match kind.get("kind").and_then(|v| v.as_str()) {
                    None => DepKind::Normal,
                    Some("dev") => DepKind::Dev,
                    Some("build") => DepKind::Build,
                    Some(_) => continue,
                };
                deps.push((dep_name.to_owned(), kind));
            }
        }

        graph.push(Package {
            name: name.to_owned(),
            workspace_member: members.contains(id),
            deps,
        });
    }

    Ok(graph)
}

// ---------------------------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------------------------

/// Run the check against the real workspace, printing the plan and any violations.
///
/// Returns the number of violations, so the caller decides the exit code.
pub fn run(manifest_path: &std::path::Path) -> Result<usize, Error> {
    let text = std::fs::read_to_string(manifest_path)
        .map_err(|e| Error::new(format!("could not read {}: {e}", manifest_path.display())))?;
    let plan = Plan::from_toml(&text)?;
    let graph = workspace_graph()?;

    let declared: usize = plan.level_of.len();
    let present = graph.iter().filter(|p| p.workspace_member).count();
    println!("layers: {declared} crates declared, {present} present in the workspace");
    for (level, purpose, crates) in plan.table() {
        let marker = if level == plan.ui_layer {
            " <- interface layer"
        } else {
            ""
        };
        println!("  L{level}{marker}  {purpose}");
        if !crates.is_empty() {
            println!("        {}", crates.join(", "));
        }
    }

    let violations = check(&plan, &graph);
    if violations.is_empty() {
        println!("layers: OK");
        return Ok(0);
    }

    eprintln!("\nlayers: {} violation(s)", violations.len());
    for violation in &violations {
        eprintln!("  - {violation}");
    }
    Ok(violations.len())
}

// ---------------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// A fixture plan with the shape the real manifest has: a sparse level numbering, an
    /// interface layer in the middle, and forbidden crates grouped by category.
    const FIXTURE: &str = r#"
ui-layer = 6

[[layer]]
level = 0
purpose = "vocabulary"
crates = ["low", "low-two"]

[[layer]]
level = 2
purpose = "document"
crates = ["mid"]

[[layer]]
level = 6
purpose = "interface"
crates = ["ui"]

[forbidden]
gui-toolkit = ["some-toolkit"]
windowing = ["some-window"]
"#;

    fn plan() -> Plan {
        match Plan::from_toml(FIXTURE) {
            Ok(p) => p,
            Err(e) => unreachable!("fixture manifest must parse: {e}"),
        }
    }

    fn member(name: &str, deps: &[(&str, DepKind)]) -> Package {
        Package {
            name: name.to_owned(),
            workspace_member: true,
            deps: deps.iter().map(|&(n, k)| (n.to_owned(), k)).collect(),
        }
    }

    fn external(name: &str, deps: &[&str]) -> Package {
        Package {
            name: name.to_owned(),
            workspace_member: false,
            deps: deps
                .iter()
                .map(|&n| (n.to_owned(), DepKind::Normal))
                .collect(),
        }
    }

    #[test]
    fn manifest_parses_into_a_readable_table() {
        let plan = plan();
        let table = plan.table();
        assert_eq!(table.len(), 3, "three layers declared");
        let levels: Vec<u32> = table.iter().map(|&(l, _, _)| l).collect();
        assert!(
            levels.windows(2).all(|w| w[0] < w[1]),
            "ascending: {levels:?}"
        );
        let (_, purpose, crates) = table.first().expect("a first layer");
        assert_eq!(*purpose, "vocabulary");
        assert_eq!(*crates, vec!["low", "low-two"]);
    }

    #[test]
    fn ui_layer_must_be_a_declared_layer() {
        let text = FIXTURE.replace("ui-layer = 6", "ui-layer = 9");
        let error = Plan::from_toml(&text).expect_err("ui-layer 9 is not declared");
        assert!(error.to_string().contains("ui-layer"), "{error}");
    }

    #[test]
    fn a_clean_workspace_has_no_violations() {
        let graph = vec![
            member("low", &[]),
            member("low-two", &[]),
            member("mid", &[("low", DepKind::Normal)]),
            member(
                "ui",
                &[("mid", DepKind::Normal), ("some-toolkit", DepKind::Normal)],
            ),
            external("some-toolkit", &[]),
        ];
        assert_eq!(
            check(&plan(), &graph),
            vec![],
            "the interface layer may use a toolkit"
        );
    }

    #[test]
    fn same_layer_dependency_names_both_crates_and_the_layer() {
        let graph = vec![
            member("low", &[("low-two", DepKind::Normal)]),
            member("low-two", &[]),
        ];
        let found = check(&plan(), &graph);
        assert_eq!(
            found,
            vec![Violation::SameLayer {
                from: "low".to_owned(),
                to: "low-two".to_owned(),
                level: 0,
            }],
        );
        let message = found.first().expect("one violation").to_string();
        for needle in ["low", "low-two", "L0"] {
            assert!(message.contains(needle), "{message} must name {needle}");
        }
    }

    #[test]
    fn upward_dependency_names_the_edge_and_both_levels() {
        let graph = vec![
            member("low", &[("mid", DepKind::Normal)]),
            member("mid", &[]),
        ];
        let found = check(&plan(), &graph);
        assert_eq!(
            found,
            vec![Violation::Upward {
                from: "low".to_owned(),
                from_level: 0,
                to: "mid".to_owned(),
                to_level: 2,
            }],
        );
        let message = found.first().expect("one violation").to_string();
        for needle in ["low", "mid", "L0", "L2"] {
            assert!(message.contains(needle), "{message} must name {needle}");
        }
    }

    #[test]
    fn unassigned_workspace_crate_is_named() {
        let graph = vec![member("low", &[]), member("stranger", &[])];
        let found = check(&plan(), &graph);
        assert_eq!(
            found,
            vec![Violation::Unassigned {
                crate_name: "stranger".to_owned()
            }],
        );
        assert!(
            found
                .first()
                .expect("one violation")
                .to_string()
                .contains("stranger"),
            "the message must name the crate",
        );
    }

    #[test]
    fn external_crate_absent_from_the_manifest_is_not_a_violation() {
        let graph = vec![
            member("low", &[("some-helper", DepKind::Normal)]),
            external("some-helper", &[]),
        ];
        assert_eq!(
            check(&plan(), &graph),
            vec![],
            "only workspace crates need a layer"
        );
    }

    #[test]
    fn transitive_forbidden_dependency_reports_the_whole_path() {
        let graph = vec![
            member("mid", &[("innocent", DepKind::Normal)]),
            external("innocent", &["also-innocent"]),
            external("also-innocent", &["some-window"]),
            external("some-window", &[]),
        ];
        let found = check(&plan(), &graph);
        let Some(Violation::Forbidden {
            from,
            category,
            path,
            ..
        }) = found.first()
        else {
            unreachable!("expected a forbidden violation, got {found:?}");
        };
        assert_eq!(from, "mid");
        assert_eq!(
            category, "windowing",
            "the report names the category it was listed under"
        );
        assert_eq!(
            *path,
            vec!["mid", "innocent", "also-innocent", "some-window"],
            "the path runs from the offending crate to the forbidden one",
        );
        let message = found.first().expect("one violation").to_string();
        assert!(message.contains("some-window"), "{message}");
        assert!(
            message.contains("innocent"),
            "{message} must show the path, not just the ends"
        );
    }

    #[test]
    fn the_interface_layer_and_above_may_reach_forbidden_crates() {
        let graph = vec![
            member("ui", &[("some-toolkit", DepKind::Normal)]),
            external("some-toolkit", &[]),
        ];
        assert_eq!(check(&plan(), &graph), vec![]);
    }

    const NETWORKING_FIXTURE: &str = r#"
ui-layer = 6

[[layer]]
level = 0
purpose = "vocabulary"
crates = ["low"]

[[layer]]
level = 5
purpose = "session"
crates = ["mid", "assistant"]

[[layer]]
level = 6
purpose = "interface"
crates = ["ui"]

[forbidden]
gui-toolkit = ["some-toolkit"]
networking = ["some-network"]

[allow]
networking = ["assistant"]
"#;

    fn networking_plan() -> Plan {
        match Plan::from_toml(NETWORKING_FIXTURE) {
            Ok(p) => p,
            Err(e) => unreachable!("fixture manifest must parse: {e}"),
        }
    }

    /// The exception a networking assistant crate needs: it alone may reach the forbidden
    /// networking category, every other crate below the interface layer still cannot.
    #[test]
    fn a_named_exception_exempts_only_the_crate_it_names() {
        let allowed = vec![
            member("assistant", &[("some-network", DepKind::Normal)]),
            external("some-network", &[]),
        ];
        assert_eq!(
            check(&networking_plan(), &allowed),
            vec![],
            "the crate the exception names reaches the category it names and nothing is \
             reported",
        );

        let not_allowed = vec![
            member("mid", &[("some-network", DepKind::Normal)]),
            external("some-network", &[]),
        ];
        let found = check(&networking_plan(), &not_allowed);
        assert!(
            matches!(
                found.as_slice(),
                [Violation::Forbidden { from, category, .. }]
                    if from == "mid" && category == "networking"
            ),
            "a crate the exception does not name is still refused the same category: {found:?}",
        );
    }

    /// An exception is scoped to its own category: being allowed to reach the networking
    /// category does not also permit a GUI toolkit.
    #[test]
    fn a_named_exception_does_not_widen_to_other_forbidden_categories() {
        let graph = vec![
            member("assistant", &[("some-toolkit", DepKind::Normal)]),
            external("some-toolkit", &[]),
        ];
        let found = check(&networking_plan(), &graph);
        assert!(
            matches!(
                found.as_slice(),
                [Violation::Forbidden { from, category, .. }]
                    if from == "assistant" && category == "gui-toolkit"
            ),
            "the networking exception must not spill over into other categories: {found:?}",
        );
    }

    #[test]
    fn a_dev_dependency_does_not_trip_the_forbidden_rule() {
        let graph = vec![
            member("mid", &[("some-toolkit", DepKind::Dev)]),
            external("some-toolkit", &[]),
        ];
        assert_eq!(
            check(&plan(), &graph),
            vec![],
            "dev-dependencies are not resolved for a normal build",
        );
    }

    #[test]
    fn a_dev_dependency_does_trip_the_layer_rule() {
        let graph = vec![member("low", &[("mid", DepKind::Dev)]), member("mid", &[])];
        assert!(
            matches!(
                check(&plan(), &graph).first(),
                Some(Violation::Upward { .. })
            ),
            "a test reaching up the layers is still the mistake layering prevents",
        );
    }

    #[test]
    fn a_crate_in_two_layers_is_reported() {
        let text = FIXTURE.replace(r#"crates = ["mid"]"#, r#"crates = ["mid", "low"]"#);
        let plan = Plan::from_toml(&text).expect("the manifest still parses");
        let found = check(&plan, &[member("low", &[]), member("mid", &[])]);
        let Some(Violation::DuplicateAssignment { crate_name, levels }) = found.first() else {
            unreachable!("expected a duplicate assignment, got {found:?}");
        };
        assert_eq!(crate_name, "low");
        assert_eq!(*levels, vec![0, 2]);
    }

    #[test]
    fn a_cycle_among_external_crates_does_not_hang_the_search() {
        let graph = vec![
            member("mid", &[("a", DepKind::Normal)]),
            external("a", &["b"]),
            external("b", &["a"]),
        ];
        assert_eq!(
            check(&plan(), &graph),
            vec![],
            "the search terminates and finds nothing"
        );
    }

    #[test]
    fn metadata_without_the_expected_shape_is_an_error_not_a_panic() {
        for text in [
            "{}",
            r#"{"packages":[]}"#,
            r#"{"packages":[],"workspace_members":[]}"#,
        ] {
            let value: serde_json::Value =
                serde_json::from_str(text).expect("the fixture is valid JSON");
            assert!(parse_metadata(&value).is_err(), "{text} must be rejected");
        }
    }

    #[test]
    fn metadata_is_parsed_into_members_externals_and_dep_kinds() {
        let value: serde_json::Value = serde_json::from_str(
            r#"{
              "packages": [
                {"id": "id-low",  "name": "low"},
                {"id": "id-ext",  "name": "ext"}
              ],
              "workspace_members": ["id-low"],
              "resolve": {"nodes": [
                {"id": "id-low", "deps": [
                  {"pkg": "id-ext", "dep_kinds": [{"kind": null}, {"kind": "dev"}]}
                ]},
                {"id": "id-ext", "deps": []}
              ]}
            }"#,
        )
        .expect("the fixture is valid JSON");

        let graph = parse_metadata(&value).expect("the fixture has the expected shape");
        assert_eq!(graph.len(), 2);
        let low = graph
            .iter()
            .find(|p| p.name == "low")
            .expect("low is in the graph");
        assert!(low.workspace_member);
        assert_eq!(
            low.deps,
            vec![
                ("ext".to_owned(), DepKind::Normal),
                ("ext".to_owned(), DepKind::Dev)
            ],
            "a null kind is a normal dependency and each kind is kept separately",
        );
        let ext = graph
            .iter()
            .find(|p| p.name == "ext")
            .expect("ext is in the graph");
        assert!(
            !ext.workspace_member,
            "a crate outside workspace_members is external"
        );
    }
}

/// Tests that keep `docs/architecture.md` honest about the layer manifest.
///
/// The task behind this module asks that every crate named in the document exists in
/// `layers.toml`. The reverse is checked too, because the way a layer table goes stale is by
/// omission: a change adds a crate to the manifest and forgets the prose.
#[cfg(test)]
mod architecture_doc {
    use super::*;

    const DOC: &str = include_str!("../../docs/architecture.md");
    const MANIFEST: &str = include_str!("../../layers.toml");

    /// Every crate name the document mentions in backticks.
    ///
    /// Only a span whose whole content is a crate name counts, so prose like
    /// `vietcell-calc -> some-helper -> winit` and commands like `cargo xtask ci` are not
    /// mistaken for one.
    fn crates_named_in_doc() -> BTreeSet<String> {
        let mut found = BTreeSet::new();
        let mut inside = false;
        let mut current = String::new();
        for ch in DOC.chars() {
            if ch == '`' {
                if inside && is_crate_name(current.trim()) {
                    found.insert(current.trim().to_owned());
                }
                current.clear();
                inside = !inside;
            } else if inside {
                current.push(ch);
            }
        }
        found
    }

    /// Whether a token is one of VietCell's crate names or the tooling crate.
    fn is_crate_name(token: &str) -> bool {
        if token == "xtask" {
            return true;
        }
        let Some(rest) = token.strip_prefix("vietcell") else {
            return false;
        };
        rest.is_empty()
            || (rest.starts_with('-')
                && rest.split('-').skip(1).all(|part| {
                    !part.is_empty()
                        && part
                            .chars()
                            // Digits are part of a crate name: `vietcell-i18n`.
                            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
                }))
    }

    fn declared() -> BTreeSet<String> {
        match Plan::from_toml(MANIFEST) {
            Ok(plan) => plan.level_of.keys().cloned().collect(),
            Err(e) => unreachable!("the committed layers.toml must parse: {e}"),
        }
    }

    #[test]
    fn every_crate_named_in_the_document_is_assigned_a_layer() {
        let undeclared: Vec<String> = crates_named_in_doc()
            .difference(&declared())
            .cloned()
            .collect();
        assert!(
            undeclared.is_empty(),
            "docs/architecture.md names crates that layers.toml does not assign a layer: {undeclared:?}",
        );
    }

    #[test]
    fn every_crate_assigned_a_layer_is_named_in_the_document() {
        let unmentioned: Vec<String> = declared()
            .difference(&crates_named_in_doc())
            .cloned()
            .collect();
        assert!(
            unmentioned.is_empty(),
            "layers.toml assigns these crates a layer but docs/architecture.md never mentions \
             them, so the document is already out of date: {unmentioned:?}",
        );
    }

    #[test]
    fn tooling_is_above_the_interface_layer_yet_not_user_facing() {
        let plan = match Plan::from_toml(MANIFEST) {
            Ok(plan) => plan,
            Err(e) => unreachable!("the committed layers.toml must parse: {e}"),
        };
        assert!(
            plan.is_user_facing("vietcell-ui"),
            "the interface crate presents text to a person",
        );
        assert!(
            plan.is_user_facing("vietcell"),
            "and so does the application"
        );
        assert!(
            !plan.is_user_facing("xtask"),
            "tooling sits above the interface layer by number but its output goes to a              contributor's terminal; treating it as user-facing flagged 317 of its own              diagnostics once",
        );
        assert!(
            !plan.is_user_facing("vietcell-core"),
            "below the interface layer a literal is usually an interchange contract",
        );
        assert!(
            !plan.is_user_facing("vietcell-nonexistent"),
            "a crate with no layer answers no; the layer check reports it instead",
        );
    }

    #[test]
    fn the_document_states_the_interface_layer_the_manifest_declares() {
        let plan = match Plan::from_toml(MANIFEST) {
            Ok(plan) => plan,
            Err(e) => unreachable!("the committed layers.toml must parse: {e}"),
        };
        let stated = format!("**L{}**", plan.ui_layer);
        assert!(
            DOC.contains(&stated),
            "the document must name L{} as a layer; the forbidden-dependency rule is written \
             against it",
            plan.ui_layer,
        );
    }

    #[test]
    fn the_extractor_ignores_prose_and_commands() {
        assert!(is_crate_name("vietcell"));
        assert!(is_crate_name("vietcell-core"));
        assert!(is_crate_name("xtask"));
        assert!(!is_crate_name("cargo xtask ci"));
        assert!(!is_crate_name("vietcell-calc -> some-helper -> winit"));
        assert!(!is_crate_name("winit"));
        assert!(!is_crate_name("vietcell-"));
        assert!(!is_crate_name("unicode-ident"));
        assert!(
            is_crate_name("vietcell-i18n"),
            "a digit is part of a crate name"
        );
    }
}

/// Keeps the interface dependency policy in `docs/architecture.md` honest about the workspace
/// manifest.
///
/// The layer tests above cannot do this. Toolkit crates are third-party, so `layers.toml`
/// deliberately assigns them no layer, and the document names them in prose rather than in
/// backticks for the same reason -- which is exactly how that paragraph drifts out of date.
/// The pinned version is the link between the two files, so the reverse direction needs no
/// guess about which names are crates.
#[cfg(test)]
mod interface_dependency_doc {
    use super::*;

    const DOC: &str = include_str!("../../docs/architecture.md");
    const WORKSPACE: &str = include_str!("../../Cargo.toml");
    /// The version the document claims the toolkit is pinned at.
    const PIN: &str = "=0.37.0";

    /// The body of the interface dependency policy section.
    fn section() -> &'static str {
        DOC.split("## Interface dependency policy")
            .nth(1)
            .unwrap_or_default()
            .split("\n## ")
            .next()
            .unwrap_or_default()
    }

    /// Crate names the section claims are pinned in the manifest. The toolkit family shares a
    /// name prefix, which is what makes them findable in prose at all.
    fn toolkit_named_in_doc() -> BTreeSet<String> {
        section()
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
            .filter(|word| word.starts_with("egui") || word.starts_with("eframe"))
            .map(str::to_owned)
            .collect()
    }

    /// Every `[workspace.dependencies]` entry, with the version it is pinned at.
    fn workspace_dependencies() -> BTreeMap<String, String> {
        let table = WORKSPACE
            .split("[workspace.dependencies]")
            .nth(1)
            .unwrap_or_default()
            .split("\n[")
            .next()
            .unwrap_or_default();
        let mut found = BTreeMap::new();
        for line in table.lines() {
            let line = line.trim();
            if line.starts_with('#') || line.is_empty() {
                continue;
            }
            let Some((name, rest)) = line.split_once('=') else {
                continue;
            };
            let version = rest
                .split("version")
                .nth(1)
                .unwrap_or(rest)
                .split('"')
                .nth(1)
                .unwrap_or_default();
            found.insert(name.trim().to_owned(), version.to_owned());
        }
        found
    }

    #[test]
    fn every_toolkit_crate_the_document_names_is_in_the_workspace_manifest() {
        let named = toolkit_named_in_doc();
        assert!(
            !named.is_empty(),
            "no toolkit crate was found in the interface dependency policy, so this test would \
             pass without comparing anything",
        );
        let declared = workspace_dependencies();
        let absent: Vec<&String> = named
            .iter()
            .filter(|n| !declared.contains_key(*n))
            .collect();
        assert!(
            absent.is_empty(),
            "docs/architecture.md says these are pinned in the workspace manifest, but the \
             manifest does not declare them: {absent:?}",
        );
    }

    #[test]
    fn every_crate_pinned_at_the_toolkit_version_is_named_in_the_document() {
        let declared = workspace_dependencies();
        let pinned: Vec<&String> = declared
            .iter()
            .filter(|(_, version)| *version == PIN)
            .map(|(name, _)| name)
            .collect();
        assert!(
            !pinned.is_empty(),
            "no workspace dependency is pinned at {PIN}, so the document's claim cannot be checked",
        );
        let body = section();
        let undocumented: Vec<&&String> = pinned
            .iter()
            .filter(|n| !body.contains(n.as_str()))
            .collect();
        assert!(
            undocumented.is_empty(),
            "these crates are pinned at {PIN} in the workspace manifest but the interface \
             dependency policy never names them: {undocumented:?}",
        );
    }
}
