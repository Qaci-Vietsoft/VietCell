#![cfg(test)]
//! Scenario tests for `calc/function-registry`, requirement "Every function is declared in one
//! registry", written by the independent testing agent from the delta of
//! `fix-vietnamese-function-names` (RT-CALC-08) before the fix exists.
//!
//! The command-line / agent-interface parts are here; the menu parts are in
//! `crates/ui/tests/it/fix_vietnamese_function_names_scenarios.rs`.
//!
//! - "Danh sách Hàm Việt Nam lấy từ danh mục hàm" (command part)
//! - "Lệnh Hàm Việt Nam nhận tên không phân biệt hoa thường và từ chối tên ngoài danh mục"
//!
//! Parameters are passed as text, as the command line passes them; a parameter the command
//! refuses is read as a refusal, formatted exactly as the command line would print it.
use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamValues, outcome::FormattedOutcome},
};
use vietcell_i18n::Catalogue;
use vietcell_model::Workbook;

const VN: [&str; 4] = ["VN.WORDS", "VN.NAME", "VN.LUNAR", "VN.SOLAR"];
const RETIRED: [&str; 5] = ["DOCSO", "BODAU", "TACHTEN", "TACHHO", "THUETNCN"];

fn session() -> Session {
    // The interface language is Vietnamese for these scenarios.
    vietcell_engine::function_help_vi::set_vietnamese(true);
    let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    assert!(
        s.execute("file.new", ParamValues::new())
            .outcome
            .is_complete()
    );
    s
}

fn vietnamese() -> Catalogue {
    Catalogue::vietnamese().unwrap()
}

/// Runs `id` with text parameters and returns the formatted result. A parameter rejected while
/// reading the text is a refusal and is formatted as one.
fn attempt(s: &mut Session, id: &str, pairs: &[(&str, &str)]) -> FormattedOutcome {
    let spec = s
        .registry()
        .find(id)
        .unwrap_or_else(|| panic!("command `{id}` must be registered"));
    match ParamValues::from_text(spec.params, pairs.iter().map(|(k, v)| (*k, *v))) {
        Ok(params) => s.execute(id, params).format(&vietnamese()),
        Err(e) => CommandOutcome::parameter_error(e).format(&vietnamese()),
    }
}

fn put(s: &mut Session, at: &str, text: &str) {
    let f = attempt(s, "cell.set", &[("cell", at), ("text", text)]);
    assert!(f.is_success, "{f:?}");
}

fn cells(s: &Session) -> Vec<(CellAddr, Value)> {
    let book: &Workbook = s
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref()
        .unwrap();
    book.sheets()
        .iter()
        .flat_map(|sheet| {
            sheet
                .cells
                .iter()
                .map(|(at, cell)| (at, cell.cached_value().clone()))
                .collect::<Vec<_>>()
        })
        .collect()
}

fn undo_len(s: &Session) -> usize {
    s.active_document().unwrap().history().undo_len()
}

fn all_text(f: &FormattedOutcome) -> String {
    format!("{}\n{}", f.text, f.warnings.join("\n"))
}

fn has_vietnamese_letter(text: &str) -> bool {
    const LETTERS: &str = "ăâđêôơưàáảãạằắẳẵặầấẩẫậèéẻẽẹềếểễệìíỉĩịòóỏõọồốổỗộờớởỡợùúủũụừứửữựỳýỷỹỵ";
    text.to_lowercase().chars().any(|c| LETTERS.contains(c))
}

/// The `VN.*` names mentioned in `text`, upper-cased.
fn vn_names(text: &str) -> Vec<String> {
    let upper = text.to_uppercase();
    let mut found: Vec<String> = upper
        .match_indices("VN.")
        .map(|(at, _)| {
            let rest = &upper[at + 3..];
            let end = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.'))
                .unwrap_or(rest.len());
            format!("VN.{}", rest[..end].trim_end_matches('.'))
        })
        .collect();
    found.sort();
    found.dedup();
    found
}

/// The part of `text` about `name`: from its first mention up to the next mention of another
/// `VN.*` function.
fn segment<'a>(text: &'a str, name: &str) -> &'a str {
    let Some(start) = text.find(name) else {
        return "";
    };
    let after = start + name.len();
    let end = VN
        .iter()
        .filter(|other| **other != name)
        .filter_map(|other| text[after..].find(other).map(|at| after + at))
        .min()
        .unwrap_or(text.len());
    &text[start..end]
}

/// Asserts `name` is given with its syntax and a Vietnamese description.
fn assert_described(text: &str, name: &str) {
    let part = segment(text, name);
    assert!(
        part.contains(&format!("{name}(")),
        "{name} must be shown with its syntax `{name}(…)`: {text:?}"
    );
    let rest = part.replacen(name, "", 1);
    assert!(
        has_vietnamese_letter(&rest),
        "{name} must carry a Vietnamese description: {part:?}"
    );
}

/// Scenario: Danh sách Hàm Việt Nam lấy từ danh mục hàm (command line / agent interface)
#[test]
fn scenario_danh_sach_ham_viet_nam_lay_tu_danh_muc_ham() {
    let mut s = session();
    let f = attempt(&mut s, "formulas.vnFunction", &[]);
    assert!(f.is_success, "{f:?}");
    let text = all_text(&f);

    let mut expected: Vec<String> = VN.iter().map(|n| (*n).to_owned()).collect();
    expected.sort();
    assert_eq!(
        vn_names(&text),
        expected,
        "the list is exactly the four VN.* functions: {text:?}"
    );
    for retired in RETIRED {
        assert!(
            !text.to_uppercase().contains(retired),
            "the list must not offer {retired}: {text:?}"
        );
    }
    for name in VN {
        assert_described(&text, name);
    }
}

/// Scenario: Lệnh Hàm Việt Nam nhận tên không phân biệt hoa thường và từ chối tên ngoài danh mục
/// (first WHEN: `function=vn.words`)
#[test]
fn scenario_lenh_ham_viet_nam_nhan_ten_khong_phan_biet_hoa_thuong() {
    let mut s = session();
    put(&mut s, "A1", "giữ nguyên");
    let before = cells(&s);
    let depth = undo_len(&s);

    let f = attempt(&mut s, "formulas.vnFunction", &[("function", "vn.words")]);
    assert!(
        f.is_success,
        "`function=vn.words` must be accepted regardless of case: {f:?}"
    );
    let text = all_text(&f);
    assert_described(&text, "VN.WORDS");
    assert_eq!(cells(&s), before, "no cell changes");
    assert_eq!(undo_len(&s), depth, "the command only shows information");
}

/// Scenario: Lệnh Hàm Việt Nam nhận tên không phân biệt hoa thường và từ chối tên ngoài danh mục
/// (second WHEN: `function=DOCSO`)
#[test]
fn scenario_lenh_ham_viet_nam_tu_choi_ten_ngoai_danh_muc() {
    let mut s = session();
    put(&mut s, "A1", "giữ nguyên");
    let before = cells(&s);
    let depth = undo_len(&s);

    let f = attempt(&mut s, "formulas.vnFunction", &[("function", "DOCSO")]);
    assert!(!f.is_success, "DOCSO is not in the catalogue: {f:?}");
    let text = all_text(&f).to_uppercase();
    for name in VN {
        assert!(text.contains(name), "the refusal must name {name}: {f:?}");
    }
    assert_eq!(cells(&s), before, "no cell changes");
    assert_eq!(undo_len(&s), depth, "no undo step is added");
}
