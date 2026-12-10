//! `cargo xtask assets` — checks that every asset and every dependency has recorded provenance.
//!
//! Split like the layer check: [`check`] is pure over the policy, the recorded attribution and
//! the observed state, so the tests drive it with fixtures; [`run`] reads `licences.toml`, the
//! attribution file, the assets directory and `cargo metadata`.
//!
//! Licence expressions are evaluated rather than string-matched. `Unlicense OR MIT` is
//! satisfiable from MIT alone, while `(MIT OR Apache-2.0) AND Unicode-3.0` needs Unicode-3.0
//! permitted as well, and no amount of comparing whole strings gets that right.
//! Legacy Cargo syntax (`MIT/Apache-2.0`) is deliberately accepted as OR, but only between
//! recognised licence identifiers. A slash in a custom identifier is kept verbatim.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};

/// Why the check could not run, as opposed to a violation it found.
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

// ---------------------------------------------------------------------------------------------
// Licence expressions
// ---------------------------------------------------------------------------------------------

/// An SPDX licence expression, far enough parsed to answer one question: can it be satisfied
/// using only permitted licences?
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Expr {
    /// A licence identifier, including any `WITH <exception>` suffix, which SPDX treats as part
    /// of the identity rather than a separate term.
    Id(String),
    /// Every operand must be permitted.
    All(Vec<Expr>),
    /// At least one operand must be permitted.
    Any(Vec<Expr>),
}

impl Expr {
    /// Parse an SPDX expression. `AND` binds tighter than `OR`, as SPDX specifies.
    pub fn parse(text: &str) -> Result<Self, Error> {
        let tokens = tokenize(text);
        let mut at = 0usize;
        let expr = parse_or(&tokens, &mut at)?;
        if at != tokens.len() {
            return Err(Error::new(format!(
                "licence expression `{text}`: unexpected `{}`",
                tokens.get(at).map_or("", |t| t.as_str()),
            )));
        }
        Ok(expr)
    }

    /// A canonical form, for comparing two expressions by meaning rather than by spelling.
    ///
    /// `AND` and `OR` are both commutative and associative, so nested nodes of the same kind
    /// flatten and operands sort. That makes cargo's pre-SPDX `MIT/Apache-2.0` compare equal to
    /// `MIT OR Apache-2.0`, and `Apache-2.0 OR MIT` equal to both. It is deliberately not a full
    /// SPDX equivalence: it does not distribute `AND` over `OR`, so it can report two
    /// expressions as different that a complete decision procedure would call equal. It never
    /// reports two different licences as the same, which is the direction that would matter.
    pub fn canonical(&self) -> Self {
        let (parts, conjunction) = match self {
            Self::Id(id) => return Self::Id(id.clone()),
            Self::All(parts) => (parts, true),
            Self::Any(parts) => (parts, false),
        };
        let mut flat: Vec<Self> = Vec::new();
        for part in parts {
            match part.canonical() {
                Self::All(inner) if conjunction => flat.extend(inner),
                Self::Any(inner) if !conjunction => flat.extend(inner),
                other => flat.push(other),
            }
        }
        flat.sort();
        flat.dedup();
        if let [only] = flat.as_slice() {
            return only.clone();
        }
        if conjunction {
            Self::All(flat)
        } else {
            Self::Any(flat)
        }
    }

    /// Whether this expression can be satisfied from `permitted` alone.
    pub fn satisfied_by(&self, permitted: &BTreeSet<String>) -> bool {
        match self {
            Self::Id(id) => permitted.contains(id),
            Self::All(parts) => parts.iter().all(|p| p.satisfied_by(permitted)),
            Self::Any(parts) => parts.iter().any(|p| p.satisfied_by(permitted)),
        }
    }

    /// Every identifier in the expression that is not permitted. Used for the message: naming
    /// the whole expression is not actionable, naming the offending terms is.
    pub fn offending(&self, permitted: &BTreeSet<String>) -> Vec<String> {
        let mut out = BTreeSet::new();
        self.collect_offending(permitted, &mut out);
        out.into_iter().collect()
    }

    fn collect_offending(&self, permitted: &BTreeSet<String>, out: &mut BTreeSet<String>) {
        match self {
            Self::Id(id) => {
                if !permitted.contains(id) {
                    out.insert(id.clone());
                }
            }
            Self::All(parts) | Self::Any(parts) => {
                for part in parts {
                    part.collect_offending(permitted, out);
                }
            }
        }
    }
}

/// Split an expression into identifiers, operators and parentheses.
fn tokenize(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    for ch in text.chars() {
        match ch {
            '(' | ')' => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
                tokens.push(ch.to_string());
            }
            c if c.is_whitespace() => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    let mut expanded = Vec::new();
    for (at, token) in tokens.iter().enumerate() {
        let parts: Vec<_> = token.split('/').collect();
        if parts.len() > 1 && parts.iter().all(|id| legacy_identifier(id)) {
            for (index, part) in parts.iter().enumerate() {
                if index > 0 {
                    expanded.push("OR".to_owned());
                }
                expanded.push((*part).to_owned());
            }
        } else if token == "/"
            && at
                .checked_sub(1)
                .and_then(|i| tokens.get(i))
                .is_some_and(|id| legacy_identifier(id))
            && tokens.get(at + 1).is_some_and(|id| legacy_identifier(id))
        {
            expanded.push("OR".to_owned());
        } else {
            expanded.push(token.clone());
        }
    }
    expanded
}

fn legacy_identifier(id: &str) -> bool {
    matches!(
        id,
        "MIT"
            | "Apache-2.0"
            | "Unlicense"
            | "BSD-2-Clause"
            | "BSD-3-Clause"
            | "ISC"
            | "Zlib"
            | "BSL-1.0"
            | "0BSD"
            | "CC0-1.0"
            | "MPL-2.0"
            | "EPL-2.0"
            | "GPL-2.0"
            | "GPL-3.0"
            | "LGPL-2.1"
            | "LGPL-3.0"
            | "AGPL-3.0"
            | "GPL-2.0-only"
            | "GPL-3.0-only"
            | "GPL-2.0-or-later"
            | "GPL-3.0-or-later"
    )
}

fn parse_or(tokens: &[String], at: &mut usize) -> Result<Expr, Error> {
    let mut parts = vec![parse_and(tokens, at)?];
    while tokens
        .get(*at)
        .is_some_and(|t| t.eq_ignore_ascii_case("OR"))
    {
        *at += 1;
        parts.push(parse_and(tokens, at)?);
    }
    Ok(if parts.len() == 1 {
        parts.pop().unwrap_or(Expr::Id(String::new()))
    } else {
        Expr::Any(parts)
    })
}

fn parse_and(tokens: &[String], at: &mut usize) -> Result<Expr, Error> {
    let mut parts = vec![parse_atom(tokens, at)?];
    while tokens
        .get(*at)
        .is_some_and(|t| t.eq_ignore_ascii_case("AND"))
    {
        *at += 1;
        parts.push(parse_atom(tokens, at)?);
    }
    Ok(if parts.len() == 1 {
        parts.pop().unwrap_or(Expr::Id(String::new()))
    } else {
        Expr::All(parts)
    })
}

fn parse_atom(tokens: &[String], at: &mut usize) -> Result<Expr, Error> {
    let Some(token) = tokens.get(*at) else {
        return Err(Error::new("licence expression ends early"));
    };

    if token == "(" {
        *at += 1;
        let inner = parse_or(tokens, at)?;
        if tokens.get(*at).map(String::as_str) != Some(")") {
            return Err(Error::new("licence expression has an unclosed `(`"));
        }
        *at += 1;
        return Ok(inner);
    }
    if token == ")" {
        return Err(Error::new("licence expression has an unmatched `)`"));
    }
    if token.eq_ignore_ascii_case("OR") || token.eq_ignore_ascii_case("AND") {
        return Err(Error::new(format!(
            "licence expression has `{token}` where a licence was expected",
        )));
    }

    // `A WITH B` is one identifier: the exception changes which licence it is.
    let mut id = token.clone();
    *at += 1;
    if tokens
        .get(*at)
        .is_some_and(|t| t.eq_ignore_ascii_case("WITH"))
    {
        let Some(exception) = tokens.get(*at + 1) else {
            return Err(Error::new("licence expression ends after `WITH`"));
        };
        id = format!("{id} WITH {exception}");
        *at += 2;
    }
    Ok(Expr::Id(id))
}

// ---------------------------------------------------------------------------------------------
// Inputs
// ---------------------------------------------------------------------------------------------

/// `licences.toml`.
#[derive(Debug, serde::Deserialize)]
pub struct Policy {
    #[serde(rename = "permitted-shipping")]
    pub permitted: BTreeSet<String>,
    #[serde(rename = "permitted-development")]
    pub development: BTreeSet<String>,
    #[serde(rename = "assets-dir")]
    pub assets_dir: String,
    #[serde(rename = "attribution-file")]
    pub attribution_file: String,
}

/// One dependency as cargo reports it.
#[derive(Clone, Debug)]
pub struct Dependency {
    pub name: String,
    /// `None` when the package declares no licence field, which is itself a violation.
    pub licence: Option<String>,
    /// Whether a workspace crate depends on it directly. Direct dependencies must carry a
    /// recorded reason; transitive ones arrive as a consequence and only need listing.
    pub direct: bool,
    pub closure: Closure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Closure {
    Shipping,
    Development,
}
impl Closure {
    pub fn label(self) -> &'static str {
        match self {
            Self::Shipping => "shipping",
            Self::Development => "development",
        }
    }
}

/// What `ATTRIBUTION.md` records.
#[derive(Clone, Debug, Default)]
pub struct Attribution {
    /// Crate name to the licence recorded for it.
    pub dependencies: BTreeMap<String, String>,
    /// Crate names whose row carries a non-empty reason.
    pub with_reason: BTreeSet<String>,
    pub development: BTreeSet<String>,
    /// Asset paths, relative to the repository root, with the origin recorded for each.
    pub assets: BTreeMap<String, String>,
    pub asset_licences: BTreeMap<String, String>,
}

/// Something the check found wrong.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Violation {
    UnrecordedAsset {
        path: String,
    },
    AssetWithoutOrigin {
        path: String,
    },
    AssetLicenceNotPermitted {
        path: String,
        licence: String,
    },
    StaleAssetRecord {
        path: String,
    },
    UnrecordedDependency {
        name: String,
        licence: String,
    },
    StaleDependencyRecord {
        name: String,
    },
    LicenceMismatch {
        name: String,
        recorded: String,
        actual: String,
    },
    LicenceNotPermitted {
        name: String,
        licence: String,
        offending: Vec<String>,
        closure: Closure,
    },
    ClosureMismatch {
        name: String,
        recorded: Closure,
        actual: Closure,
    },
    MissingLicenceField {
        name: String,
    },
    UnreadableLicence {
        name: String,
        licence: String,
        reason: String,
    },
    DirectDependencyWithoutReason {
        name: String,
    },
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AssetLicenceNotPermitted { path, licence } => write!(
                f,
                "asset `{path}` declares `{licence}`, which the shipping policy does not permit"
            ),
            Self::UnrecordedAsset { path } => write!(
                f,
                "asset `{path}` has no row in the attribution file; \
                 record where it came from and under what terms",
            ),
            Self::AssetWithoutOrigin { path } => write!(
                f,
                "asset `{path}` is listed in the attribution file with no origin",
            ),
            Self::StaleAssetRecord { path } => write!(
                f,
                "the attribution file records asset `{path}`, which no longer exists; \
                 remove the row",
            ),
            Self::UnrecordedDependency { name, licence } => write!(
                f,
                "dependency `{name}` ({licence}) has no row in the attribution file",
            ),
            Self::StaleDependencyRecord { name } => write!(
                f,
                "the attribution file records dependency `{name}`, which is no longer in the \
                 dependency graph; remove the row",
            ),
            Self::LicenceMismatch {
                name,
                recorded,
                actual,
            } => write!(
                f,
                "dependency `{name}` is recorded as `{recorded}` but now declares `{actual}`; \
                 check the new terms are acceptable, then update the row",
            ),
            Self::LicenceNotPermitted {
                name,
                licence,
                offending,
                closure,
            } => write!(
                f,
                "dependency `{name}` declares `{licence}`, which licences.toml does not permit \
                 in the {} closure ({}); it may not be added",
                closure.label(),
                offending.join(", "),
            ),
            Self::ClosureMismatch {
                name,
                recorded,
                actual,
            } => write!(
                f,
                "dependency `{name}` moved from {} to {} closure; review and update attribution",
                recorded.label(),
                actual.label()
            ),
            Self::MissingLicenceField { name } => write!(
                f,
                "dependency `{name}` declares no licence; provenance cannot be established, \
                 so it may not be added",
            ),
            Self::UnreadableLicence {
                name,
                licence,
                reason,
            } => write!(
                f,
                "dependency `{name}` declares `{licence}`, which could not be read as an SPDX \
                 expression: {reason}",
            ),
            Self::DirectDependencyWithoutReason { name } => write!(
                f,
                "direct dependency `{name}` is recorded with no reason; \
                 say what it is here for",
            ),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The check
// ---------------------------------------------------------------------------------------------

/// Check the observed state against the policy and the recorded attribution.
pub fn check(
    policy: &Policy,
    recorded: &Attribution,
    assets: &[String],
    dependencies: &[Dependency],
) -> Vec<Violation> {
    let mut found = Vec::new();

    for path in assets {
        match recorded.assets.get(path) {
            None => found.push(Violation::UnrecordedAsset { path: path.clone() }),
            Some(origin) if origin.trim().is_empty() => {
                found.push(Violation::AssetWithoutOrigin { path: path.clone() });
            }
            Some(_) => {}
        }
        let licence = recorded.asset_licences.get(path);
        let is_font = [".ttf", ".otf", ".woff", ".woff2"]
            .iter()
            .any(|suffix| path.ends_with(suffix));
        if (is_font || licence.is_some())
            && !licence.is_some_and(|text| {
                Expr::parse(text).is_ok_and(|expr| expr.satisfied_by(&policy.permitted))
            })
        {
            found.push(Violation::AssetLicenceNotPermitted {
                path: path.clone(),
                licence: licence.cloned().unwrap_or_default(),
            });
        }
    }

    let present: BTreeSet<&str> = assets.iter().map(String::as_str).collect();
    for path in recorded.assets.keys() {
        if !present.contains(path.as_str()) {
            found.push(Violation::StaleAssetRecord { path: path.clone() });
        }
    }

    for dependency in dependencies {
        let permitted = match dependency.closure {
            Closure::Shipping => &policy.permitted,
            Closure::Development => &policy.development,
        };
        let Some(licence) = dependency.licence.as_deref() else {
            found.push(Violation::MissingLicenceField {
                name: dependency.name.clone(),
            });
            continue;
        };

        match Expr::parse(licence) {
            Err(error) => found.push(Violation::UnreadableLicence {
                name: dependency.name.clone(),
                licence: licence.to_owned(),
                reason: error.to_string(),
            }),
            Ok(expr) => {
                if !expr.satisfied_by(permitted) {
                    found.push(Violation::LicenceNotPermitted {
                        name: dependency.name.clone(),
                        licence: licence.to_owned(),
                        offending: expr.offending(permitted),
                        closure: dependency.closure,
                    });
                }
            }
        }

        if recorded.dependencies.contains_key(&dependency.name) {
            let recorded_closure = if recorded.development.contains(&dependency.name) {
                Closure::Development
            } else {
                Closure::Shipping
            };
            if recorded_closure != dependency.closure {
                found.push(Violation::ClosureMismatch {
                    name: dependency.name.clone(),
                    recorded: recorded_closure,
                    actual: dependency.closure,
                });
            }
        }

        match recorded.dependencies.get(&dependency.name) {
            None => found.push(Violation::UnrecordedDependency {
                name: dependency.name.clone(),
                licence: licence.to_owned(),
            }),
            Some(recorded_licence) if recorded_licence != licence => {
                found.push(Violation::LicenceMismatch {
                    name: dependency.name.clone(),
                    recorded: recorded_licence.clone(),
                    actual: licence.to_owned(),
                });
            }
            Some(_) => {}
        }

        if dependency.direct && !recorded.with_reason.contains(&dependency.name) {
            found.push(Violation::DirectDependencyWithoutReason {
                name: dependency.name.clone(),
            });
        }
    }

    let in_graph: BTreeSet<&str> = dependencies.iter().map(|d| d.name.as_str()).collect();
    for name in recorded.dependencies.keys() {
        if !in_graph.contains(name.as_str()) {
            found.push(Violation::StaleDependencyRecord { name: name.clone() });
        }
    }

    found.sort();
    found.dedup();
    found
}

// ---------------------------------------------------------------------------------------------
// Reading the repository
// ---------------------------------------------------------------------------------------------

/// Parse the two tables out of the attribution file.
///
/// The format is a markdown table per section so the file stays readable; rows are
/// `| name | licence | reason |` under `## Dependencies` and `| path | origin | licence |`
/// under `## Assets`. A row whose first cell is empty, or a separator row, is skipped.
pub fn parse_attribution(text: &str) -> Attribution {
    let mut out = Attribution::default();
    let mut section = Section::None;

    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(heading) = trimmed.strip_prefix("## ") {
            let heading = heading.trim().to_ascii_lowercase();
            section = if heading.contains("dependenc") {
                Section::Dependencies
            } else if heading.contains("asset") {
                Section::Assets
            } else {
                Section::None
            };
            continue;
        }
        if !trimmed.starts_with('|') {
            continue;
        }

        let cells: Vec<String> = trimmed
            .trim_matches('|')
            .split('|')
            .map(|c| c.trim().trim_matches('`').trim().to_owned())
            .collect();
        let Some(first) = cells.first() else { continue };
        if first.is_empty() || first.chars().all(|c| c == '-' || c == ':') {
            continue;
        }
        if first.eq_ignore_ascii_case("crate") || first.eq_ignore_ascii_case("file") {
            continue;
        }

        match section {
            Section::Dependencies => {
                let licence = cells.get(1).cloned().unwrap_or_default();
                let reason = cells.get(2).cloned().unwrap_or_default();
                if !reason.trim().is_empty() {
                    out.with_reason.insert(first.clone());
                }
                out.dependencies.insert(first.clone(), licence);
                if cells.get(3).is_some_and(|scope| scope == "development") {
                    out.development.insert(first.clone());
                }
            }
            Section::Assets => {
                let origin = cells.get(1).cloned().unwrap_or_default();
                out.assets.insert(first.clone(), origin);
                out.asset_licences
                    .insert(first.clone(), cells.get(2).cloned().unwrap_or_default());
            }
            Section::None => {}
        }
    }
    out
}

enum Section {
    None,
    Dependencies,
    Assets,
}

/// Every file under the assets directory, as a repository-relative path with `/` separators.
fn walk_assets(root: &Path, assets_dir: &str) -> Result<Vec<String>, Error> {
    let base = root.join(assets_dir);
    if !base.is_dir() {
        return Ok(Vec::new());
    }

    let mut found = Vec::new();
    let mut stack = vec![base];
    while let Some(dir) = stack.pop() {
        let entries = std::fs::read_dir(&dir)
            .map_err(|e| Error::new(format!("could not read {}: {e}", dir.display())))?;
        for entry in entries {
            let entry =
                entry.map_err(|e| Error::new(format!("could not read {}: {e}", dir.display())))?;
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if let Ok(relative) = path.strip_prefix(root) {
                found.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    found.sort();
    Ok(found)
}

/// Ask cargo for every external package and whether a workspace crate depends on it directly.
fn dependencies() -> Result<Vec<Dependency>, Error> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let output = std::process::Command::new(cargo)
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
    parse_dependencies(&metadata)
}

/// Machine-readable input for the explicit attribution regeneration tool. This never edits
/// policy or provenance: normal `assets` always reports changed classifications as violations.
pub fn print_dependencies() -> Result<usize, Error> {
    let rows: Vec<_> = dependencies()?.into_iter().map(|d| serde_json::json!({
        "name": d.name, "licence": d.licence, "direct": d.direct, "closure": d.closure.label()
    })).collect();
    println!(
        "{}",
        serde_json::to_string_pretty(&rows).map_err(|e| Error::new(e.to_string()))?
    );
    Ok(0)
}

/// Pull the external packages and their licences out of `cargo metadata` output.
fn parse_dependencies(metadata: &serde_json::Value) -> Result<Vec<Dependency>, Error> {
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

    let nodes = metadata
        .get("resolve")
        .and_then(|r| r.get("nodes"))
        .and_then(|n| n.as_array())
        .ok_or_else(|| Error::new("cargo metadata has no resolved dependency graph"))?;
    let graph: BTreeMap<&str, &serde_json::Value> = nodes
        .iter()
        .filter_map(|n| n.get("id").and_then(|v| v.as_str()).map(|id| (id, n)))
        .collect();
    // xtask is a repository tool, never a product root. Every other workspace member is
    // conservatively treated as shipping; build dependencies count as shipping inputs too.
    let roots = packages
        .iter()
        .filter(|p| p.get("name").and_then(|v| v.as_str()) != Some("xtask"))
        .filter_map(|p| p.get("id").and_then(|v| v.as_str()))
        .filter(|id| members.contains(id));
    let shipping = dependency_closure(&graph, roots, false);
    let all = dependency_closure(&graph, members.iter().copied(), true);

    // Names a workspace crate lists itself, which is what "direct" means here.
    let mut direct: BTreeSet<&str> = BTreeSet::new();
    for package in packages {
        let Some(id) = package.get("id").and_then(|v| v.as_str()) else {
            continue;
        };
        if !members.contains(id) {
            continue;
        }
        let deps = package.get("dependencies").and_then(|d| d.as_array());
        for dep in deps.into_iter().flatten() {
            if let Some(name) = dep.get("name").and_then(|v| v.as_str()) {
                direct.insert(name);
            }
        }
    }

    let mut out = Vec::new();
    for package in packages {
        let Some(id) = package.get("id").and_then(|v| v.as_str()) else {
            continue;
        };
        if members.contains(id) {
            continue;
        }
        if !all.contains(id) {
            continue;
        }
        let Some(name) = package.get("name").and_then(|v| v.as_str()) else {
            continue;
        };
        let licence = package
            .get("license")
            .and_then(|v| v.as_str())
            .map(str::to_owned);
        let version = package
            .get("version")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_owned();
        out.push((
            version,
            Dependency {
                name: name.to_owned(),
                licence,
                direct: direct.contains(name),
                closure: if shipping.contains(id) {
                    Closure::Shipping
                } else {
                    Closure::Development
                },
            },
        ));
    }

    /// Whether two declared licences mean the same thing.
    ///
    /// A crate resolving at two versions must not be reported as a licence change merely because the
    /// two versions spell one licence differently. `bitflags` does exactly that: 1.x declares cargo's
    /// pre-SPDX `MIT/Apache-2.0`, 2.x the SPDX `MIT OR Apache-2.0`.
    fn same_licence(a: Option<&str>, b: Option<&str>) -> bool {
        match (a, b) {
            (None, None) => true,
            (Some(a), Some(b)) if a == b => true,
            (Some(a), Some(b)) => match (Expr::parse(a), Expr::parse(b)) {
                (Ok(a), Ok(b)) => a.canonical() == b.canonical(),
                // An unreadable expression is a violation reported on its own row. Here, two
                // spellings we cannot parse count as the same only when textually equal, which the
                // arm above already settled.
                _ => false,
            },
            _ => false,
        }
    }

    // A package may resolve at more than one version. Collapsing those to one row by name is
    // right only while every version declares the same licence; where they genuinely differ, one
    // row could record only one of the two, which is how a licence change hides. So such a crate
    // gets a `name@version` row per version, and the rest keep their bare-name row.
    //
    // The closure stays platform-independent on purpose. `ATTRIBUTION.md` is one committed file
    // and CI checks it on both ubuntu and windows, so a per-platform closure would make the file
    // correct on one runner and stale on the other.
    let mut grouped: BTreeMap<String, Vec<(String, Dependency)>> = BTreeMap::new();
    for row in out {
        grouped.entry(row.1.name.clone()).or_default().push(row);
    }
    let mut out = Vec::new();
    for (name, mut rows) in grouped {
        // Shipping before development, so the stronger closure survives a collapse.
        rows.sort_by(|a, b| a.1.closure.cmp(&b.1.closure).then(a.0.cmp(&b.0)));
        // `same_licence` is an equivalence, so agreeing adjacent pairs prove the whole group agrees.
        let one_licence = rows.windows(2).all(|pair| match pair {
            [a, b] => same_licence(a.1.licence.as_deref(), b.1.licence.as_deref()),
            _ => true,
        });
        if one_licence {
            out.extend(rows.into_iter().next().map(|(_, row)| row));
            continue;
        }
        let mut seen = BTreeSet::new();
        for (version, mut row) in rows {
            if !seen.insert(version.clone()) {
                continue;
            }
            row.name = format!("{name}@{version}");
            out.push(row);
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name).then(a.closure.cmp(&b.closure)));
    Ok(out)
}

fn dependency_closure<'a>(
    graph: &BTreeMap<&'a str, &'a serde_json::Value>,
    roots: impl Iterator<Item = &'a str>,
    include_dev: bool,
) -> BTreeSet<&'a str> {
    let mut reached = BTreeSet::new();
    let mut pending: Vec<_> = roots.collect();
    while let Some(id) = pending.pop() {
        if !reached.insert(id) {
            continue;
        }
        let edges = graph
            .get(id)
            .and_then(|n| n.get("deps"))
            .and_then(|d| d.as_array());
        for edge in edges.into_iter().flatten() {
            let active = include_dev
                || edge
                    .get("dep_kinds")
                    .and_then(|k| k.as_array())
                    .is_some_and(|kinds| {
                        kinds
                            .iter()
                            .any(|k| k.get("kind").and_then(|k| k.as_str()) != Some("dev"))
                    });
            if active && let Some(next) = edge.get("pkg").and_then(|p| p.as_str()) {
                pending.push(next);
            }
        }
    }
    reached
}

/// Run the check against the repository. Returns the number of violations.
pub fn run(root: &Path) -> Result<usize, Error> {
    let policy_path = root.join("licences.toml");
    let policy_text = std::fs::read_to_string(&policy_path)
        .map_err(|e| Error::new(format!("could not read {}: {e}", policy_path.display())))?;
    let policy: Policy =
        toml::from_str(&policy_text).map_err(|e| Error::new(format!("licences.toml: {e}")))?;

    let attribution_path: PathBuf = root.join(&policy.attribution_file);
    let attribution_text = std::fs::read_to_string(&attribution_path).map_err(|e| {
        Error::new(format!(
            "could not read {}: {e}; every asset and dependency is recorded there",
            attribution_path.display(),
        ))
    })?;
    let recorded = parse_attribution(&attribution_text);

    let assets = walk_assets(root, &policy.assets_dir)?;
    let deps = dependencies()?;

    println!(
        "assets: {} file(s) under {}/, {} dependencies ({} shipping, {} development), {} shipping / {} development permitted licences",
        assets.len(),
        policy.assets_dir,
        deps.len(),
        deps.iter()
            .filter(|d| d.closure == Closure::Shipping)
            .count(),
        deps.iter()
            .filter(|d| d.closure == Closure::Development)
            .count(),
        policy.permitted.len(),
        policy.development.len(),
    );

    let violations = check(&policy, &recorded, &assets, &deps);
    if violations.is_empty() {
        println!("assets: OK");
        return Ok(0);
    }

    eprintln!("\nassets: {} violation(s)", violations.len());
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

    fn permitted() -> BTreeSet<String> {
        [
            "MIT",
            "Apache-2.0",
            "Unicode-3.0",
            "Apache-2.0 WITH LLVM-exception",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect()
    }

    fn policy() -> Policy {
        Policy {
            permitted: permitted(),
            development: permitted(),
            assets_dir: "assets".to_owned(),
            attribution_file: "ATTRIBUTION.md".to_owned(),
        }
    }

    fn dep(name: &str, licence: &str) -> Dependency {
        Dependency {
            name: name.to_owned(),
            licence: Some(licence.to_owned()),
            direct: false,
            closure: Closure::Shipping,
        }
    }

    fn satisfied(expression: &str) -> bool {
        match Expr::parse(expression) {
            Ok(expr) => expr.satisfied_by(&permitted()),
            Err(e) => unreachable!("`{expression}` must parse: {e}"),
        }
    }

    #[test]
    fn legacy_slash_is_or_only_between_recognised_licences() {
        for expression in [
            "MIT/Apache-2.0",
            "Apache-2.0/MIT",
            "Unlicense/MIT",
            "MIT / Apache-2.0",
            "GPL-3.0/MIT",
        ] {
            assert!(satisfied(expression), "{expression}");
        }
        assert!(!satisfied("MPL-2.0/EPL-2.0"));
        assert_eq!(
            Expr::parse("LicenseRef-company/path").unwrap(),
            Expr::Id("LicenseRef-company/path".to_owned())
        );
    }

    #[test]
    fn development_only_is_distinct_and_shipping_takes_precedence() {
        for normal_edge in [false, true] {
            let mut edges = vec![serde_json::json!({"pkg":"diff", "dep_kinds":[{"kind":"dev"}]})];
            if normal_edge {
                edges.push(serde_json::json!({"pkg":"diff", "dep_kinds":[{"kind":null}]}));
            }
            let metadata = serde_json::json!({
                "packages":[
                    {"id":"app", "name":"app", "dependencies":[{"name":"diff"}]},
                    {"id":"diff", "name":"diff", "license":"MPL-2.0"}
                ], "workspace_members":["app"],
                "resolve":{"nodes":[{"id":"app", "deps":edges}]}
            });
            let deps = parse_dependencies(&metadata).unwrap();
            assert_eq!(deps.len(), 1);
            assert_eq!(
                deps[0].closure,
                if normal_edge {
                    Closure::Shipping
                } else {
                    Closure::Development
                }
            );
            let mut policy = policy();
            policy.development.insert("MPL-2.0".to_owned());
            let mut recorded = Attribution::default();
            recorded
                .dependencies
                .insert("diff".to_owned(), "MPL-2.0".to_owned());
            recorded.with_reason.insert("diff".to_owned());
            recorded.development.insert("diff".to_owned());
            let violations = check(&policy, &recorded, &[], &deps);
            if normal_edge {
                assert!(violations.iter().any(|v| matches!(
                    v,
                    Violation::LicenceNotPermitted {
                        closure: Closure::Shipping,
                        ..
                    }
                )));
                assert!(
                    violations
                        .iter()
                        .any(|v| matches!(v, Violation::ClosureMismatch { .. }))
                );
            } else {
                assert!(violations.is_empty(), "{violations:?}");
            }
        }
    }

    #[test]
    fn repository_policy_has_two_lists_and_attribution_retains_scope() {
        let policy: Policy = toml::from_str(include_str!("../../licences.toml")).unwrap();
        assert!(!policy.permitted.contains("MPL-2.0"));
        assert!(policy.development.contains("MPL-2.0"));
        assert!(policy.permitted.is_subset(&policy.development));
        let recorded = parse_attribution(
            "## Dependencies\n| `diff` | MPL-2.0 | image comparisons | development |\n",
        );
        assert!(recorded.development.contains("diff"));
    }

    #[test]
    fn a_single_permitted_licence_is_satisfied() {
        assert!(satisfied("MIT"));
    }

    #[test]
    fn an_unpermitted_licence_is_not_satisfied() {
        assert!(!satisfied("GPL-3.0"));
    }

    #[test]
    fn or_lets_the_project_choose_the_permitted_side() {
        assert!(satisfied("Unlicense OR MIT"));
        assert!(satisfied("MIT OR Unlicense"));
        assert!(
            satisfied("GPL-3.0 OR MIT"),
            "a dual licence we can take the MIT half of"
        );
    }

    #[test]
    fn and_requires_every_operand() {
        assert!(satisfied("MIT AND Apache-2.0"));
        assert!(!satisfied("MIT AND GPL-3.0"), "AND leaves no choice");
    }

    #[test]
    fn and_binds_tighter_than_or() {
        // Read as `MIT OR (GPL-3.0 AND SSPL-1.0)`, which MIT satisfies. Read the other way --
        // `(MIT OR GPL-3.0) AND SSPL-1.0` -- it would fail, so this pins the precedence.
        assert!(satisfied("MIT OR GPL-3.0 AND SSPL-1.0"));
        assert!(!satisfied("GPL-3.0 AND MIT OR SSPL-1.0"));
    }

    #[test]
    fn parentheses_override_precedence() {
        assert!(!satisfied("(MIT OR GPL-3.0) AND SSPL-1.0"));
        assert!(satisfied("(MIT OR GPL-3.0) AND Apache-2.0"));
    }

    #[test]
    fn the_real_compound_expression_from_the_dependency_tree_is_handled() {
        // unicode-ident declares this. It passes only because Unicode-3.0 is permitted too.
        assert!(satisfied("(MIT OR Apache-2.0) AND Unicode-3.0"));
        let narrower: BTreeSet<String> = ["MIT".to_owned(), "Apache-2.0".to_owned()]
            .into_iter()
            .collect();
        let expr = Expr::parse("(MIT OR Apache-2.0) AND Unicode-3.0").expect("parses");
        assert!(
            !expr.satisfied_by(&narrower),
            "without Unicode-3.0 permitted the AND cannot be met",
        );
        assert_eq!(
            expr.offending(&narrower),
            vec!["Unicode-3.0"],
            "the message names the term"
        );
    }

    #[test]
    fn with_exception_is_part_of_the_identifier() {
        assert!(satisfied("Apache-2.0 WITH LLVM-exception"));
        assert!(
            !satisfied("Apache-2.0 WITH Some-other-exception"),
            "a different exception is a different licence, not the permitted one",
        );
    }

    #[test]
    fn malformed_expressions_are_errors_not_panics() {
        for text in [
            "", "(MIT", "MIT)", "MIT OR", "OR MIT", "AND", "MIT WITH", "()",
        ] {
            assert!(Expr::parse(text).is_err(), "`{text}` must be rejected");
        }
    }

    #[test]
    fn offending_names_only_the_unpermitted_terms() {
        let expr = Expr::parse("MIT AND GPL-3.0 AND SSPL-1.0").expect("parses");
        assert_eq!(expr.offending(&permitted()), vec!["GPL-3.0", "SSPL-1.0"]);
    }

    #[test]
    fn an_unrecorded_asset_is_named() {
        let found = check(
            &policy(),
            &Attribution::default(),
            &["assets/icons/bold.svg".to_owned()],
            &[],
        );
        assert_eq!(
            found,
            vec![Violation::UnrecordedAsset {
                path: "assets/icons/bold.svg".to_owned()
            }],
        );
        assert!(
            found
                .first()
                .expect("one violation")
                .to_string()
                .contains("assets/icons/bold.svg"),
            "the message must name the file",
        );
    }

    #[test]
    fn a_recorded_asset_passes_and_a_stale_record_is_reported() {
        let mut recorded = Attribution::default();
        recorded.assets.insert(
            "assets/a.svg".to_owned(),
            "drawn in code for VietCell".to_owned(),
        );
        recorded.assets.insert(
            "assets/gone.svg".to_owned(),
            "drawn for VietCell".to_owned(),
        );

        let found = check(&policy(), &recorded, &["assets/a.svg".to_owned()], &[]);
        assert_eq!(
            found,
            vec![Violation::StaleAssetRecord {
                path: "assets/gone.svg".to_owned()
            }],
            "the recorded file passes; the one that no longer exists is reported",
        );
    }

    #[test]
    fn an_asset_recorded_with_no_origin_is_reported() {
        let mut recorded = Attribution::default();
        recorded
            .assets
            .insert("assets/a.svg".to_owned(), String::new());
        let found = check(&policy(), &recorded, &["assets/a.svg".to_owned()], &[]);
        assert_eq!(
            found,
            vec![Violation::AssetWithoutOrigin {
                path: "assets/a.svg".to_owned()
            }],
            "a row with a blank origin records nothing",
        );
    }

    #[test]
    fn a_dependency_with_an_unpermitted_licence_is_named_with_its_licence() {
        let mut recorded = Attribution::default();
        recorded
            .dependencies
            .insert("copyleft-thing".to_owned(), "GPL-3.0".to_owned());

        let found = check(
            &policy(),
            &recorded,
            &[],
            &[dep("copyleft-thing", "GPL-3.0")],
        );
        assert_eq!(
            found,
            vec![Violation::LicenceNotPermitted {
                name: "copyleft-thing".to_owned(),
                licence: "GPL-3.0".to_owned(),
                offending: vec!["GPL-3.0".to_owned()],
                closure: Closure::Shipping,
            }],
            "recording it in the attribution file does not make it permitted",
        );
        let message = found.first().expect("one violation").to_string();
        for needle in ["copyleft-thing", "GPL-3.0"] {
            assert!(message.contains(needle), "{message} must name {needle}");
        }
    }

    #[test]
    fn an_unrecorded_dependency_is_named() {
        let found = check(
            &policy(),
            &Attribution::default(),
            &[],
            &[dep("quiet-crate", "MIT")],
        );
        assert_eq!(
            found,
            vec![Violation::UnrecordedDependency {
                name: "quiet-crate".to_owned(),
                licence: "MIT".to_owned(),
            }],
        );
        assert!(
            found
                .first()
                .expect("one violation")
                .to_string()
                .contains("quiet-crate"),
            "the message must name the crate",
        );
    }

    #[test]
    fn a_licence_that_changed_since_it_was_recorded_is_reported() {
        let mut recorded = Attribution::default();
        recorded
            .dependencies
            .insert("drifter".to_owned(), "MIT".to_owned());
        let found = check(
            &policy(),
            &recorded,
            &[],
            &[dep("drifter", "MIT OR Apache-2.0")],
        );
        assert_eq!(
            found,
            vec![Violation::LicenceMismatch {
                name: "drifter".to_owned(),
                recorded: "MIT".to_owned(),
                actual: "MIT OR Apache-2.0".to_owned(),
            }],
            "a relicence is still a change someone must look at",
        );
    }

    #[test]
    fn a_dependency_with_no_licence_field_is_refused() {
        let found = check(
            &policy(),
            &Attribution::default(),
            &[],
            &[Dependency {
                name: "mystery".to_owned(),
                licence: None,
                direct: false,
                closure: Closure::Shipping,
            }],
        );
        assert!(
            found.contains(&Violation::MissingLicenceField {
                name: "mystery".to_owned()
            }),
            "provenance cannot be established without a licence: {found:?}",
        );
    }

    #[test]
    fn a_direct_dependency_must_carry_a_reason() {
        let mut recorded = Attribution::default();
        recorded
            .dependencies
            .insert("toml".to_owned(), "MIT".to_owned());
        let direct = Dependency {
            name: "toml".to_owned(),
            licence: Some("MIT".to_owned()),
            direct: true,
            closure: Closure::Shipping,
        };

        let graph = std::slice::from_ref(&direct);
        assert_eq!(
            check(&policy(), &recorded, &[], graph),
            vec![Violation::DirectDependencyWithoutReason {
                name: "toml".to_owned()
            }],
        );

        recorded.with_reason.insert("toml".to_owned());
        assert_eq!(
            check(&policy(), &recorded, &[], graph),
            vec![],
            "the same graph passes once the row carries a reason",
        );
    }

    #[test]
    fn a_transitive_dependency_needs_no_reason() {
        let mut recorded = Attribution::default();
        recorded
            .dependencies
            .insert("itoa".to_owned(), "MIT".to_owned());
        assert_eq!(
            check(&policy(), &recorded, &[], &[dep("itoa", "MIT")]),
            vec![],
            "a crate that arrives as a consequence only needs listing",
        );
    }

    #[test]
    fn attribution_tables_are_parsed_from_markdown() {
        let recorded = parse_attribution(
            "\
# Attribution

## Dependencies

| Crate | Licence | Why it is here |
|---|---|---|
| `toml` | MIT OR Apache-2.0 | reads layers.toml |
| `itoa` | MIT OR Apache-2.0 | |

## Assets

| File | Origin | Licence |
|---|---|---|
| `assets/icons/bold.svg` | drawn in code for VietCell | MIT OR Apache-2.0 |

## Some other section

| Crate | Licence |
|---|---|
| `not-a-dependency` | GPL-3.0 |
",
        );

        assert_eq!(
            recorded.dependencies.len(),
            2,
            "only the dependencies table is read"
        );
        assert_eq!(
            recorded.dependencies.get("toml").map(String::as_str),
            Some("MIT OR Apache-2.0"),
            "backticks are stripped from the name and the licence is taken from column two",
        );
        assert!(recorded.with_reason.contains("toml"));
        assert!(
            !recorded.with_reason.contains("itoa"),
            "an empty reason cell does not count as a reason",
        );
        assert_eq!(recorded.assets.len(), 1);
        assert_eq!(
            recorded
                .assets
                .get("assets/icons/bold.svg")
                .map(String::as_str),
            Some("drawn in code for VietCell"),
        );
        assert!(
            !recorded.dependencies.contains_key("not-a-dependency"),
            "a table under an unrelated heading is ignored",
        );
    }

    #[test]
    fn metadata_without_the_expected_shape_is_an_error_not_a_panic() {
        for text in ["{}", r#"{"packages":[]}"#] {
            let value: serde_json::Value =
                serde_json::from_str(text).expect("the fixture is valid JSON");
            assert!(
                parse_dependencies(&value).is_err(),
                "{text} must be rejected"
            );
        }
    }

    #[test]
    fn metadata_separates_workspace_crates_from_direct_and_transitive_dependencies() {
        let value: serde_json::Value = serde_json::from_str(
            r#"{
              "packages": [
                {"id": "id-x", "name": "xtask", "license": null,
                 "dependencies": [{"name": "toml"}]},
                {"id": "id-t", "name": "toml", "license": "MIT OR Apache-2.0",
                 "dependencies": [{"name": "winnow"}]},
                {"id": "id-w", "name": "winnow", "license": "MIT", "dependencies": []},
                {"id": "id-n", "name": "nolicence", "dependencies": []}
              ],
              "workspace_members": ["id-x"],
              "resolve": {"nodes": [
                {"id":"id-x","deps":[{"pkg":"id-t","dep_kinds":[{"kind":null}]},{"pkg":"id-n","dep_kinds":[{"kind":null}]}]},
                {"id":"id-t","deps":[{"pkg":"id-w","dep_kinds":[{"kind":null}]}]}
              ]}
            }"#,
        )
        .expect("the fixture is valid JSON");

        let deps = parse_dependencies(&value).expect("the fixture has the expected shape");
        let names: Vec<&str> = deps.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(
            names,
            vec!["nolicence", "toml", "winnow"],
            "workspace crates are excluded"
        );

        let toml_dep = deps
            .iter()
            .find(|d| d.name == "toml")
            .expect("toml is present");
        assert!(
            toml_dep.direct,
            "a workspace crate lists it, so it is direct"
        );
        let winnow = deps
            .iter()
            .find(|d| d.name == "winnow")
            .expect("winnow is present");
        assert!(
            !winnow.direct,
            "nothing in the workspace lists it, so it is transitive"
        );
        let mystery = deps
            .iter()
            .find(|d| d.name == "nolicence")
            .expect("present");
        assert_eq!(
            mystery.licence, None,
            "an absent license field reads as None, not empty"
        );
    }

    #[test]
    fn no_assets_directory_is_not_a_violation() {
        let root = std::env::temp_dir().join("vietcell-assets-test-empty");
        assert_eq!(
            walk_assets(&root, "assets").ok(),
            Some(Vec::new()),
            "a repository with no assets yet passes",
        );
    }
}
