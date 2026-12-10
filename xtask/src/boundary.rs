//! `command_` methods declared by Workspace are the engine's document mutation capabilities. Every use or
//! reference outside a command module fails, including qualified calls and function aliases.
//! Privacy of Session/Document state enforces the other half at compilation.

use std::{fmt, path::Path};

#[derive(Debug)]
pub struct Error(String);
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn is_command_module(path: &str) -> bool {
    let path = path.replace('\\', "/");
    path.ends_with("/cmd.rs") || path.split('/').any(|segment| segment == "cmd")
}

pub fn violations(path: &str, source: &str) -> Vec<String> {
    if is_command_module(path) {
        return Vec::new();
    }
    let declared: std::collections::BTreeSet<String> =
        crate::i18n::mutation_identifiers(include_str!("../../crates/engine/src/cmd/spec.rs"))
            .into_iter()
            .map(|(_, name)| name)
            .collect();
    crate::i18n::mutation_identifiers(source)
        .into_iter()
        .filter(|(_, name)| declared.contains(name))
        .map(|(line, name)| {
            format!(
                "{path}:{line} uses `{name}` outside cmd/; execute a registered command instead"
            )
        })
        .collect()
}

pub fn run(root: &Path) -> Result<usize, Error> {
    let mut stack = vec![root.to_path_buf()];
    let mut checked = 0;
    let mut count = 0;
    while let Some(directory) = stack.pop() {
        for entry in std::fs::read_dir(directory).map_err(|e| Error(e.to_string()))? {
            let entry = entry.map_err(|e| Error(e.to_string()))?;
            let path = entry.path();
            if entry
                .file_type()
                .map_err(|e| Error(e.to_string()))?
                .is_symlink()
            {
                continue;
            }
            if path.is_dir() {
                if !matches!(
                    entry.file_name().to_str(),
                    Some("target" | ".git" | "plan" | "node_modules" | "tests" | ".playwright-mcp")
                ) {
                    stack.push(path);
                }
            } else if path.extension().is_some_and(|e| e == "rs") {
                let relative = path
                    .strip_prefix(root)
                    .map_err(|e| Error(e.to_string()))?
                    .to_string_lossy()
                    .replace('\\', "/");
                let source = std::fs::read_to_string(&path).map_err(|e| Error(e.to_string()))?;
                checked += 1;
                for violation in violations(&relative, &source) {
                    eprintln!("{violation}");
                    count += 1;
                }
            }
        }
    }
    println!("boundary: {checked} source file(s), {count} violation(s)");
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_ui_mutation_is_named_but_comments_strings_and_test_items_are_not_calls() {
        let found = violations(
            "crates/ui/src/panel.rs",
            "fn apply(w: &mut dyn Workspace) {\n w.command_content_mut();\n}",
        );
        assert_eq!(found.len(), 1);
        assert!(found[0].contains("panel.rs:2"));
        assert!(found[0].contains("command_content_mut"));
        assert!(
            violations(
                "crates/ui/src/panel.rs",
                r##"
            // w.command_content_mut();
            const HELP: &str = r#"Workspace::command_content_mut"#;
            #[cfg(test)] mod tests { fn fixture() { w.command_content_mut(); } }
        "##
            )
            .is_empty()
        );
    }
    #[test]
    fn qualifications_aliases_and_raw_identifiers_cannot_bypass_the_boundary() {
        for source in [
            "Workspace::command_content_mut(w)",
            "let mutate = Workspace::command_content_mut;",
            "w.r#command_content_mut()",
        ] {
            assert_eq!(violations("crates/ui/src/panel.rs", source).len(), 1);
            assert!(violations("crates/model/src/cmd/edit.rs", source).is_empty());
        }
        assert!(
            !violations("crates/ui/src/commands/panel.rs", "w.command_content_mut()").is_empty(),
            "commands is not the registered cmd module"
        );
    }
}
