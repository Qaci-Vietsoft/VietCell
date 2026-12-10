//! The translation system. Every string a person reads goes through it.
//!
//! **The English source text is the key.** There is no separate identifier, which has two
//! consequences worth stating. A change adds English only, so translation work never blocks a
//! feature. And a missing translation falls back to the key, which means it falls back to
//! readable English rather than to `label.sheet.exists` or to nothing at all.
//!
//! Changing an English string therefore changes its key, and its translations go missing. That
//! is the honest outcome: the translated text was a translation of the *old* wording, and
//! showing it under the new wording would be wrong rather than merely stale.
//!
//! # The catalogue is an argument, not a global
//!
//! [`t!`] takes the catalogue to look in. Nothing here reads ambient state, for the same reason
//! numeric conventions travel as an argument elsewhere in VietCell: a global would make the same
//! call produce different text depending on what ran before it, and would make the interface
//! language impossible to vary between two windows.
//!
//! # The key must be a literal
//!
//! [`t!`] accepts only a string literal as its key. A computed key could not be found by the
//! source scan that builds the catalogue of translatable strings, so a string assembled at run
//! time could never be translated — and would silently ship untranslated. Refusing it at compile
//! time is the only point at which that is cheap to notice.
//!
//! This crate sits at layer 0 and depends on nothing else in VietCell. In particular
//! `vietcell-core` is layer 0 too and therefore unreachable from here; the two are siblings, not
//! a stack.

pub mod format;
pub mod locale;

pub use format::{Arguments, FormatError, Formatted};
pub use locale::{Clock, CurrencyPosition, DateOrder, Locale, LocaleError, Weekday};

use std::collections::BTreeMap;
use std::fmt;

/// A language the interface can be shown in, as a BCP-47 style tag: `en`, `vi-VN`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LanguageTag(String);

impl LanguageTag {
    /// The source language, which is also the language the keys are written in.
    pub const SOURCE: &'static str = "en";

    /// Validate a tag.
    ///
    /// # Errors
    ///
    /// [`CatalogueError::BadLanguageTag`] when the tag is empty or holds anything but ASCII
    /// letters, digits and hyphens.
    pub fn new(tag: impl Into<String>) -> Result<Self, CatalogueError> {
        let tag = tag.into();
        let shaped = !tag.is_empty()
            && tag.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            && !tag.starts_with('-')
            && !tag.ends_with('-');
        if shaped {
            Ok(Self(tag))
        } else {
            Err(CatalogueError::BadLanguageTag { found: tag })
        }
    }

    /// The tag as written.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether this is the source language, in which case every key is already its own text.
    pub fn is_source(&self) -> bool {
        self.0 == Self::SOURCE
    }
}

impl fmt::Display for LanguageTag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Why a catalogue could not be loaded, or why one of its entries is unusable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CatalogueError {
    /// The file is not the table of strings a catalogue is.
    Unreadable { reason: String },
    /// A language tag that is not a tag.
    BadLanguageTag { found: String },
    /// An entry whose key is empty. There is no English text that is nothing.
    EmptyKey,
    /// An entry whose key looks like an identifier rather than English source text. Accepting
    /// one would mean a missing translation falls back to showing that identifier.
    IdentifierKey { found: String },
}

impl fmt::Display for CatalogueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable { reason } => write!(f, "the catalogue could not be read: {reason}"),
            Self::BadLanguageTag { found } => {
                write!(f, "`{found}` is not a language tag")
            }
            Self::EmptyKey => f.write_str("a catalogue entry has an empty key"),
            Self::IdentifierKey { found } => write!(
                f,
                "`{found}` looks like an identifier, not English source text; a missing \
                 translation would then show it to the user",
            ),
        }
    }
}

impl std::error::Error for CatalogueError {}

/// The translations for one language, keyed on the English source text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Catalogue {
    language: LanguageTag,
    entries: BTreeMap<String, String>,
}

impl Catalogue {
    /// The catalogue shipped with VietCell; loading is fallible rather than panicking on a
    /// packaging defect. The source key still supplies a fallback for an untranslated string.
    pub fn vietnamese() -> Result<Self, CatalogueError> {
        Self::load("vi-VN", include_str!("../locales/vi-VN.toml"))
    }
    /// The source-language catalogue: no entries, because every key is already its own text.
    pub fn source() -> Self {
        Self {
            language: LanguageTag(LanguageTag::SOURCE.to_owned()),
            entries: BTreeMap::new(),
        }
    }

    /// An empty catalogue for a language, which every lookup falls back out of.
    ///
    /// # Errors
    ///
    /// [`CatalogueError::BadLanguageTag`] when the tag is not one.
    pub fn empty(language: impl Into<String>) -> Result<Self, CatalogueError> {
        Ok(Self {
            language: LanguageTag::new(language)?,
            entries: BTreeMap::new(),
        })
    }

    /// Load a catalogue from a table of `"English source" = "translation"` entries.
    ///
    /// An entry whose translation is empty is **dropped rather than stored**, so a lookup falls
    /// back to English instead of showing a blank label. An empty or identifier-shaped key is an
    /// error, because that is a mistake in the catalogue rather than an untranslated string.
    ///
    /// # Errors
    ///
    /// [`CatalogueError::Unreadable`] when the text is not such a table,
    /// [`CatalogueError::BadLanguageTag`], [`CatalogueError::EmptyKey`] or
    /// [`CatalogueError::IdentifierKey`].
    pub fn load(language: impl Into<String>, text: &str) -> Result<Self, CatalogueError> {
        let language = LanguageTag::new(language)?;
        let parsed: BTreeMap<String, String> =
            toml::from_str(text).map_err(|e| CatalogueError::Unreadable {
                reason: e.to_string(),
            })?;

        let mut entries = BTreeMap::new();
        for (key, translation) in parsed {
            if key.is_empty() {
                return Err(CatalogueError::EmptyKey);
            }
            if looks_like_identifier(&key) {
                return Err(CatalogueError::IdentifierKey { found: key });
            }
            // An empty translation is a missing translation, not a translation to nothing.
            if translation.trim().is_empty() {
                continue;
            }
            entries.insert(key, translation);
        }

        Ok(Self { language, entries })
    }

    /// Which language this is.
    pub fn language(&self) -> &LanguageTag {
        &self.language
    }

    /// How many strings this catalogue translates.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether it translates nothing.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Whether this catalogue has a translation for a string.
    pub fn has(&self, english: &str) -> bool {
        self.entries.contains_key(english)
    }

    /// The text to show for an English source string.
    ///
    /// Returns the translation when there is one and the English text when there is not. It never
    /// returns an empty string and never returns an identifier: an empty translation was dropped
    /// at load, and an identifier-shaped key was refused there, so the fallback is always
    /// readable English.
    pub fn translate<'a>(&'a self, english: &'a str) -> &'a str {
        match self.entries.get(english) {
            Some(translation) => translation,
            None => english,
        }
    }

    /// The text to show for a string that substitutes values.
    ///
    /// The translation is used when it can be filled in. When it names a value the English
    /// source does not define -- a translator's typo -- the English source is filled in instead
    /// and the problem is reported in the result, so the interface keeps working while the
    /// repository check still fails on it.
    pub fn translate_formatted(&self, english: &str, arguments: &Arguments) -> Formatted {
        format::fill(english, self.translate(english), arguments)
    }

    /// The placeholders a translation uses that the English source does not define.
    ///
    /// What the repository check reads. Empty means the translation is fillable; `None` means
    /// there is no translation to check.
    ///
    /// # Errors
    ///
    /// A [`FormatError`] when either template is malformed, which is itself a catalogue defect.
    pub fn undefined_placeholders(
        &self,
        english: &str,
    ) -> Result<Option<Vec<String>>, FormatError> {
        if !self.has(english) {
            return Ok(None);
        }
        let defined = format::placeholders(english)?;
        let used = format::placeholders(self.translate(english))?;
        Ok(Some(
            used.into_iter().filter(|n| !defined.contains(n)).collect(),
        ))
    }

    /// Which of `keys` this catalogue translates and which it does not.
    ///
    /// The source-language catalogue covers everything by definition: its keys are its text.
    pub fn coverage<'a>(&self, keys: &[&'a str]) -> Coverage<'a> {
        if self.language.is_source() {
            return Coverage {
                total: keys.len(),
                missing: Vec::new(),
                unused: Vec::new(),
            };
        }
        let mut missing: Vec<&'a str> = keys.iter().copied().filter(|k| !self.has(k)).collect();
        missing.sort_unstable();

        let known: std::collections::BTreeSet<&str> = keys.iter().copied().collect();
        let mut unused: Vec<String> = self
            .entries
            .keys()
            .filter(|k| !known.contains(k.as_str()))
            .cloned()
            .collect();
        unused.sort();

        Coverage {
            total: keys.len(),
            missing,
            unused,
        }
    }
}

/// What a catalogue covers, and what it does not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Coverage<'a> {
    /// How many strings were asked about.
    pub total: usize,
    /// Those with no translation, which will show English.
    pub missing: Vec<&'a str>,
    /// Entries in the catalogue for strings the sources no longer contain. Usually a string whose
    /// English wording changed, which is a key change.
    pub unused: Vec<String>,
}

impl Coverage<'_> {
    /// How many are translated.
    pub fn translated(&self) -> usize {
        self.total.saturating_sub(self.missing.len())
    }

    /// Translated out of total, as a percentage rounded down. A catalogue asked about nothing is
    /// complete rather than undefined.
    pub fn percent(&self) -> u32 {
        if self.total == 0 {
            return 100;
        }
        let translated = u64::try_from(self.translated()).unwrap_or(0);
        let total = u64::try_from(self.total).unwrap_or(1);
        u32::try_from(translated * 100 / total).unwrap_or(0)
    }

    /// Whether every string asked about is translated.
    pub fn is_complete(&self) -> bool {
        self.missing.is_empty()
    }
}

/// Whether a key looks like a programmer's identifier rather than English a person would read.
///
/// Two shapes, which are the ones that actually get written by mistake: a dotted path, and a
/// snake_case word. Both are refused because a missing translation falls back to the key, and a
/// key like `sheet.exists` would then be shown to a user.
///
/// Heuristics, deliberately narrow: English text almost always contains a space, so anything with
/// one is accepted without further question.
fn looks_like_identifier(key: &str) -> bool {
    if key.contains(char::is_whitespace) {
        return false;
    }
    let dotted = key.contains('.') && key.chars().any(char::is_alphabetic);
    let snake = key.contains('_') && !key.chars().any(char::is_uppercase);
    dotted || snake
}

/// Look up a user-facing string.
///
/// The key is the English source text and must be a literal, so the source scan that builds the
/// catalogue of translatable strings can find it.
///
/// The plain form borrows, so a label costs no allocation. The substituting form returns a
/// [`Formatted`], whose `text` is what to show and whose `rejected` is the diagnostic a report
/// wants; `Display` gives just the text.
///
/// ```
/// use vietcell_i18n::{Catalogue, t};
///
/// let catalogue = Catalogue::load(
///     "vi-VN",
///     r#"
/// "Sheet" = "Trang tính"
/// "Deleted {count} rows from {sheet}" = "Khỏi {sheet} đã xoá {count} dòng"
/// "#,
/// )
/// .expect("a catalogue");
///
/// assert_eq!(t!(catalogue, "Sheet"), "Trang tính");
/// assert_eq!(t!(catalogue, "Untranslated"), "Untranslated");
///
/// // The Vietnamese translation puts the sheet first. The code does not care.
/// let message = t!(catalogue, "Deleted {count} rows from {sheet}", count = 3, sheet = "Báo cáo");
/// assert_eq!(message.text, "Khỏi Báo cáo đã xoá 3 dòng");
/// ```
#[macro_export]
macro_rules! t {
    // A declaration stores an English key, not translated text. Registry labels and static
    // diagnostics use this arm; the consumer looks it up when presenting the declaration.
    ($english:literal) => { $english };
    ($catalogue:expr, $english:literal) => {
        $crate::Catalogue::translate(&$catalogue, $english)
    };
    ($catalogue:expr, $english:literal, $($name:ident = $value:expr),+ $(,)?) => {{
        let arguments = $crate::Arguments::new()
            $(.with(stringify!($name), $value))+;
        $crate::Catalogue::translate_formatted(&$catalogue, $english, &arguments)
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vi(entries: &str) -> Catalogue {
        match Catalogue::load("vi-VN", entries) {
            Ok(catalogue) => catalogue,
            Err(e) => unreachable!("the fixture catalogue must load: {e}"),
        }
    }

    #[test]
    fn a_translation_is_returned_when_there_is_one() {
        let catalogue = vi(r#""Sheet" = "Trang tính""#);
        assert_eq!(catalogue.translate("Sheet"), "Trang tính");
        assert_eq!(t!(catalogue, "Sheet"), "Trang tính");
    }

    #[test]
    fn a_missing_translation_returns_the_english_text() {
        let catalogue = vi(r#""Sheet" = "Trang tính""#);
        assert_eq!(
            catalogue.translate("Workbook"),
            "Workbook",
            "the key is the English source, so falling back to it shows English",
        );
        assert_eq!(t!(catalogue, "Workbook"), "Workbook");
    }

    #[test]
    fn a_lookup_never_returns_an_empty_string() {
        // An empty translation is a missing translation. Storing it would show a blank label,
        // which is worse than showing English.
        let catalogue = vi(r#"
"Save" = ""
"Open" = "   "
"Close" = "Đóng"
"#);
        assert_eq!(catalogue.translate("Save"), "Save");
        assert_eq!(catalogue.translate("Open"), "Open");
        assert_eq!(catalogue.translate("Close"), "Đóng");

        for english in ["Save", "Open", "Close", "Never catalogued"] {
            assert!(
                !catalogue.translate(english).is_empty(),
                "`{english}` produced an empty label",
            );
        }
    }

    #[test]
    fn a_lookup_never_returns_an_identifier() {
        // The only way an identifier could be shown is by being a key, and the loader refuses
        // those.
        for bad in ["sheet.exists", "label.save.title", "sheet_exists", "a_b"] {
            let text = format!("{:?} = {:?}", bad, "Trang tính");
            assert_eq!(
                Catalogue::load("vi-VN", &text),
                Err(CatalogueError::IdentifierKey {
                    found: bad.to_owned(),
                }),
                "`{bad}` must be refused as a key",
            );
        }
    }

    #[test]
    fn ordinary_english_keys_are_not_mistaken_for_identifiers() {
        // The heuristic must not refuse real source text. Anything with a space is accepted
        // outright, which covers almost all of it.
        for good in [
            "Sheet already exists",
            "OK",
            "Save",
            "Done. The file is written.",
            "Can't open that file",
            "Row 1",
            "A1",
            "100%",
            "Sheet1",
            "Undo Bold",
        ] {
            let text = format!("{:?} = {:?}", good, "dịch");
            assert!(
                Catalogue::load("vi-VN", &text).is_ok(),
                "`{good}` is English source text and must be accepted",
            );
        }
    }

    #[test]
    fn an_empty_key_is_refused() {
        assert_eq!(
            Catalogue::load("vi-VN", r#""" = "gì đó""#),
            Err(CatalogueError::EmptyKey),
            "there is no English text that is nothing",
        );
    }

    #[test]
    fn the_source_catalogue_translates_everything_to_itself() {
        let source = Catalogue::source();
        assert!(source.language().is_source());
        assert!(
            source.is_empty(),
            "it stores nothing; keys are their own text"
        );
        for english in ["Sheet", "Save", "Đà Nẵng is not English but is still a key"] {
            assert_eq!(source.translate(english), english);
        }
    }

    #[test]
    fn vietnamese_text_keeps_its_diacritics_through_the_catalogue() {
        let catalogue = vi(r#"
"Report" = "Báo cáo"
"Sheet" = "Trang tính"
"Da Nang" = "Đà Nẵng"
"#);
        assert_eq!(catalogue.translate("Report"), "Báo cáo");
        assert_eq!(catalogue.translate("Da Nang"), "Đà Nẵng");
        assert_eq!(
            catalogue.translate("Da Nang").as_bytes(),
            "Đà Nẵng".as_bytes(),
            "byte-identical, not merely equal after some normalisation",
        );
    }

    #[test]
    fn a_language_tag_is_validated() {
        for good in ["en", "vi", "vi-VN", "zh-Hans-CN", "en-US"] {
            assert!(LanguageTag::new(good).is_ok(), "`{good}`");
        }
        for bad in ["", "-", "vi-", "-VN", "vi VN", "vi_VN", "vi.VN", "ViệtNam"] {
            assert_eq!(
                LanguageTag::new(bad),
                Err(CatalogueError::BadLanguageTag {
                    found: bad.to_owned(),
                }),
                "`{bad}` is not a tag",
            );
        }
    }

    #[test]
    fn an_unreadable_catalogue_is_an_error_not_a_panic() {
        for text in [
            "not a table",
            "[section]\nkey = 1",
            r#""Sheet" = 1"#,
            r#""Sheet" = ["a"]"#,
            "\"unterminated",
        ] {
            assert!(
                matches!(
                    Catalogue::load("vi-VN", text),
                    Err(CatalogueError::Unreadable { .. })
                ),
                "`{text}` must be reported, not accepted",
            );
        }
    }

    #[test]
    fn coverage_counts_what_is_translated_and_names_what_is_not() {
        let catalogue = vi(r#"
"Save" = "Lưu"
"Open" = "Mở"
"Gone" = "Đã bỏ"
"#);
        let coverage = catalogue.coverage(&["Save", "Open", "Close", "Quit"]);

        assert_eq!(coverage.total, 4);
        assert_eq!(coverage.translated(), 2);
        assert_eq!(coverage.missing, vec!["Close", "Quit"]);
        assert_eq!(coverage.percent(), 50);
        assert!(!coverage.is_complete());
        assert_eq!(
            coverage.unused,
            vec!["Gone".to_owned()],
            "an entry for a string the sources no longer have is usually a changed wording",
        );
    }

    #[test]
    fn a_complete_catalogue_reports_a_hundred_percent() {
        let catalogue = vi(r#""Save" = "Lưu""#);
        let coverage = catalogue.coverage(&["Save"]);
        assert!(coverage.is_complete());
        assert_eq!(coverage.percent(), 100);
        assert_eq!(coverage.missing, Vec::<&str>::new());
    }

    #[test]
    fn the_source_language_covers_everything_by_definition() {
        let coverage = Catalogue::source().coverage(&["Save", "Open", "Anything at all"]);
        assert!(
            coverage.is_complete(),
            "English strings need no English translation",
        );
        assert_eq!(coverage.percent(), 100);
    }

    #[test]
    fn coverage_of_nothing_is_complete_rather_than_undefined() {
        let catalogue = vi(r#""Save" = "Lưu""#);
        let coverage = catalogue.coverage(&[]);
        assert_eq!(coverage.percent(), 100);
        assert!(coverage.is_complete());
    }

    #[test]
    fn changing_an_english_string_makes_its_translation_missing() {
        // The consequence of English being the key, which the module documents. The old entry
        // becomes unused and the new wording is untranslated -- which is right, because the
        // translation was of the old wording.
        let catalogue = vi(r#""Sheet already exists" = "Trang tính đã tồn tại""#);

        let after_rename = catalogue.coverage(&["A sheet with that name already exists"]);
        assert_eq!(
            after_rename.missing,
            vec!["A sheet with that name already exists"],
            "the new wording has no translation",
        );
        assert_eq!(
            after_rename.unused,
            vec!["Sheet already exists".to_owned()],
            "and the old one is reported so it can be re-supplied",
        );
    }

    #[test]
    fn hostile_catalogue_text_returns_an_error_or_a_usable_catalogue() {
        let long_key = "A ".repeat(40_000);
        let cases: Vec<String> = vec![
            String::new(),
            "\u{0}".to_owned(),
            "= =".to_owned(),
            r#""a" = "b" = "c""#.to_owned(),
            r#""Save" = "Lưu"
"Save" = "Ghi""#
                .to_owned(),
            format!("{:?} = {:?}", long_key, "dài"),
            format!("{:?} = {:?}", "Save", "L".repeat(1024 * 1024)),
            format!("{:?} = {:?}", "\u{fffd}", "thay thế"),
        ];
        for text in cases {
            // Returning at all is the verification. What is asserted is that a catalogue which
            // does load never produces an empty label.
            if let Ok(catalogue) = Catalogue::load("vi-VN", &text) {
                for key in ["Save", "Anything", ""] {
                    let shown = catalogue.translate(key);
                    assert_eq!(
                        shown.is_empty(),
                        key.is_empty(),
                        "only an empty key may produce empty text, and nothing asks for one",
                    );
                }
            }
        }
    }
}
