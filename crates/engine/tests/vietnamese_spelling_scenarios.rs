#![cfg(test)]
//! Independent QA scenario tests for `fix-vietnamese-spelling-syllables` (RT-EDIT-27).
//!
//! Written from the approved proposal and the `localization/text-services` delta spec only,
//! before implementation. Requirement under test: "Vietnamese spelling checks syllable
//! structure". Every check drives `review.spelling` through `Session::execute` and reads the
//! formatted Vietnamese outcome text, which has one of two shapes:
//!
//! - `Không tìm thấy lỗi chính tả` -- nothing reported;
//! - `Lỗi chính tả (N): A1: word (gợi ý 1, gợi ý 2); A2: word; ...` -- N reported words.
//!
//! Any other text fails the test, so a changed or failed report can never read as "no issue".
//! The implementer must not alter, ignore or disable these tests.

use vietcell_core::addr::{CellAddr, RangeAddr};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;

// ---------------------------------------------------------------------------------------------
// Harness
// ---------------------------------------------------------------------------------------------

/// Language value for the Vietnamese-only check; leaving `language` out is the combined mode.
const VI: Option<&str> = Some("vi");
const EN: Option<&str> = Some("en");
const DEFAULT_MODE: Option<&str> = None;

fn vi_catalogue() -> Catalogue {
    match Catalogue::vietnamese() {
        Ok(c) => c,
        Err(e) => unreachable!("vietnamese catalogue must load: {e}"),
    }
}

fn session() -> Session {
    let registry = match cmd::workbook::registry() {
        Ok(r) => r,
        Err(e) => unreachable!("workbook registry must build: {e}"),
    };
    let mut s = match Session::new(registry) {
        Ok(s) => s,
        Err(e) => unreachable!("session must open: {e}"),
    };
    let open = s.execute("file.new", ParamValues::new());
    assert!(
        open.outcome.is_complete(),
        "file.new must succeed: {open:?}"
    );
    s
}

fn cell(text: &str) -> CellAddr {
    match text.parse() {
        Ok(addr) => addr,
        Err(e) => unreachable!("`{text}` must parse as CellAddr: {e}"),
    }
}

fn range(text: &str) -> RangeAddr {
    match text.parse() {
        Ok(r) => r,
        Err(e) => unreachable!("`{text}` must parse as RangeAddr: {e}"),
    }
}

fn put(s: &mut Session, address: &str, text: &str) {
    let out = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(address)))
            .with("text", ParamValue::Text(text.into())),
    );
    assert!(
        out.outcome.is_complete(),
        "cell.set {address} must succeed: {}",
        out.format(&vi_catalogue()).text
    );
}

/// One reported word.
#[derive(Clone, Debug, PartialEq)]
struct Issue {
    cell: String,
    word: String,
    suggestions: Vec<String>,
}

/// A parsed spelling report. `count` is the N the report states.
#[derive(Clone, Debug)]
struct Report {
    count: usize,
    issues: Vec<Issue>,
    text: String,
}

impl Report {
    fn in_cell(&self, address: &str) -> Vec<&Issue> {
        self.issues.iter().filter(|i| i.cell == address).collect()
    }
}

const NO_ISSUES: &str = "Không tìm thấy lỗi chính tả";
const ISSUES_HEAD: &str = "Lỗi chính tả (";

/// Parses the formatted outcome text strictly; anything unrecognised is an error.
fn parse_report(text: &str) -> Result<Report, String> {
    let trimmed = text.trim();
    let bare = trimmed.strip_suffix('.').unwrap_or(trimmed);
    if bare == NO_ISSUES {
        return Ok(Report {
            count: 0,
            issues: Vec::new(),
            text: text.to_string(),
        });
    }
    let rest = bare
        .strip_prefix(ISSUES_HEAD)
        .ok_or_else(|| format!("unrecognised spelling report: {text:?}"))?;
    let (count, body) = rest
        .split_once("): ")
        .ok_or_else(|| format!("report without `(N): ` header: {text:?}"))?;
    let count: usize = count
        .trim()
        .parse()
        .map_err(|e| format!("report count `{count}` is not a number ({e}): {text:?}"))?;
    let truncated = body.trim_end().ends_with('…') && !body.trim_end().ends_with("…)");
    let mut issues = Vec::new();
    for entry in body.split("; ") {
        let entry = entry.trim();
        if entry.is_empty() || entry == "…" {
            continue;
        }
        let (location, rest) = entry
            .split_once(": ")
            .ok_or_else(|| format!("entry `{entry}` lacks `cell: word`: {text:?}"))?;
        // Accept either `A1` or `Sheet!A1`; the cell address is what the scenario names.
        let address = location.rsplit('!').next().unwrap_or(location).trim();
        let (word, suggestions) = match rest.split_once(" (") {
            Some((word, list)) => {
                let list = list.trim_end();
                let list = list
                    .strip_suffix(')')
                    .ok_or_else(|| format!("suggestion list not closed in `{entry}`: {text:?}"))?;
                let suggestions = list
                    .split(", ")
                    .map(|s| s.trim().trim_end_matches('…').trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                (word, suggestions)
            }
            None => (rest, Vec::new()),
        };
        issues.push(Issue {
            cell: address.to_string(),
            word: word.trim().to_string(),
            suggestions,
        });
    }
    if count != issues.len() && !truncated {
        return Err(format!(
            "report states {count} issues but lists {}: {text:?}",
            issues.len()
        ));
    }
    Ok(Report {
        count,
        issues,
        text: text.to_string(),
    })
}

/// Runs `review.spelling` over an explicit range; `language` None is the default mode.
fn spelling(s: &mut Session, range_text: &str, language: Option<&str>) -> Report {
    let mut params = ParamValues::new().with("range", ParamValue::Range(range(range_text)));
    if let Some(lang) = language {
        params = params.with("language", ParamValue::Text(lang.into()));
    }
    let out = s.execute("review.spelling", params);
    let formatted = out.format(&vi_catalogue());
    assert!(
        out.diagnostic.is_none(),
        "review.spelling must be registered: {:?}",
        out.diagnostic
    );
    assert!(
        out.outcome.is_complete() && formatted.is_success,
        "review.spelling ({range_text}, language={language:?}) must succeed: {}",
        formatted.text
    );
    match parse_report(&formatted.text) {
        Ok(report) => report,
        Err(e) => unreachable!("{e}"),
    }
}

/// Puts one word per cell in column A from A1 down and checks each cell, collecting every
/// deviation from `expect_reported` so a single run shows the status of every word.
fn check_words(language: Option<&str>, words: &[(&str, bool)]) -> Vec<String> {
    let mut s = session();
    for (row, (word, _)) in words.iter().enumerate() {
        put(&mut s, &format!("A{}", row + 1), word);
    }
    let report = spelling(&mut s, &format!("A1:A{}", words.len()), language);
    let mut deviations = Vec::new();
    for (row, (word, expect_reported)) in words.iter().enumerate() {
        let address = format!("A{}", row + 1);
        let found = report.in_cell(&address);
        match (*expect_reported, found.is_empty()) {
            (true, true) => deviations.push(format!(
                "{address} `{word}` (language={language:?}) should be reported but was not"
            )),
            (false, false) => deviations.push(format!(
                "{address} `{word}` (language={language:?}) should not be reported, got {found:?}"
            )),
            _ => {}
        }
    }
    if !deviations.is_empty() {
        deviations.push(format!("full report: {}", report.text));
    }
    deviations
}

// ---------------------------------------------------------------------------------------------
// Independent oracle: necessary conditions every well-formed Vietnamese syllable meets.
// It deliberately does not hold a full rhyme table, so it can only reject what is certainly
// ill-formed (non-Vietnamese letters, two tones, broken c/k, g/gh, ng/ngh rules, a stop final
// with a tone other than sắc/nặng, an invalid initial cluster or final consonant).
// ---------------------------------------------------------------------------------------------

/// Base vowel and its precomposed forms with sắc, huyền, hỏi, ngã, nặng.
const VOWELS: [(char, [char; 5]); 12] = [
    ('a', ['á', 'à', 'ả', 'ã', 'ạ']),
    ('ă', ['ắ', 'ằ', 'ẳ', 'ẵ', 'ặ']),
    ('â', ['ấ', 'ầ', 'ẩ', 'ẫ', 'ậ']),
    ('e', ['é', 'è', 'ẻ', 'ẽ', 'ẹ']),
    ('ê', ['ế', 'ề', 'ể', 'ễ', 'ệ']),
    ('i', ['í', 'ì', 'ỉ', 'ĩ', 'ị']),
    ('o', ['ó', 'ò', 'ỏ', 'õ', 'ọ']),
    ('ô', ['ố', 'ồ', 'ổ', 'ỗ', 'ộ']),
    ('ơ', ['ớ', 'ờ', 'ở', 'ỡ', 'ợ']),
    ('u', ['ú', 'ù', 'ủ', 'ũ', 'ụ']),
    ('ư', ['ứ', 'ừ', 'ử', 'ữ', 'ự']),
    ('y', ['ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ']),
];
const CONSONANTS: &str = "bcdđghklmnpqrstvx";
const INITIALS: [&str; 27] = [
    "", "b", "c", "ch", "d", "đ", "g", "gh", "h", "k", "kh", "l", "m", "n", "ng", "ngh", "nh", "p",
    "ph", "q", "r", "s", "t", "th", "tr", "v", "x",
];
const FINALS: [&str; 9] = ["", "c", "ch", "m", "n", "ng", "nh", "p", "t"];

/// Tone index: 0 none, 1 sắc, 2 huyền, 3 hỏi, 4 ngã, 5 nặng.
fn vowel(c: char) -> Option<(char, usize)> {
    VOWELS.iter().find_map(|(base, toned)| {
        if *base == c {
            Some((*base, 0))
        } else {
            toned
                .iter()
                .position(|t| *t == c)
                .map(|index| (*base, index + 1))
        }
    })
}

/// Returns why `word` is certainly not a well-formed Vietnamese syllable, if it is not.
fn syllable_problem(word: &str) -> Option<String> {
    let lower = word.to_lowercase();
    let mut initial = String::new();
    let mut nucleus = String::new();
    let mut final_part = String::new();
    let mut tones = Vec::new();
    for c in lower.chars() {
        if let Some((base, tone)) = vowel(c) {
            if !final_part.is_empty() {
                return Some(format!("`{word}`: vowel after the final consonant"));
            }
            if tone != 0 {
                tones.push(tone);
            }
            nucleus.push(base);
        } else if CONSONANTS.contains(c) {
            if nucleus.is_empty() {
                initial.push(c);
            } else {
                final_part.push(c);
            }
        } else {
            return Some(format!(
                "`{word}`: `{c}` is not a precomposed Vietnamese letter"
            ));
        }
    }
    if nucleus.is_empty() {
        return Some(format!("`{word}`: no vowel"));
    }
    if tones.len() > 1 {
        return Some(format!("`{word}`: more than one tone"));
    }
    if !INITIALS.contains(&initial.as_str()) {
        return Some(format!("`{word}`: invalid initial `{initial}`"));
    }
    if !FINALS.contains(&final_part.as_str()) {
        return Some(format!("`{word}`: invalid final `{final_part}`"));
    }
    let first_vowel = nucleus.chars().next().unwrap_or('a');
    let front = |c: char| matches!(c, 'e' | 'ê' | 'i');
    let rule_broken = match initial.as_str() {
        "k" => !matches!(first_vowel, 'e' | 'ê' | 'i' | 'y'),
        "c" => matches!(first_vowel, 'e' | 'ê' | 'i' | 'y'),
        "gh" | "ngh" => !front(first_vowel),
        "g" => matches!(first_vowel, 'e' | 'ê'),
        "ng" => front(first_vowel),
        "q" => first_vowel != 'u',
        _ => false,
    };
    if rule_broken {
        return Some(format!(
            "`{word}`: `{initial}` cannot stand before `{first_vowel}` (c/k, g/gh, ng/ngh, qu)"
        ));
    }
    let stop_final = matches!(final_part.as_str(), "c" | "ch" | "p" | "t");
    let tone = tones.first().copied().unwrap_or(0);
    if stop_final && tone != 1 && tone != 5 {
        return Some(format!(
            "`{word}`: stop final `{final_part}` with a tone other than sắc or nặng"
        ));
    }
    None
}

/// Self-check of the oracle itself, so a reviewer can trust it does not reject valid words.
/// It does not touch the product and passes before implementation.
#[test]
fn oracle_accepts_well_formed_and_rejects_ill_formed_syllables() {
    let well_formed = [
        "Nguyễn",
        "Thị",
        "Minh",
        "Khai",
        "Hôm",
        "nay",
        "trời",
        "đẹp",
        "Trường",
        "Đại",
        "học",
        "Bách",
        "khoa",
        "Hà",
        "Nội",
        "tuyển",
        "sinh",
        "năm",
        "kéo",
        "kiên",
        "kỹ",
        "cá",
        "quả",
        "quốc",
        "ghế",
        "ghi",
        "gà",
        "gì",
        "giường",
        "nghỉ",
        "nghe",
        "ngà",
        "ngủ",
        "khuya",
        "thuở",
        "hát",
        "hạt",
        "sách",
        "sạch",
        "tốt",
        "bắc",
        "Lan",
        "Hùng",
        "Phương",
        "Trần",
        "xoong",
        "nhà",
        "yêu",
        "ươm",
    ];
    let ill_formed = [
        "trơif", "nguyênx", "kao", "ngé", "hòc", "tóàn", "céo", "ka", "gế", "ngỉ", "ghà", "nghà",
        "hàt", "đèp", "blá", "helo1",
    ];
    let mut wrong = Vec::new();
    for w in well_formed {
        if let Some(problem) = syllable_problem(w) {
            wrong.push(format!("oracle rejected well-formed {problem}"));
        }
    }
    for w in ill_formed {
        if syllable_problem(w).is_none() {
            wrong.push(format!("oracle accepted ill-formed `{w}`"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Self-check of the report parser on the shapes seen in the QA record (RT-EDIT-27).
#[test]
fn report_parser_reads_both_report_shapes_and_rejects_others() {
    let none = parse_report("Không tìm thấy lỗi chính tả").unwrap();
    assert_eq!(none.count, 0);
    assert!(none.issues.is_empty());

    let qa = parse_report(
        "Lỗi chính tả (4): A1: Minh (Mind, Sinh); A2: nay (any, day…); A2: trời (thời); A2: đẹp",
    )
    .unwrap();
    assert_eq!(qa.count, 4);
    assert_eq!(qa.issues.len(), 4);
    assert_eq!(qa.issues[0].cell, "A1");
    assert_eq!(qa.issues[0].word, "Minh");
    assert_eq!(qa.issues[0].suggestions, vec!["Mind", "Sinh"]);
    assert_eq!(qa.issues[1].suggestions, vec!["any", "day"]);
    assert!(qa.issues[3].suggestions.is_empty());

    assert!(parse_report("Không thực hiện được: Không có từ điển").is_err());
    assert!(parse_report("Đã hoàn tất").is_err());
    assert!(parse_report("Lỗi chính tả (3): A1: Minh").is_err());
}

// ---------------------------------------------------------------------------------------------
// Delta scenarios (exact)
// ---------------------------------------------------------------------------------------------

/// Scenario: Correct Vietnamese words and names are not reported.
/// WHEN A1 holds "Nguyễn Thị Minh Khai", A2 holds "Hôm nay trời đẹp" and A3 holds "Trường Đại
/// học Bách khoa Hà Nội tuyển sinh năm 2027", and the spelling check runs (default mode, no
/// `language`) THEN no issue is reported.
#[test]
fn scenario_correct_vietnamese_words_and_names_are_not_reported() {
    let mut s = session();
    put(&mut s, "A1", "Nguyễn Thị Minh Khai");
    put(&mut s, "A2", "Hôm nay trời đẹp");
    put(
        &mut s,
        "A3",
        "Trường Đại học Bách khoa Hà Nội tuyển sinh năm 2027",
    );
    let report = spelling(&mut s, "A1:A3", DEFAULT_MODE);
    assert_eq!(
        report.count, 0,
        "correct Vietnamese words and names must not be reported (default mode): {}",
        report.text
    );
    assert!(report.issues.is_empty(), "{}", report.text);
}

/// Scenario: Correct Vietnamese words and names are not reported -- the same cells checked
/// with `language=vi`, since the requirement covers Vietnamese as well as the default mode.
#[test]
fn scenario_correct_vietnamese_words_and_names_are_not_reported_in_vietnamese() {
    let mut s = session();
    put(&mut s, "A1", "Nguyễn Thị Minh Khai");
    put(&mut s, "A2", "Hôm nay trời đẹp");
    put(
        &mut s,
        "A3",
        "Trường Đại học Bách khoa Hà Nội tuyển sinh năm 2027",
    );
    let report = spelling(&mut s, "A1:A3", VI);
    assert_eq!(
        report.count, 0,
        "correct Vietnamese words and names must not be reported (language=vi): {}",
        report.text
    );
    assert!(report.issues.is_empty(), "{}", report.text);
}

/// Scenario: Ill-formed syllables are reported with well-formed suggestions.
/// WHEN A1 holds "trơif nguyênx kao ngé hớc" and the spelling check runs in Vietnamese THEN
/// each of the five words is reported with its cell, and every suggestion offered is a
/// well-formed Vietnamese syllable.
///
/// "Well-formed" is checked two ways: the independent oracle above (necessary conditions, and
/// not one of the five input words), and the checker itself, which by the same requirement must
/// accept every well-formed syllable it suggests.
#[test]
fn scenario_ill_formed_syllables_are_reported_with_well_formed_suggestions() {
    const BAD: [&str; 5] = ["trơif", "nguyênx", "kao", "ngé", "hớc"];
    let mut s = session();
    put(&mut s, "A1", "trơif nguyênx kao ngé hớc");
    let report = spelling(&mut s, "A1:A1", VI);

    let mut problems = Vec::new();
    for bad in BAD {
        let hits = report
            .issues
            .iter()
            .filter(|i| i.word == bad && i.cell == "A1")
            .count();
        if hits != 1 {
            problems.push(format!("`{bad}` must be reported once in A1, found {hits}"));
        }
    }
    for issue in &report.issues {
        if !BAD.contains(&issue.word.as_str()) || issue.cell != "A1" {
            problems.push(format!("unexpected report {issue:?}"));
        }
    }
    let mut suggestions = Vec::new();
    for issue in &report.issues {
        for suggestion in &issue.suggestions {
            if BAD
                .iter()
                .any(|bad| bad.to_lowercase() == suggestion.to_lowercase())
            {
                problems.push(format!(
                    "`{}` suggests an ill-formed input word `{suggestion}`",
                    issue.word
                ));
            } else if let Some(problem) = syllable_problem(suggestion) {
                problems.push(format!(
                    "`{}` has an ill-formed suggestion: {problem}",
                    issue.word
                ));
            }
            if !suggestions.contains(suggestion) {
                suggestions.push(suggestion.clone());
            }
        }
    }

    // The checker must itself accept every suggestion it offered.
    if !suggestions.is_empty() {
        for (row, suggestion) in suggestions.iter().enumerate() {
            put(&mut s, &format!("B{}", row + 1), suggestion);
        }
        let again = spelling(&mut s, &format!("B1:B{}", suggestions.len()), VI);
        for issue in &again.issues {
            problems.push(format!(
                "suggestion `{}` is itself reported by the Vietnamese check",
                issue.word
            ));
        }
    }
    if !problems.is_empty() {
        problems.push(format!("full report: {}", report.text));
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// Scenario: A stop-final syllable with a wrong tone is reported.
/// WHEN A1 holds "học" and A2 holds "hòc" and the spelling check runs in Vietnamese THEN only
/// "hòc" in A2 is reported.
#[test]
fn scenario_stop_final_syllable_with_wrong_tone_is_reported() {
    let mut s = session();
    put(&mut s, "A1", "học");
    put(&mut s, "A2", "hòc");
    let report = spelling(&mut s, "A1:A2", VI);
    let expected = vec![("A2".to_string(), "hòc".to_string())];
    let actual: Vec<(String, String)> = report
        .issues
        .iter()
        .map(|i| (i.cell.clone(), i.word.clone()))
        .collect();
    assert_eq!(
        actual, expected,
        "only `hòc` in A2 must be reported: {}",
        report.text
    );
}

// ---------------------------------------------------------------------------------------------
// Requirement rules with independently chosen examples
// ---------------------------------------------------------------------------------------------

/// Rule: well-formed syllables are accepted capitalised or not -- given names and family
/// names, in both the default mode and Vietnamese.
#[test]
fn rule_capitalised_well_formed_syllables_are_accepted() {
    let words = [
        ("Lan", false),
        ("Hùng", false),
        ("Minh", false),
        ("Khai", false),
        ("Nguyễn", false),
        ("Trần", false),
        ("Phương", false),
        ("Đức", false),
        ("Huệ", false),
        ("Quang", false),
    ];
    let mut deviations = check_words(DEFAULT_MODE, &words);
    deviations.extend(check_words(VI, &words));
    assert!(deviations.is_empty(), "{deviations:#?}");
}

/// Rule: c/k/q -- `k` only before e, ê, i, y; `c` never before them.
#[test]
fn rule_c_k_spelling_is_checked() {
    let words = [
        ("kéo", false),
        ("kiên", false),
        ("kỹ", false),
        ("cá", false),
        ("cũ", false),
        ("quả", false),
        ("céo", true),
        ("ka", true),
        ("kổ", true),
    ];
    let deviations = check_words(VI, &words);
    assert!(deviations.is_empty(), "{deviations:#?}");
}

/// Rule: g/gh -- `gh` only before e, ê, i; `g` never before e, ê.
#[test]
fn rule_g_gh_spelling_is_checked() {
    let words = [
        ("ghế", false),
        ("ghi", false),
        ("ghé", false),
        ("gà", false),
        ("gì", false),
        ("gỗ", false),
        ("gế", true),
        ("ghà", true),
        ("ghô", true),
    ];
    let deviations = check_words(VI, &words);
    assert!(deviations.is_empty(), "{deviations:#?}");
}

/// Rule: ng/ngh -- `ngh` only before e, ê, i; `ng` never before them.
#[test]
fn rule_ng_ngh_spelling_is_checked() {
    let words = [
        ("nghỉ", false),
        ("nghe", false),
        ("nghề", false),
        ("ngà", false),
        ("ngủ", false),
        ("ngõ", false),
        ("ngỉ", true),
        ("nghà", true),
        ("ngè", true),
    ];
    let deviations = check_words(VI, &words);
    assert!(deviations.is_empty(), "{deviations:#?}");
}

/// Rule: at most one tone. "tóàn" carries two precomposed tones; "bàng̀" (from the proposal)
/// adds a combining grave to a toned syllable. Asserted by cell, since a combining mark may be
/// normalised or split in the reported word. Controls "toàn" and "bàng" are accepted.
#[test]
fn rule_two_tone_marks_are_reported() {
    let words = [
        ("tóàn", true),
        ("b\u{e0}ng\u{300}", true),
        ("toàn", false),
        ("bàng", false),
    ];
    let deviations = check_words(VI, &words);
    assert!(deviations.is_empty(), "{deviations:#?}");
}

/// Rule: a stop-final rhyme (-c, -ch, -p, -t) only with sắc or nặng.
#[test]
fn rule_stop_final_rhyme_takes_only_acute_or_dot_below() {
    let words = [
        ("hát", false),
        ("hạt", false),
        ("sách", false),
        ("sạch", false),
        ("đẹp", false),
        ("tốt", false),
        ("bắc", false),
        ("hàt", true),
        ("hảt", true),
        ("sãch", true),
        ("đèp", true),
        ("tổt", true),
    ];
    let deviations = check_words(VI, &words);
    assert!(deviations.is_empty(), "{deviations:#?}");
}

/// Rule: a valid initial and a valid rhyme -- "blá" has no Vietnamese initial cluster,
/// "tooi" and "nhuă" have no Vietnamese rhyme; "tôi" and "nhà" are accepted.
#[test]
fn rule_invalid_initial_or_rhyme_is_reported() {
    let words = [
        ("blá", true),
        ("tooi", true),
        ("nhuă", true),
        ("tôi", false),
        ("nhà", false),
    ];
    let deviations = check_words(VI, &words);
    assert!(deviations.is_empty(), "{deviations:#?}");
}

/// Rule: English words are checked as before -- "hello" accepted and "helo" reported, both in
/// English and in the default combined mode ("helo" is not a Vietnamese syllable either).
#[test]
fn rule_english_words_are_still_checked() {
    let words = [("hello", false), ("helo", true)];
    let mut deviations = check_words(EN, &words);
    deviations.extend(check_words(DEFAULT_MODE, &words));
    assert!(deviations.is_empty(), "{deviations:#?}");
}
