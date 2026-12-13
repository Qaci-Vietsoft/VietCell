//! Explicit, non-recorded recovery commands shared by the desktop, CLI and automation.
use super::*;
use crate::io::autosave::{self, Checkpoint, snapshot};
use std::sync::Arc;
use vietcell_i18n::t;
use vietcell_model::Workbook;

fn failed(error: impl std::fmt::Display) -> Outcome {
    Outcome::failed_with(
        t!("Recovery operation failed: {detail}"),
        [("detail", error.to_string())],
    )
}
fn unavailable() -> Outcome {
    Outcome::Unsupported {
        what: t!("Recovery storage is not configured for this session"),
    }
}
pub(crate) fn clear(w: &mut dyn Workspace) -> std::io::Result<()> {
    let Some(checkpoint) = w.recovery_checkpoint() else {
        return Ok(());
    };
    let Some(store) = w.recovery_store() else {
        return Ok(());
    };
    store.remove(&checkpoint.info.id)?;
    w.command_set_recovery_checkpoint(None)
        .map_err(std::io::Error::other)
}
fn capture(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let Some(store) = w.recovery_store() else {
        return unavailable();
    };
    if !w.state().modified {
        return match clear(w) {
            Ok(()) => Outcome::Done,
            Err(e) => failed(e),
        };
    }
    if w.history_group_depth() > 0 {
        return Outcome::failed(t!(
            "Finish or roll back the undo group before recording recovery"
        ));
    }
    let Some(content) = w.content_snapshot() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    if let Some(last) = w.recovery_checkpoint() {
        if store.has_record(&last.info.id)
            && (Arc::ptr_eq(&last.content, &content) || last.content.same_content(content.as_ref()))
        {
            return Outcome::Done;
        }
        let force = p.logical("force").is_ok_and(|v| v.value());
        if !force && store.now().saturating_sub(last.info.recorded_at) < autosave::INTERVAL_SECONDS
        {
            return Outcome::Done;
        }
    }
    let Some(book) = content.as_any().downcast_ref::<Workbook>() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(selection) = w.selection() else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(id) = w.document_id() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let source = w
        .file()
        .and_then(|f| f.source_path.as_ref().or(f.path.as_ref()));
    let title = source
        .and_then(|p| p.file_name())
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| t!("Unsaved workbook").to_owned());
    let source = source.map(|p| p.display().to_string()).unwrap_or_default();
    let key = w
        .recovery_checkpoint()
        .map(|c| c.info.id.clone())
        .unwrap_or_else(|| store.key(id.0));
    let info = store.info(
        key,
        title,
        source,
        selection,
        w.locale()
            .map(|l| l.tag().to_owned())
            .unwrap_or_else(|| "vi-VN".to_owned()),
    );
    let bytes = match snapshot::encode(book, w.date_system().unwrap_or_default(), selection) {
        Ok(bytes) => bytes,
        Err(e) => return failed(e),
    };
    if let Err(e) = store.prune().and_then(|_| store.write(&info, &bytes)) {
        return failed(e);
    }
    if let Err(e) = w.command_set_recovery_checkpoint(Some(Checkpoint { info, content })) {
        return failed(e);
    }
    Outcome::DoneWithContext {
        message: t!("A recovery copy was recorded without changing the workbook file"),
        arguments: Vec::new(),
        warnings: Vec::new(),
    }
}
fn list(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    let Some(store) = w.recovery_store() else {
        return unavailable();
    };
    if let Err(e) = store.prune() {
        return failed(e);
    }
    let listing = match store.list() {
        Ok(listing) => listing,
        Err(e) => return failed(e),
    };
    // JSON is returned as data; no client needs to parse translated display text or raw paths.
    let items: Vec<_> = listing.records.iter().map(|r| serde_json::json!({
        "id":r.id, "title":r.title, "source":r.source, "recorded_at":r.recorded_at,
        "expires_at":r.expires_at, "sheet":r.sheet, "cell":r.cell.to_a1(), "locale":r.locale,
    })).collect();
    let text = match serde_json::to_string(&items) {
        Ok(text) => text,
        Err(e) => return failed(e),
    };
    let warnings = listing
        .problems
        .into_iter()
        .map(|p| {
            outcome::Warning::about(
                t!("A recovery record could not be read; it was retained"),
                p,
            )
        })
        .collect();
    Outcome::done_with_text(text, warnings)
}
fn restore(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let Some(store) = w.recovery_store() else {
        return unavailable();
    };
    if w.history_group_depth() > 0 {
        return Outcome::failed(t!(
            "Finish or roll back the undo group before restoring recovery"
        ));
    }
    let requested = match p.text("id") {
        Ok(v) => v.value(),
        Err(e) => return failed(e),
    };
    let (old_info, bytes) = match store.read(requested) {
        Ok(record) => record,
        Err(e) => return failed(e),
    };
    let (book, system, selection) = match snapshot::decode(&bytes) {
        Ok(data) => data,
        Err(e) => return failed(e),
    };
    let content: Arc<dyn crate::session::content::Content> = Arc::new(book);
    let id = match w.command_open_document(content.clone(), selection.clone(), system) {
        Ok(id) => id,
        Err(e) => return failed(e),
    };
    let mut info = store.info(
        store.key(id.0),
        old_info.title,
        old_info.source,
        &selection,
        old_info.locale,
    );
    // Keep the actual last-record time rather than pretending restore recorded newer edits.
    info.recorded_at = old_info.recorded_at;
    if let Err(e) = store.write(&info, &bytes) {
        return failed(e);
    }
    if let Err(e) = w
        .command_mark_recovered()
        .and_then(|_| w.command_set_recovery_checkpoint(Some(Checkpoint { info, content })))
    {
        return failed(e);
    }
    let mut warnings = vec![outcome::Warning::plain(t!(
        "Recovered unsaved changes into a new workbook. Save a copy; the original file was not changed."
    ))];
    if let Err(e) = store.remove(requested) {
        warnings.push(outcome::Warning::about(
            t!("The older recovery copy could not be removed and was retained"),
            e.to_string(),
        ));
    }
    Outcome::done_with(warnings)
}
fn defer(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let Some(store) = w.recovery_store() else {
        return unavailable();
    };
    let requested = match p.text("id") {
        Ok(v) => v.value(),
        Err(e) => return failed(e),
    };
    match store.defer(requested) {
        Ok(()) => Outcome::DoneWithContext {
            message: t!("The recovery copy was kept for another seven days"),
            arguments: Vec::new(),
            warnings: Vec::new(),
        },
        Err(e) => failed(e),
    }
}
const FORCE: &[ParamSpec] = &[ParamSpec::optional(
    "force",
    ParamKind::Logical,
    t!("Record changed content before the periodic interval is due"),
    "true",
)];
const ID: &[ParamSpec] = &[ParamSpec::required(
    "id",
    ParamKind::Text,
    t!("Recovery copy identifier"),
)];
pub(crate) fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    type Entry = (
        &'static str,
        &'static str,
        &'static [ParamSpec],
        spec::RunFn,
        spec::EnablementFn,
    );
    let entries: [Entry; 4] = [
        (
            "file.recoveryRecord",
            t!("Record recovery copy"),
            FORCE,
            capture,
            spec::needs_document,
        ),
        (
            "file.recoveryList",
            t!("Recover unsaved work"),
            &[],
            list,
            spec::always,
        ),
        (
            "file.recoveryRestore",
            t!("Restore recovery copy"),
            ID,
            restore,
            spec::always,
        ),
        (
            "file.recoveryDefer",
            t!("Keep recovery copy for later"),
            ID,
            defer,
            spec::always,
        ),
    ];
    for (id, label, params, run, enabled) in entries {
        registry.register(CommandSpec {
            id: CommandId::new(id).map_err(|e| RegistryError::InvalidAlias {
                reason: e.to_string(),
            })?,
            label,
            description: label,
            menu: None,
            shortcut: None,
            params,
            enabled,
            undo: Undo::ViewOnly,
            recording: Recording::Excluded,
            run,
        })?;
    }
    Ok(())
}
