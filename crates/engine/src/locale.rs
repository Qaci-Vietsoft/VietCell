//! Which locale is active, and why it is that one rather than the one that was asked for.
//!
//! Three sources in order: what the user set, what the operating system reports, and the
//! documented default. The order matters less than the reporting. A locale VietCell has no
//! definition for is not quietly replaced: the substitution is carried alongside the locale, so
//! the interface can say it and an automation client can read it. A product that silently
//! showed American number conventions to someone whose system asked for Czech would look like
//! it supported Czech, and the only symptom would be numbers that are subtly wrong.

use vietcell_i18n::{Catalogue, Locale, LocaleError, t};

/// The locale tags VietCell has definitions for.
pub const AVAILABLE: [&str; 2] = ["vi-VN", "en-US"];

/// The documented default.
///
/// Vietnamese rather than English. VietCell is a Vietnamese-first product, and the failure this
/// default guards against is a Vietnamese user getting American conventions: `1,234.5` read as
/// a Vietnamese number is one and a bit, not one thousand two hundred. The reverse mistake is
/// visible immediately; this one is not.
pub const DEFAULT: &str = "vi-VN";

/// Where the active locale came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The user chose it.
    Explicit,
    /// The operating system reported it.
    System,
    /// Nothing usable was asked for, so the documented default is active.
    Default,
}

/// A locale that was asked for and could not be supplied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Substitution {
    pub requested: String,
    pub used: String,
}

/// The active locale, with the substitution if there was one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    pub locale: Locale,
    pub source: Source,
    /// `Some` when something was asked for that VietCell has no definition for. Carried rather
    /// than logged, so every surface can report it rather than the one that happened to notice.
    pub substituted: Option<Substitution>,
}

impl Selection {
    /// What to tell the user, if anything happened worth telling them.
    ///
    /// Names both locales. "Using vi-VN" alone would read as a choice; naming what was asked
    /// for is what makes it read as a substitution.
    pub fn notice(&self, catalogue: &Catalogue) -> Option<String> {
        let substitution = self.substituted.as_ref()?;
        Some(
            t!(
                catalogue,
                "There is no definition for {requested}, so {used} is in use",
                requested = substitution.requested.as_str(),
                used = substitution.used.as_str(),
            )
            .text,
        )
    }

    /// The tag of the active locale.
    pub fn tag(&self) -> &str {
        self.locale.language().as_str()
    }
}

/// The definition for a tag, if VietCell ships one.
///
/// An exact tag wins; otherwise the language subtag decides, so `vi`, `vi-VN` and a system that
/// reports `vi_VN.UTF-8` all reach the same definition. A region VietCell does not ship is not
/// an error by itself: Vietnamese is Vietnamese.
pub fn definition(tag: &str) -> Option<Result<Locale, LocaleError>> {
    let wanted = tag.trim();
    if wanted.is_empty() {
        return None;
    }
    let exact = AVAILABLE
        .into_iter()
        .find(|available| available.eq_ignore_ascii_case(wanted));
    let chosen = exact.or_else(|| {
        let language = language_subtag(wanted);
        AVAILABLE
            .into_iter()
            .find(|available| language_subtag(available).eq_ignore_ascii_case(&language))
    })?;
    Some(match chosen {
        "vi-VN" => Locale::vietnamese(),
        "en-US" => Locale::english(),
        // `AVAILABLE` and this match are the same list; the test below compares them.
        _ => return None,
    })
}

/// The part before the first `-` or `_`.
fn language_subtag(tag: &str) -> String {
    tag.split(['-', '_'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
}

/// Choose a locale, reporting any substitution.
///
/// # Errors
///
/// [`LocaleError`] only when a shipped definition itself fails to load, which is a packaging
/// defect rather than anything the caller did.
pub fn select(explicit: Option<&str>, system: Option<&str>) -> Result<Selection, LocaleError> {
    // What the user set beats what the machine says. Someone working in Vietnamese on a
    // borrowed laptop set up in English meant it.
    for (asked, source) in [(explicit, Source::Explicit), (system, Source::System)] {
        let Some(asked) = asked.map(str::trim).filter(|tag| !tag.is_empty()) else {
            continue;
        };
        match definition(asked) {
            Some(locale) => {
                return Ok(Selection {
                    locale: locale?,
                    source,
                    substituted: None,
                });
            }
            None => {
                return Ok(Selection {
                    locale: fallback()?,
                    source: Source::Default,
                    substituted: Some(Substitution {
                        requested: asked.to_owned(),
                        used: DEFAULT.to_owned(),
                    }),
                });
            }
        }
    }
    Ok(Selection {
        locale: fallback()?,
        source: Source::Default,
        substituted: None,
    })
}

fn fallback() -> Result<Locale, LocaleError> {
    match definition(DEFAULT) {
        Some(locale) => locale,
        // Unreachable while `DEFAULT` is in `AVAILABLE`, which a test below requires; returning
        // the error rather than panicking keeps that true without an assertion in the product.
        None => Err(LocaleError::MissingConvention {
            name: "the documented default locale",
        }),
    }
}

/// What the operating system says, as far as this workspace can ask it.
///
/// Reads the POSIX environment variables. Windows keeps its regional setting in the registry
/// and exposes it through a platform call, which this workspace cannot make: `unsafe` is
/// forbidden workspace-wide and the obvious crates for it wrap that call. So on Windows this
/// usually reports nothing and the documented default applies -- which, for a Vietnamese
/// product with a Vietnamese default, is the right answer rather than a wrong one. A Windows
/// user whose system is not Vietnamese sets the locale explicitly, and that is recorded in
/// `docs/localization.md` rather than left for someone to discover.
pub fn system_tag() -> Option<String> {
    for name in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        let Ok(value) = std::env::var(name) else {
            continue;
        };
        let cleaned = clean_posix_tag(&value);
        if !cleaned.is_empty() && cleaned != "C" && cleaned != "POSIX" {
            return Some(cleaned);
        }
    }
    None
}

/// `vi_VN.UTF-8@foo` is the tag `vi-VN`.
fn clean_posix_tag(value: &str) -> String {
    value
        .split(['.', '@'])
        .next()
        .unwrap_or_default()
        .replace('_', "-")
        .trim()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalogue() -> Catalogue {
        Catalogue::vietnamese().unwrap_or_else(|_| Catalogue::source())
    }

    /// Task 1.4's clause: an unknown system locale activates the default and the report names
    /// both the requested and the used locale.
    #[test]
    fn an_unknown_system_locale_activates_the_default_and_the_report_names_both() {
        let selection = select(None, Some("cs-CZ")).expect("the default loads");
        assert_eq!(selection.tag(), DEFAULT);
        assert_eq!(selection.source, Source::Default);
        assert_eq!(
            selection.substituted,
            Some(Substitution {
                requested: "cs-CZ".to_owned(),
                used: DEFAULT.to_owned(),
            }),
        );

        let notice = selection
            .notice(&catalogue())
            .expect("a substitution has something to say");
        assert!(
            notice.contains("cs-CZ"),
            "the notice must name what was asked for, or it reads as a choice: {notice}",
        );
        assert!(
            notice.contains(DEFAULT),
            "and what is being used instead: {notice}",
        );
    }

    #[test]
    fn a_locale_that_is_supplied_is_used_with_nothing_to_report() {
        for (asked, expected) in [("vi-VN", "vi-VN"), ("en-US", "en-US")] {
            let selection = select(Some(asked), None).expect("loads");
            assert_eq!(selection.tag(), expected);
            assert_eq!(selection.source, Source::Explicit);
            assert_eq!(selection.substituted, None);
            assert_eq!(
                selection.notice(&catalogue()),
                None,
                "nothing was substituted, so there is nothing to tell anyone",
            );
        }
    }

    #[test]
    fn what_the_user_set_beats_what_the_machine_says() {
        let selection = select(Some("vi-VN"), Some("en-US")).expect("loads");
        assert_eq!(
            selection.tag(),
            "vi-VN",
            "someone working in Vietnamese on a laptop set up in English meant it",
        );
        assert_eq!(selection.source, Source::Explicit);
    }

    #[test]
    fn the_system_locale_is_used_when_the_user_set_nothing() {
        let selection = select(None, Some("en-US")).expect("loads");
        assert_eq!(selection.tag(), "en-US");
        assert_eq!(selection.source, Source::System);
        assert_eq!(selection.substituted, None);
    }

    #[test]
    fn nothing_asked_for_at_all_is_the_default_and_is_not_a_substitution() {
        let selection = select(None, None).expect("loads");
        assert_eq!(selection.tag(), DEFAULT);
        assert_eq!(selection.source, Source::Default);
        assert_eq!(
            selection.substituted, None,
            "nobody asked for anything, so nothing was substituted: a notice here would be \
             telling the user off for a choice they did not make",
        );
    }

    #[test]
    fn a_region_we_do_not_ship_still_reaches_its_language() {
        for asked in ["vi", "vi-Hani-VN", "vi_VN", "VI-vn"] {
            let selection = select(Some(asked), None).expect("loads");
            assert_eq!(
                selection.tag(),
                "vi-VN",
                "{asked} is Vietnamese, and Vietnamese is Vietnamese",
            );
            assert_eq!(selection.substituted, None, "{asked}");
        }
        let selection = select(Some("en-GB"), None).expect("loads");
        assert_eq!(selection.tag(), "en-US", "en-GB is English");
    }

    #[test]
    fn an_explicit_locale_we_do_not_ship_is_substituted_and_said_so() {
        let selection = select(Some("cs-CZ"), Some("vi-VN")).expect("loads");
        assert_eq!(
            selection.tag(),
            DEFAULT,
            "an explicit choice that cannot be honoured falls to the default rather than \
             quietly to the system locale, which the user did not choose either",
        );
        assert!(selection.substituted.is_some());
    }

    #[test]
    fn the_available_list_and_the_definitions_are_the_same_list() {
        for tag in AVAILABLE {
            assert!(
                definition(tag).is_some(),
                "`{tag}` is advertised as available and has no definition",
            );
        }
        assert!(
            AVAILABLE.contains(&DEFAULT),
            "the documented default is not one of the locales we ship",
        );
        assert_eq!(definition("cs-CZ"), None);
        assert_eq!(definition(""), None, "an empty tag is not a locale");
        assert_eq!(definition("   "), None);
    }

    #[test]
    fn a_posix_environment_value_is_read_as_a_tag() {
        assert_eq!(clean_posix_tag("vi_VN.UTF-8"), "vi-VN");
        assert_eq!(clean_posix_tag("en_US.UTF-8@euro"), "en-US");
        assert_eq!(clean_posix_tag("vi-VN"), "vi-VN");
        assert_eq!(clean_posix_tag("C"), "C");
        assert_eq!(clean_posix_tag(""), "");
    }

    #[test]
    fn the_posix_c_locale_is_not_a_regional_setting() {
        // `C` and `POSIX` mean "do not localise", which is not a request for American
        // conventions and must not be reported as an unsupported locale either.
        for value in ["C", "POSIX"] {
            assert_eq!(
                definition(value),
                None,
                "{value} is not a locale definition",
            );
        }
    }
}
