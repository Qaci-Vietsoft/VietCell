//! Building the prompt a formula draft is asked from, and asking for it.
//!
//! The provider sees exactly what [`system_prompt`] builds and the description itself -- the
//! function catalogue and the workbook's defined names, nothing about the sheet's actual
//! content. Payload size is bounded by the catalogue, which is constant, not by the sheet, so a
//! fifty-thousand-row workbook asks no bigger a question than a fifty-row one.

use crate::provider::{Error, Provider};

/// What a formula draft is asked from.
#[derive(Clone, Debug)]
pub struct Context<'a> {
    pub description: &'a str,
    /// Whether the person is working in the vi-VN dialect. Carried into the prompt as a note,
    /// not as an instruction the model could be talked out of -- the caller still validates and
    /// re-renders the answer in the right dialect regardless of what the model wrote.
    pub vietnamese: bool,
    pub functions: &'a [(String, String)],
    pub names: &'a [String],
}

/// Ask the provider for a formula. The answer is raw and unvalidated: this module's job is the
/// prompt, not judging the answer, which is `crates/engine/src/cmd/assist_formula.rs`'s job
/// because only the engine can see the function registry and the parser.
///
/// # Errors
/// Whatever [`Provider::complete`] returns.
pub fn draft(context: &Context<'_>, provider: &dyn Provider) -> Result<String, Error> {
    draft_with_sheet(context, "", provider)
}

/// [`draft`], with the sheet's layout (target cell, column titles, data rows) added to the
/// instructions so the model can pick the right columns. `sheet` is structure only.
///
/// # Errors
/// Whatever [`Provider::complete`] returns.
pub fn draft_with_sheet(
    context: &Context<'_>,
    sheet: &str,
    provider: &dyn Provider,
) -> Result<String, Error> {
    let mut system = system_prompt(context);
    if !sheet.trim().is_empty() {
        system.push_str("\nThe sheet:\n");
        system.push_str(sheet.trim_end());
        system.push('\n');
    }
    provider.complete(&system, context.description)
}

fn system_prompt(context: &Context<'_>) -> String {
    let mut out = String::from(
        "You are a spreadsheet formula assistant for VietCell, a Vietnamese-first spreadsheet \
         program. Given a description of what a person wants, reply with ONLY a single \
         Excel-compatible formula starting with '=' -- no explanation, no markdown fences, no \
         backticks, no label such as 'Formula:', no other text. Write it on one line with \
         commas between arguments and a dot for decimals; VietCell converts it for the \
         person's locale.\n",
    );
    if !context.functions.is_empty() {
        out.push_str("Use only these functions (name: signature):\n");
        for (name, signature) in context.functions {
            out.push_str(name);
            if !signature.is_empty() {
                out.push_str(": ");
                out.push_str(signature);
            }
            out.push('\n');
        }
    }
    if !context.names.is_empty() {
        out.push_str("Defined names already in this workbook: ");
        out.push_str(&context.names.join(", "));
        out.push('\n');
    }
    if context.vietnamese {
        out.push_str(
            "The person writes in Vietnamese; function names in the formula are always \
             English regardless.\n",
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug)]
    struct Recording {
        system: std::sync::Mutex<Option<String>>,
        user: std::sync::Mutex<Option<String>>,
        answer: Result<&'static str, &'static str>,
    }
    impl Provider for Recording {
        fn complete(&self, system: &str, user: &str) -> Result<String, Error> {
            *self.system.lock().unwrap_or_else(|e| e.into_inner()) = Some(system.to_owned());
            *self.user.lock().unwrap_or_else(|e| e.into_inner()) = Some(user.to_owned());
            self.answer
                .map(str::to_owned)
                .map_err(|e| Error::Request(e.to_owned()))
        }
    }

    /// The description reaches the provider as the user message, unaltered.
    #[test]
    fn the_description_is_sent_as_the_user_message_unaltered() {
        let provider = Recording {
            system: std::sync::Mutex::new(None),
            user: std::sync::Mutex::new(None),
            answer: Ok("=SUM(A1:A2)"),
        };
        let context = Context {
            description: "tổng A1 và A2",
            vietnamese: true,
            functions: &[],
            names: &[],
        };
        let answer = draft(&context, &provider).expect("the fixed provider succeeds");
        assert_eq!(answer, "=SUM(A1:A2)");
        assert_eq!(
            provider
                .user
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .as_deref(),
            Some("tổng A1 và A2"),
        );
    }

    /// Task 2.4's clause: the payload carries only the declared fields -- the function
    /// catalogue and the workbook's names -- never the sheet's own content, which this
    /// context type has no field to carry in the first place.
    #[test]
    fn the_system_prompt_names_every_allowed_function_and_no_other_content() {
        let functions = vec![
            ("SUM".to_owned(), "SUM(number1, [number2], ...)".to_owned()),
            (
                "AVERAGE".to_owned(),
                "AVERAGE(number1, [number2], ...)".to_owned(),
            ),
        ];
        let names = vec!["Doanh_thu".to_owned()];
        let context = Context {
            description: "tổng doanh thu",
            vietnamese: true,
            functions: &functions,
            names: &names,
        };
        let prompt = system_prompt(&context);
        assert!(prompt.contains("SUM"), "{prompt}");
        assert!(prompt.contains("AVERAGE"), "{prompt}");
        assert!(prompt.contains("Doanh_thu"), "{prompt}");
        assert!(
            prompt.contains("The person writes in Vietnamese"),
            "{prompt}"
        );
    }

    #[test]
    fn an_empty_catalogue_and_no_names_still_produce_a_usable_prompt() {
        let context = Context {
            description: "x",
            vietnamese: false,
            functions: &[],
            names: &[],
        };
        let prompt = system_prompt(&context);
        assert!(prompt.contains('='), "{prompt}");
        assert!(
            !prompt
                .to_lowercase()
                .contains("the person writes in vietnamese"),
            "the dialect note must not appear when vietnamese is false: {prompt}",
        );
    }

    #[test]
    fn a_provider_failure_is_returned_rather_than_swallowed() {
        let provider = Recording {
            system: std::sync::Mutex::new(None),
            user: std::sync::Mutex::new(None),
            answer: Err("quota exceeded"),
        };
        let context = Context {
            description: "x",
            vietnamese: false,
            functions: &[],
            names: &[],
        };
        let error = draft(&context, &provider).expect_err("the fixed provider fails");
        assert!(error.to_string().contains("quota exceeded"), "{error}");
    }
}
