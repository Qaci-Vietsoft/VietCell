//! That the status area reports an outcome honestly, including the ones that are not success.

use crate::support::{harness, type_and_commit};
use egui_kittest::Harness;
use vietcell_engine::cmd::{CommandOutcome, Outcome};
use vietcell_i18n::Catalogue;

/// The wording a completed command gets. Nothing that did not complete may read as this.
const SUCCESS: &str = "Đã hoàn tất";

fn catalogue() -> Catalogue {
    match Catalogue::vietnamese() {
        Ok(catalogue) => catalogue,
        Err(e) => unreachable!("the Vietnamese catalogue must load: {e}"),
    }
}

/// Every piece of text the status area draws for one outcome.
fn status_text(outcome: Outcome) -> String {
    let reported = CommandOutcome {
        outcome,
        ui_request: None,
        defaults: Vec::new(),
        alias: None,
        diagnostic: None,
    };
    let catalogue = catalogue();
    let mut installed = false;
    let mut harness = Harness::new_ui_state(
        move |ui, _: &mut ()| {
            // The interface font carries Vietnamese; egui's bundled fonts are off, so without
            // this the first frame panics on a vowel with a tone mark.
            if !installed {
                vietcell_ui::fonts::install(ui.ctx());
                installed = true;
            }
            vietcell_ui::shell::status::draw(ui, Some(&reported), false, &catalogue);
        },
        (),
    );
    harness.run();
    // Read the drawn text itself. A label's text is what a person sees here, and the status area
    // is prose rather than a control, so there is no widget name to ask for.
    let mut found = Vec::new();
    for clipped in &harness.output().shapes {
        collect_text(&clipped.shape, &mut found);
    }
    found.join(" | ")
}

/// Every string in a shape tree, including nested ones.
fn collect_text(shape: &egui::Shape, out: &mut Vec<String>) {
    match shape {
        egui::Shape::Text(text) => out.push(text.galley.text().to_owned()),
        egui::Shape::Vec(shapes) => {
            for shape in shapes {
                collect_text(shape, out);
            }
        }
        _ => {}
    }
}

#[test]
fn a_partial_outcome_says_what_was_not_done_and_does_not_read_as_success() {
    let text = status_text(Outcome::Partial {
        done: "12 ô".to_owned(),
        not_done: "3 ô bị khoá".to_owned(),
        warnings: Vec::new(),
    });
    assert!(
        text.contains("12 ô") && text.contains("3 ô bị khoá"),
        "a partial outcome must say which part was done and which was not: {text:?}",
    );
    assert!(
        !text.contains(SUCCESS),
        "a partial outcome is rendered with the wording a completed command gets: {text:?}",
    );
}

#[test]
fn an_unsupported_outcome_says_so_and_does_not_read_as_success() {
    let text = status_text(Outcome::Unsupported {
        what: "cutting formula cells",
    });
    assert!(
        text.contains("Chưa hỗ trợ"),
        "an unsupported outcome must say it is not supported: {text:?}",
    );
    assert!(
        text.contains("công thức"),
        "and must say what is not supported, translated: {text:?}",
    );
    assert!(
        !text.contains(SUCCESS),
        "an unsupported outcome is rendered with the success wording: {text:?}",
    );
}

#[test]
fn a_completed_command_is_the_only_thing_that_reads_as_success() {
    let done = status_text(Outcome::Done);
    assert!(
        done.contains(SUCCESS),
        "a completed command must say so, or the comparisons above mean nothing: {done:?}",
    );
}

#[test]
fn a_failure_draws_a_warning_mark_that_no_other_outcome_draws() {
    let failed = status_text(Outcome::failed("Không thể thực hiện"));
    assert!(
        failed.starts_with("! | ") && failed.contains("Không thể thực hiện"),
        "a failure must draw a warning mark ahead of its text, as its own label, so it is not \
         missed in a shared status line: {failed:?}",
    );

    for (name, outcome) in [
        ("Done", Outcome::Done),
        (
            "Partial",
            Outcome::Partial {
                done: "1".to_owned(),
                not_done: "2".to_owned(),
                warnings: Vec::new(),
            },
        ),
        (
            "Unsupported",
            Outcome::Unsupported {
                what: "test",
            },
        ),
    ] {
        let text = status_text(outcome);
        assert!(
            !text.starts_with("! | "),
            "{name} is not a failure and must not draw the failure mark: {text:?}",
        );
    }
}

#[test]
fn an_invalid_formula_reaches_the_status_area_from_a_real_command() {
    let mut harness = harness();
    type_and_commit(&mut harness, "=SUM(");
    let outcome = match harness.state().last_outcome() {
        Some(outcome) => outcome.outcome.clone(),
        None => unreachable!("the shell records the outcome of what it executed"),
    };
    assert!(
        matches!(outcome, Outcome::Failed { .. }),
        "an invalid formula must report failure: {outcome:?}",
    );
}
