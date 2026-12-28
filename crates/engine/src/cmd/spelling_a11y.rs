//! Spelling, workbook statistics, and accessibility check commands (`review.spelling`,
//! `review.addToDictionary`, `review.changeSpelling`, `review.workbookStatistics`,
//! `review.checkAccessibility`), adapted from GridCraft
//! (`4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b`) under MIT.

use super::*;
use std::collections::{BTreeSet, HashSet};
use std::sync::{Mutex, OnceLock};
use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_i18n::t;
use vietcell_model::{Workbook, cells::CellContent};

/// Longest word for which edit-distance suggestions are computed.
const MAX_SUGGEST_LEN: usize = 64;
/// Maximum number of spelling issues reported in a single pass.
const MAX_SPELLING_ISSUES: usize = 500;
/// Maximum number of cells updated in a single `changeSpelling` batch.
const MAX_REPLACE_CELLS: usize = 200_000;
/// Maximum number of accessibility issues reported in a single pass.
const MAX_A11Y_ISSUES: usize = 500;
/// Maximum length of a user-dictionary entry.
const MAX_USER_WORD_LEN: usize = 128;

const SPELLING_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional(
        "range",
        ParamKind::Range,
        t!("Range to check; empty uses the sheet used range"),
        "A1",
    ),
    ParamSpec::optional(
        "sheet",
        ParamKind::Text,
        t!("Worksheet name; empty uses the active sheet"),
        "",
    ),
    ParamSpec::optional(
        "language",
        ParamKind::Text,
        t!("Dictionary language tag; empty uses the default dictionary"),
        "",
    ),
];

const ADD_WORD_PARAMS: &[ParamSpec] = &[ParamSpec::required(
    "word",
    ParamKind::Text,
    t!("Word to add to the dictionary"),
)];

const CHANGE_SPELLING_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional(
        "cell",
        ParamKind::Cell,
        t!("Target cell; empty uses the active cell"),
        "A1",
    ),
    ParamSpec::required("from", ParamKind::Text, t!("Word to replace")),
    ParamSpec::required("to", ParamKind::Text, t!("Replacement text")),
    ParamSpec::optional(
        "all",
        ParamKind::Logical,
        t!("Replace all occurrences on the active sheet"),
        "false",
    ),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DictKind {
    Both,
    English,
    Vietnamese,
}

fn supplied(p: &ValidatedParams, name: &str) -> bool {
    !p.defaults().iter().any(|d| d.name == name)
}

fn resolve_dictionary(language: &str) -> Option<DictKind> {
    let tag = language.trim();
    if tag.is_empty() {
        return Some(DictKind::Both);
    }
    let lower = tag.to_ascii_lowercase();
    if lower == "en" || lower.starts_with("en-") || lower.starts_with("en_") {
        return Some(DictKind::English);
    }
    if lower == "vi" || lower.starts_with("vi-") || lower.starts_with("vi_") {
        return Some(DictKind::Vietnamese);
    }
    None
}

fn en_dict() -> &'static HashSet<&'static str> {
    static EN: OnceLock<HashSet<&'static str>> = OnceLock::new();
    EN.get_or_init(|| {
        const WORDS: &[&str] = &[
            "a",
            "about",
            "above",
            "account",
            "across",
            "act",
            "action",
            "active",
            "add",
            "address",
            "after",
            "again",
            "against",
            "age",
            "all",
            "allow",
            "almost",
            "alone",
            "along",
            "already",
            "also",
            "alt",
            "always",
            "am",
            "among",
            "amount",
            "an",
            "and",
            "another",
            "answer",
            "any",
            "appear",
            "apply",
            "april",
            "are",
            "area",
            "around",
            "as",
            "ask",
            "at",
            "august",
            "author",
            "auto",
            "available",
            "average",
            "away",
            "back",
            "bad",
            "balance",
            "bank",
            "base",
            "basic",
            "be",
            "because",
            "become",
            "been",
            "before",
            "begin",
            "behind",
            "being",
            "below",
            "best",
            "better",
            "between",
            "big",
            "bill",
            "blank",
            "block",
            "bold",
            "book",
            "border",
            "borders",
            "both",
            "bottom",
            "box",
            "break",
            "budget",
            "build",
            "business",
            "but",
            "buy",
            "by",
            "calculate",
            "calculation",
            "call",
            "came",
            "can",
            "cancel",
            "card",
            "case",
            "cash",
            "category",
            "cell",
            "cells",
            "center",
            "centre",
            "change",
            "chart",
            "charts",
            "check",
            "checked",
            "checker",
            "child",
            "choice",
            "choose",
            "city",
            "class",
            "clean",
            "clear",
            "click",
            "client",
            "close",
            "code",
            "color",
            "colour",
            "column",
            "columns",
            "come",
            "comment",
            "comments",
            "common",
            "company",
            "compare",
            "complete",
            "completed",
            "confirm",
            "contact",
            "contain",
            "contains",
            "content",
            "continue",
            "control",
            "controls",
            "copy",
            "cost",
            "could",
            "count",
            "country",
            "course",
            "cover",
            "create",
            "currency",
            "current",
            "custom",
            "customer",
            "cut",
            "daily",
            "danang",
            "data",
            "date",
            "dates",
            "day",
            "days",
            "december",
            "decimal",
            "default",
            "define",
            "defined",
            "delete",
            "description",
            "design",
            "detail",
            "details",
            "dictionary",
            "did",
            "different",
            "digit",
            "digits",
            "direct",
            "direction",
            "display",
            "do",
            "document",
            "does",
            "done",
            "down",
            "draft",
            "draw",
            "drawing",
            "due",
            "duplicate",
            "duplicates",
            "during",
            "each",
            "early",
            "east",
            "easy",
            "edit",
            "eight",
            "either",
            "else",
            "empty",
            "enable",
            "enabled",
            "end",
            "engine",
            "english",
            "enter",
            "entry",
            "equal",
            "error",
            "errors",
            "even",
            "every",
            "example",
            "exclude",
            "exit",
            "expand",
            "expense",
            "expenses",
            "export",
            "extend",
            "extra",
            "fact",
            "fail",
            "failed",
            "false",
            "family",
            "far",
            "fast",
            "feature",
            "february",
            "feel",
            "few",
            "fewer",
            "field",
            "file",
            "files",
            "fill",
            "filter",
            "final",
            "find",
            "first",
            "five",
            "fixed",
            "flag",
            "flagged",
            "focus",
            "font",
            "footer",
            "for",
            "form",
            "format",
            "formula",
            "formulas",
            "found",
            "four",
            "freeze",
            "friday",
            "from",
            "front",
            "full",
            "function",
            "functions",
            "future",
            "gave",
            "general",
            "get",
            "give",
            "go",
            "goes",
            "going",
            "good",
            "got",
            "grade",
            "gradebook",
            "grades",
            "great",
            "green",
            "grid",
            "gridlines",
            "group",
            "grow",
            "half",
            "halo",
            "hand",
            "handle",
            "hanoi",
            "hard",
            "has",
            "have",
            "he",
            "head",
            "header",
            "headers",
            "heading",
            "headings",
            "held",
            "hello",
            "help",
            "her",
            "here",
            "hero",
            "hidden",
            "hide",
            "high",
            "history",
            "hold",
            "home",
            "hour",
            "hours",
            "house",
            "how",
            "however",
            "hue",
            "hundred",
            "id",
            "idea",
            "if",
            "ignore",
            "image",
            "images",
            "import",
            "in",
            "include",
            "income",
            "increase",
            "index",
            "info",
            "information",
            "input",
            "insert",
            "inside",
            "instead",
            "into",
            "invalid",
            "is",
            "issue",
            "issues",
            "it",
            "italic",
            "item",
            "items",
            "its",
            "january",
            "job",
            "join",
            "july",
            "june",
            "just",
            "keep",
            "kept",
            "key",
            "keys",
            "kind",
            "know",
            "known",
            "label",
            "labels",
            "language",
            "large",
            "last",
            "late",
            "later",
            "layout",
            "learn",
            "least",
            "leave",
            "left",
            "length",
            "less",
            "let",
            "letter",
            "letters",
            "level",
            "life",
            "light",
            "like",
            "limit",
            "line",
            "lines",
            "link",
            "links",
            "list",
            "listed",
            "literature",
            "little",
            "load",
            "local",
            "locale",
            "lock",
            "locked",
            "log",
            "logic",
            "logical",
            "long",
            "look",
            "loss",
            "lot",
            "low",
            "lower",
            "made",
            "main",
            "make",
            "man",
            "manage",
            "many",
            "march",
            "margin",
            "margins",
            "mark",
            "match",
            "math",
            "mathematics",
            "may",
            "mean",
            "meant",
            "measure",
            "member",
            "menu",
            "merge",
            "merged",
            "message",
            "might",
            "million",
            "mind",
            "minimum",
            "minute",
            "missing",
            "mode",
            "model",
            "monday",
            "money",
            "month",
            "months",
            "more",
            "most",
            "move",
            "much",
            "must",
            "my",
            "name",
            "named",
            "names",
            "near",
            "need",
            "never",
            "new",
            "next",
            "night",
            "nine",
            "no",
            "none",
            "normal",
            "north",
            "not",
            "note",
            "notes",
            "nothing",
            "now",
            "null",
            "number",
            "numbers",
            "object",
            "objects",
            "october",
            "of",
            "off",
            "office",
            "often",
            "ok",
            "old",
            "on",
            "once",
            "one",
            "only",
            "onto",
            "open",
            "option",
            "options",
            "or",
            "order",
            "orientation",
            "other",
            "our",
            "out",
            "outcome",
            "outline",
            "output",
            "outside",
            "over",
            "own",
            "page",
            "pages",
            "panel",
            "paper",
            "part",
            "partial",
            "pass",
            "paste",
            "path",
            "pattern",
            "pay",
            "payment",
            "pen",
            "people",
            "per",
            "percent",
            "period",
            "person",
            "phone",
            "picture",
            "pictures",
            "place",
            "plain",
            "plan",
            "point",
            "points",
            "position",
            "possible",
            "power",
            "present",
            "preview",
            "previous",
            "price",
            "print",
            "printer",
            "problem",
            "process",
            "product",
            "profit",
            "program",
            "project",
            "protect",
            "protection",
            "provide",
            "public",
            "put",
            "quarter",
            "query",
            "question",
            "quick",
            "quiet",
            "quite",
            "range",
            "ranges",
            "rate",
            "read",
            "ready",
            "real",
            "reason",
            "record",
            "recover",
            "recovery",
            "red",
            "redo",
            "reference",
            "references",
            "region",
            "remove",
            "rename",
            "repeat",
            "replace",
            "reply",
            "report",
            "reports",
            "request",
            "require",
            "required",
            "result",
            "results",
            "return",
            "revenue",
            "review",
            "ribbon",
            "right",
            "room",
            "round",
            "row",
            "rows",
            "rule",
            "rules",
            "run",
            "said",
            "saigon",
            "sale",
            "sales",
            "same",
            "sample",
            "saturday",
            "save",
            "saved",
            "saw",
            "say",
            "scale",
            "scan",
            "school",
            "scope",
            "score",
            "scores",
            "screen",
            "script",
            "scroll",
            "search",
            "second",
            "section",
            "see",
            "seem",
            "select",
            "selected",
            "selection",
            "send",
            "september",
            "sequence",
            "series",
            "service",
            "session",
            "set",
            "seven",
            "several",
            "shape",
            "shapes",
            "share",
            "she",
            "sheet",
            "sheets",
            "shift",
            "short",
            "shortcut",
            "should",
            "show",
            "shown",
            "side",
            "sign",
            "simple",
            "since",
            "single",
            "six",
            "size",
            "skip",
            "small",
            "so",
            "some",
            "something",
            "soon",
            "sort",
            "source",
            "south",
            "space",
            "spell",
            "spelling",
            "split",
            "staff",
            "standard",
            "start",
            "state",
            "statement",
            "statistics",
            "status",
            "stay",
            "step",
            "steps",
            "still",
            "stop",
            "store",
            "stored",
            "story",
            "string",
            "structure",
            "student",
            "students",
            "style",
            "styles",
            "subtotal",
            "such",
            "suggest",
            "suggestion",
            "suggestions",
            "sum",
            "summary",
            "sunday",
            "support",
            "supported",
            "sure",
            "symbol",
            "system",
            "tab",
            "table",
            "tables",
            "tag",
            "take",
            "target",
            "task",
            "tax",
            "team",
            "tell",
            "template",
            "ten",
            "term",
            "test",
            "text",
            "than",
            "that",
            "the",
            "their",
            "them",
            "theme",
            "then",
            "there",
            "these",
            "they",
            "thing",
            "think",
            "third",
            "this",
            "those",
            "though",
            "thousand",
            "thread",
            "three",
            "through",
            "thursday",
            "time",
            "title",
            "to",
            "today",
            "together",
            "toggle",
            "told",
            "too",
            "took",
            "tool",
            "tools",
            "top",
            "total",
            "totals",
            "trace",
            "translate",
            "tree",
            "tried",
            "true",
            "try",
            "tuesday",
            "turn",
            "twelve",
            "twenty",
            "two",
            "type",
            "under",
            "underline",
            "undo",
            "unfreeze",
            "unit",
            "unknown",
            "until",
            "up",
            "update",
            "upper",
            "us",
            "use",
            "used",
            "user",
            "users",
            "using",
            "valid",
            "validation",
            "value",
            "values",
            "version",
            "very",
            "vietnam",
            "vietnamese",
            "view",
            "views",
            "visible",
            "wait",
            "want",
            "warning",
            "warnings",
            "was",
            "water",
            "way",
            "we",
            "wednesday",
            "week",
            "well",
            "went",
            "were",
            "west",
            "what",
            "when",
            "where",
            "whether",
            "which",
            "while",
            "white",
            "who",
            "whole",
            "why",
            "wide",
            "width",
            "will",
            "window",
            "with",
            "within",
            "without",
            "word",
            "words",
            "work",
            "workbook",
            "workbooks",
            "worksheet",
            "worksheets",
            "world",
            "would",
            "wrap",
            "write",
            "written",
            "wrong",
            "year",
            "years",
            "yes",
            "yet",
            "you",
            "your",
            "zero",
            "zoom",
        ];
        WORDS.iter().copied().collect()
    })
}

fn vi_dict() -> &'static HashSet<&'static str> {
    static VI: OnceLock<HashSet<&'static str>> = OnceLock::new();
    VI.get_or_init(|| {
        const WORDS: &[&str] = &[
            "ai",
            "an",
            "anh",
            "ba",
            "bà",
            "bác",
            "bài",
            "bàn",
            "bản",
            "bán",
            "bảng",
            "bảo",
            "báo",
            "bắt",
            "bằng",
            "bảy",
            "bên",
            "bị",
            "biệt",
            "biểu",
            "bình",
            "bỏ",
            "bộ",
            "bốn",
            "bớt",
            "bước",
            "bút",
            "các",
            "cách",
            "cái",
            "cần",
            "căn",
            "cảnh",
            "cáo",
            "cao",
            "cặp",
            "cắt",
            "câu",
            "cây",
            "chân",
            "chào",
            "chất",
            "chép",
            "chỉ",
            "chi",
            "chia",
            "chiều",
            "chính",
            "chín",
            "cho",
            "chọn",
            "chủ",
            "chú",
            "chưa",
            "chữ",
            "chức",
            "có",
            "cố",
            "cơ",
            "cỡ",
            "còn",
            "con",
            "công",
            "cộng",
            "cột",
            "cũ",
            "của",
            "cùng",
            "cuối",
            "cuộn",
            "cập",
            "cụ",
            "cục",
            "dài",
            "dán",
            "dành",
            "dấu",
            "dưới",
            "dữ",
            "dừng",
            "dụng",
            "do",
            "doanh",
            "dọc",
            "dòng",
            "dùng",
            "đã",
            "đà",
            "đang",
            "đánh",
            "đạt",
            "đầu",
            "đây",
            "đầy",
            "để",
            "đề",
            "đến",
            "đếm",
            "đều",
            "đi",
            "địa",
            "điểm",
            "điền",
            "điện",
            "điển",
            "điều",
            "định",
            "đó",
            "đỏ",
            "đọc",
            "đối",
            "đổi",
            "độ",
            "đồ",
            "đồng",
            "đủ",
            "đúng",
            "được",
            "đường",
            "dựng",
            "em",
            "gạch",
            "gần",
            "gắn",
            "ghi",
            "giá",
            "giảm",
            "giấy",
            "giờ",
            "giới",
            "giữ",
            "giữa",
            "gồm",
            "gộp",
            "gửi",
            "hà",
            "hai",
            "hàm",
            "hạn",
            "hàng",
            "hãy",
            "hết",
            "hiển",
            "hiện",
            "hình",
            "họ",
            "hòa",
            "hoà",
            "học",
            "hoặc",
            "hoàn",
            "hỏi",
            "hồ",
            "hộp",
            "hợp",
            "hỗ",
            "huế",
            "hướng",
            "hủy",
            "huỷ",
            "in",
            "ít",
            "kẻ",
            "kê",
            "kèm",
            "kết",
            "khả",
            "khác",
            "khách",
            "khai",
            "khi",
            "khiển",
            "khoảng",
            "khối",
            "không",
            "khớp",
            "kiểm",
            "kiếm",
            "kỳ",
            "kỷ",
            "ký",
            "lạ",
            "lại",
            "làm",
            "lần",
            "lập",
            "lấy",
            "lề",
            "lệ",
            "lên",
            "lệnh",
            "liên",
            "liệu",
            "loại",
            "lọc",
            "lời",
            "lợi",
            "lớn",
            "lớp",
            "lục",
            "luận",
            "lưu",
            "lưới",
            "lượt",
            "mã",
            "mà",
            "màn",
            "mảng",
            "màu",
            "máy",
            "mấy",
            "mới",
            "mở",
            "một",
            "mục",
            "mức",
            "năm",
            "nằm",
            "năng",
            "nẵng",
            "nền",
            "nếu",
            "ngày",
            "ngắn",
            "ngay",
            "ngắt",
            "nghiêng",
            "nghìn",
            "ngoài",
            "ngôn",
            "ngữ",
            "nguồn",
            "người",
            "nhân",
            "nhận",
            "nhanh",
            "nhập",
            "nhất",
            "nhiều",
            "nhỏ",
            "nhóm",
            "nhuận",
            "nhưng",
            "như",
            "nội",
            "nối",
            "nữ",
            "nửa",
            "nước",
            "ô",
            "ổ",
            "ơn",
            "phải",
            "phần",
            "phân",
            "phát",
            "phép",
            "phí",
            "phía",
            "phím",
            "phóng",
            "phông",
            "phụ",
            "phút",
            "qua",
            "quá",
            "quản",
            "quý",
            "quy",
            "ra",
            "ràng",
            "rất",
            "riêng",
            "rõ",
            "rồi",
            "rộng",
            "rỗng",
            "sai",
            "sang",
            "sao",
            "sắp",
            "sẵn",
            "sau",
            "sáu",
            "sẽ",
            "sinh",
            "so",
            "số",
            "sổ",
            "sửa",
            "sử",
            "tả",
            "tác",
            "tách",
            "tại",
            "tạm",
            "tăng",
            "tạo",
            "tập",
            "tắt",
            "tất",
            "tên",
            "tệp",
            "tháng",
            "thấp",
            "thay",
            "thẻ",
            "thêm",
            "theo",
            "thế",
            "thể",
            "thì",
            "thị",
            "thích",
            "thiết",
            "thoại",
            "thơ",
            "thời",
            "thông",
            "thống",
            "thu",
            "thư",
            "thứ",
            "thử",
            "thực",
            "thước",
            "tiền",
            "tiếp",
            "tiêu",
            "tìm",
            "tin",
            "tính",
            "toán",
            "toàn",
            "tối",
            "tôi",
            "tồn",
            "tổng",
            "tốt",
            "tra",
            "trả",
            "trái",
            "trang",
            "trạng",
            "trên",
            "triệu",
            "trong",
            "trống",
            "trợ",
            "trước",
            "trường",
            "trùng",
            "truy",
            "từ",
            "tự",
            "tuần",
            "tỷ",
            "và",
            "vào",
            "văn",
            "về",
            "vẽ",
            "vì",
            "vị",
            "việc",
            "viền",
            "viết",
            "việt",
            "với",
            "vừa",
            "vùng",
            "xấu",
            "xem",
            "xếp",
            "xin",
            "xóa",
            "xoá",
            "xong",
            "xuất",
            "xuống",
            "yêu",
        ];
        WORDS.iter().copied().collect()
    })
}

fn with_user_dict<R>(f: impl FnOnce(&mut BTreeSet<String>) -> R) -> R {
    static USER_DICT: OnceLock<Mutex<BTreeSet<String>>> = OnceLock::new();
    let mutex = USER_DICT.get_or_init(|| Mutex::new(BTreeSet::new()));
    let mut guard = match mutex.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    f(&mut guard)
}

fn is_combining_mark(ch: char) -> bool {
    matches!(
        ch,
        '\u{0300}'..='\u{036f}'
            | '\u{1ab0}'..='\u{1aff}'
            | '\u{1dc0}'..='\u{1dff}'
            | '\u{20d0}'..='\u{20ff}'
            | '\u{fe20}'..='\u{fe2f}'
    )
}

fn split_tone(ch: char) -> Option<(char, char)> {
    const TABLE: &[(char, char, char)] = &[
        ('à', 'a', '\u{0300}'),
        ('á', 'a', '\u{0301}'),
        ('ả', 'a', '\u{0309}'),
        ('ã', 'a', '\u{0303}'),
        ('ạ', 'a', '\u{0323}'),
        ('À', 'A', '\u{0300}'),
        ('Á', 'A', '\u{0301}'),
        ('Ả', 'A', '\u{0309}'),
        ('Ã', 'A', '\u{0303}'),
        ('Ạ', 'A', '\u{0323}'),
        ('è', 'e', '\u{0300}'),
        ('é', 'e', '\u{0301}'),
        ('ẻ', 'e', '\u{0309}'),
        ('ẽ', 'e', '\u{0303}'),
        ('ẹ', 'e', '\u{0323}'),
        ('È', 'E', '\u{0300}'),
        ('É', 'E', '\u{0301}'),
        ('Ẻ', 'E', '\u{0309}'),
        ('Ẽ', 'E', '\u{0303}'),
        ('Ẹ', 'E', '\u{0323}'),
        ('ì', 'i', '\u{0300}'),
        ('í', 'i', '\u{0301}'),
        ('ỉ', 'i', '\u{0309}'),
        ('ĩ', 'i', '\u{0303}'),
        ('ị', 'i', '\u{0323}'),
        ('Ì', 'I', '\u{0300}'),
        ('Í', 'I', '\u{0301}'),
        ('Ỉ', 'I', '\u{0309}'),
        ('Ĩ', 'I', '\u{0303}'),
        ('Ị', 'I', '\u{0323}'),
        ('ò', 'o', '\u{0300}'),
        ('ó', 'o', '\u{0301}'),
        ('ỏ', 'o', '\u{0309}'),
        ('õ', 'o', '\u{0303}'),
        ('ọ', 'o', '\u{0323}'),
        ('Ò', 'O', '\u{0300}'),
        ('Ó', 'O', '\u{0301}'),
        ('Ỏ', 'O', '\u{0309}'),
        ('Õ', 'O', '\u{0303}'),
        ('Ọ', 'O', '\u{0323}'),
        ('ù', 'u', '\u{0300}'),
        ('ú', 'u', '\u{0301}'),
        ('ủ', 'u', '\u{0309}'),
        ('ũ', 'u', '\u{0303}'),
        ('ụ', 'u', '\u{0323}'),
        ('Ù', 'U', '\u{0300}'),
        ('Ú', 'U', '\u{0301}'),
        ('Ủ', 'U', '\u{0309}'),
        ('Ũ', 'U', '\u{0303}'),
        ('Ụ', 'U', '\u{0323}'),
        ('ỳ', 'y', '\u{0300}'),
        ('ý', 'y', '\u{0301}'),
        ('ỷ', 'y', '\u{0309}'),
        ('ỹ', 'y', '\u{0303}'),
        ('ỵ', 'y', '\u{0323}'),
        ('Ỳ', 'Y', '\u{0300}'),
        ('Ý', 'Y', '\u{0301}'),
        ('Ỷ', 'Y', '\u{0309}'),
        ('Ỹ', 'Y', '\u{0303}'),
        ('Ỵ', 'Y', '\u{0323}'),
    ];
    TABLE
        .iter()
        .find(|&&(composed, _, _)| composed == ch)
        .map(|&(_, base, tone)| (base, tone))
}

fn compose_pair(base: char, mark: char) -> Option<char> {
    let composed = match (base, mark) {
        ('a', '\u{0302}') => 'â',
        ('A', '\u{0302}') => 'Â',
        ('a', '\u{0306}') => 'ă',
        ('A', '\u{0306}') => 'Ă',
        ('e', '\u{0302}') => 'ê',
        ('E', '\u{0302}') => 'Ê',
        ('o', '\u{0302}') => 'ô',
        ('O', '\u{0302}') => 'Ô',
        ('o', '\u{031b}') => 'ơ',
        ('O', '\u{031b}') => 'Ơ',
        ('u', '\u{031b}') => 'ư',
        ('U', '\u{031b}') => 'Ư',

        ('a', '\u{0300}') => 'à',
        ('a', '\u{0301}') => 'á',
        ('a', '\u{0309}') => 'ả',
        ('a', '\u{0303}') => 'ã',
        ('a', '\u{0323}') => 'ạ',
        ('A', '\u{0300}') => 'À',
        ('A', '\u{0301}') => 'Á',
        ('A', '\u{0309}') => 'Ả',
        ('A', '\u{0303}') => 'Ã',
        ('A', '\u{0323}') => 'Ạ',

        ('ă', '\u{0300}') => 'ằ',
        ('ă', '\u{0301}') => 'ắ',
        ('ă', '\u{0309}') => 'ẳ',
        ('ă', '\u{0303}') => 'ẵ',
        ('ă', '\u{0323}') => 'ặ',
        ('Ă', '\u{0300}') => 'Ằ',
        ('Ă', '\u{0301}') => 'Ắ',
        ('Ă', '\u{0309}') => 'Ẳ',
        ('Ă', '\u{0303}') => 'Ẵ',
        ('Ă', '\u{0323}') => 'Ặ',

        ('â', '\u{0300}') => 'ầ',
        ('â', '\u{0301}') => 'ấ',
        ('â', '\u{0309}') => 'ẩ',
        ('â', '\u{0303}') => 'ẫ',
        ('â', '\u{0323}') => 'ậ',
        ('Â', '\u{0300}') => 'Ầ',
        ('Â', '\u{0301}') => 'Ấ',
        ('Â', '\u{0309}') => 'Ẩ',
        ('Â', '\u{0303}') => 'Ẫ',
        ('Â', '\u{0323}') => 'Ậ',

        ('e', '\u{0300}') => 'è',
        ('e', '\u{0301}') => 'é',
        ('e', '\u{0309}') => 'ẻ',
        ('e', '\u{0303}') => 'ẽ',
        ('e', '\u{0323}') => 'ẹ',
        ('E', '\u{0300}') => 'È',
        ('E', '\u{0301}') => 'É',
        ('E', '\u{0309}') => 'Ẻ',
        ('E', '\u{0303}') => 'Ẽ',
        ('E', '\u{0323}') => 'Ẹ',

        ('ê', '\u{0300}') => 'ề',
        ('ê', '\u{0301}') => 'ế',
        ('ê', '\u{0309}') => 'ể',
        ('ê', '\u{0303}') => 'ễ',
        ('ê', '\u{0323}') => 'ệ',
        ('Ê', '\u{0300}') => 'Ề',
        ('Ê', '\u{0301}') => 'Ế',
        ('Ê', '\u{0309}') => 'Ể',
        ('Ê', '\u{0303}') => 'Ễ',
        ('Ê', '\u{0323}') => 'Ệ',

        ('i', '\u{0300}') => 'ì',
        ('i', '\u{0301}') => 'í',
        ('i', '\u{0309}') => 'ỉ',
        ('i', '\u{0303}') => 'ĩ',
        ('i', '\u{0323}') => 'ị',
        ('I', '\u{0300}') => 'Ì',
        ('I', '\u{0301}') => 'Í',
        ('I', '\u{0309}') => 'Ỉ',
        ('I', '\u{0303}') => 'Ĩ',
        ('I', '\u{0323}') => 'Ị',

        ('o', '\u{0300}') => 'ò',
        ('o', '\u{0301}') => 'ó',
        ('o', '\u{0309}') => 'ỏ',
        ('o', '\u{0303}') => 'õ',
        ('o', '\u{0323}') => 'ọ',
        ('O', '\u{0300}') => 'Ò',
        ('O', '\u{0301}') => 'Ó',
        ('O', '\u{0309}') => 'Ỏ',
        ('O', '\u{0303}') => 'Õ',
        ('O', '\u{0323}') => 'Ọ',

        ('ô', '\u{0300}') => 'ồ',
        ('ô', '\u{0301}') => 'ố',
        ('ô', '\u{0309}') => 'ổ',
        ('ô', '\u{0303}') => 'ỗ',
        ('ô', '\u{0323}') => 'ộ',
        ('Ô', '\u{0300}') => 'Ồ',
        ('Ô', '\u{0301}') => 'Ố',
        ('Ô', '\u{0309}') => 'Ổ',
        ('Ô', '\u{0303}') => 'Ỗ',
        ('Ô', '\u{0323}') => 'Ộ',

        ('ơ', '\u{0300}') => 'ờ',
        ('ơ', '\u{0301}') => 'ớ',
        ('ơ', '\u{0309}') => 'ở',
        ('ơ', '\u{0303}') => 'ỡ',
        ('ơ', '\u{0323}') => 'ợ',
        ('Ơ', '\u{0300}') => 'Ờ',
        ('Ơ', '\u{0301}') => 'Ớ',
        ('Ơ', '\u{0309}') => 'Ở',
        ('Ơ', '\u{0303}') => 'Ỡ',
        ('Ơ', '\u{0323}') => 'Ợ',

        ('u', '\u{0300}') => 'ù',
        ('u', '\u{0301}') => 'ú',
        ('u', '\u{0309}') => 'ủ',
        ('u', '\u{0303}') => 'ũ',
        ('u', '\u{0323}') => 'ụ',
        ('U', '\u{0300}') => 'Ù',
        ('U', '\u{0301}') => 'Ú',
        ('U', '\u{0309}') => 'Ủ',
        ('U', '\u{0303}') => 'Ũ',
        ('U', '\u{0323}') => 'Ụ',

        ('ư', '\u{0300}') => 'ừ',
        ('ư', '\u{0301}') => 'ứ',
        ('ư', '\u{0309}') => 'ử',
        ('ư', '\u{0303}') => 'ữ',
        ('ư', '\u{0323}') => 'ự',
        ('Ư', '\u{0300}') => 'Ừ',
        ('Ư', '\u{0301}') => 'Ứ',
        ('Ư', '\u{0309}') => 'Ử',
        ('Ư', '\u{0303}') => 'Ữ',
        ('Ư', '\u{0323}') => 'Ự',

        ('y', '\u{0300}') => 'ỳ',
        ('y', '\u{0301}') => 'ý',
        ('y', '\u{0309}') => 'ỷ',
        ('y', '\u{0303}') => 'ỹ',
        ('y', '\u{0323}') => 'ỵ',
        ('Y', '\u{0300}') => 'Ỳ',
        ('Y', '\u{0301}') => 'Ý',
        ('Y', '\u{0309}') => 'Ỷ',
        ('Y', '\u{0303}') => 'Ỹ',
        ('Y', '\u{0323}') => 'Ỵ',

        ('c', '\u{0327}') => 'ç',
        ('C', '\u{0327}') => 'Ç',
        ('n', '\u{0303}') => 'ñ',
        ('N', '\u{0303}') => 'Ñ',
        _ => return None,
    };
    Some(composed)
}

/// Normalize Vietnamese and Latin decomposed combining sequences into NFC.
fn to_nfc(text: &str) -> String {
    if text.is_ascii() {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(mut base) = chars.next() {
        let mut marks = Vec::new();
        while let Some(&next) = chars.peek() {
            if is_combining_mark(next) {
                marks.push(next);
                chars.next();
            } else {
                break;
            }
        }
        if marks.is_empty() {
            out.push(base);
            continue;
        }
        // Apply shape modifiers before tones so NFD sequences like `e + dot_below + circumflex`
        // compose cleanly into `ệ`.
        let mut remaining = Vec::with_capacity(marks.len());
        for mark in marks {
            if matches!(mark, '\u{0302}' | '\u{0306}' | '\u{031b}' | '\u{0327}') {
                if let Some(composed) = compose_pair(base, mark) {
                    base = composed;
                } else if let Some((plain, tone)) = split_tone(base)
                    && let Some(shaped) = compose_pair(plain, mark)
                    && let Some(recomposed) = compose_pair(shaped, tone)
                {
                    base = recomposed;
                } else {
                    remaining.push(mark);
                }
            } else {
                remaining.push(mark);
            }
        }
        let mut uncomposed = Vec::new();
        for mark in remaining {
            if let Some(composed) = compose_pair(base, mark) {
                base = composed;
            } else {
                uncomposed.push(mark);
            }
        }
        out.push(base);
        for mark in uncomposed {
            out.push(mark);
        }
    }
    out
}

/// Each Vietnamese vowel with its five toned forms: huyền, sắc, hỏi, ngã, nặng.
const TONED_VOWELS: &[(char, [char; 5])] = &[
    ('a', ['à', 'á', 'ả', 'ã', 'ạ']),
    ('ă', ['ằ', 'ắ', 'ẳ', 'ẵ', 'ặ']),
    ('â', ['ầ', 'ấ', 'ẩ', 'ẫ', 'ậ']),
    ('e', ['è', 'é', 'ẻ', 'ẽ', 'ẹ']),
    ('ê', ['ề', 'ế', 'ể', 'ễ', 'ệ']),
    ('i', ['ì', 'í', 'ỉ', 'ĩ', 'ị']),
    ('o', ['ò', 'ó', 'ỏ', 'õ', 'ọ']),
    ('ô', ['ồ', 'ố', 'ổ', 'ỗ', 'ộ']),
    ('ơ', ['ờ', 'ớ', 'ở', 'ỡ', 'ợ']),
    ('u', ['ù', 'ú', 'ủ', 'ũ', 'ụ']),
    ('ư', ['ừ', 'ứ', 'ử', 'ữ', 'ự']),
    ('y', ['ỳ', 'ý', 'ỷ', 'ỹ', 'ỵ']),
];

/// The untoned letter and the tone (1 huyền … 5 nặng, 0 none) of one lowercase letter.
fn untone(ch: char) -> (char, u8) {
    for (base, forms) in TONED_VOWELS {
        if let Some(i) = forms.iter().position(|f| *f == ch) {
            return (*base, i as u8 + 1);
        }
    }
    (ch, 0)
}

const VI_INITIALS: &[&str] = &[
    "ngh", "ng", "nh", "ch", "gh", "gi", "kh", "ph", "qu", "th", "tr", "b", "c", "d", "đ", "g",
    "h", "k", "l", "m", "n", "p", "r", "s", "t", "v", "x",
];

/// Untoned rhymes, with the medial o/u where it is written.
const VI_RHYMES: &[&str] = &[
    "a", "ai", "ao", "au", "ay", "am", "an", "ang", "anh", "ap", "at", "ac", "ach", "ăm", "ăn",
    "ăng", "ăp", "ăt", "ăc", "âm", "ân", "âng", "âp", "ât", "âc", "âu", "ây", "e", "eo", "em",
    "en", "eng", "ep", "et", "ec", "ê", "êu", "êm", "ên", "ênh", "êp", "êt", "êch", "i", "ia",
    "iu", "im", "in", "inh", "ip", "it", "ich", "iêm", "iên", "iêng", "iêp", "iêt", "iêc", "iêu",
    "yêm", "yên", "yêng", "yêt", "yêu", "o", "oi", "om", "on", "ong", "op", "ot", "oc", "oong",
    "ooc", "ô", "ôi", "ôm", "ôn", "ông", "ôp", "ôt", "ôc", "ơ", "ơi", "ơm", "ơn", "ơp", "ơt", "u",
    "ua", "ui", "um", "un", "ung", "up", "ut", "uc", "uôi", "uôm", "uôn", "uông", "uôt", "uôc",
    "ư", "ưa", "ưi", "ưu", "ưm", "ưn", "ưng", "ưt", "ưc", "ươi", "ươu", "ươm", "ươn", "ương",
    "ươp", "ươt", "ươc", "y", "oa", "oai", "oay", "oan", "oang", "oanh", "oam", "oap", "oat",
    "oac", "oach", "oao", "oăn", "oăng", "oăm", "oăt", "oăc", "oe", "oeo", "oen", "oem", "oet",
    "uân", "uâng", "uât", "uây", "uê", "uên", "uênh", "uêch", "uy", "uya", "uyu", "uyn", "uynh",
    "uyt", "uych", "uyên", "uyêt", "uơ",
];

fn front_vowel(rhyme: &str) -> bool {
    rhyme.starts_with(['i', 'e', 'ê', 'y'])
}

fn rhyme_fits(initial: &str, rhyme: &str) -> bool {
    match initial {
        // `gì`, `gia`, `giếng`: the i of gi doubles as the rhyme's own i.
        "gi" => {
            rhyme.is_empty()
                || VI_RHYMES.contains(&rhyme)
                || VI_RHYMES.contains(&format!("i{rhyme}").as_str())
        }
        // `qua`, `quốc`, `quyên`: the u of qu is the medial, so the rhyme carries none.
        "qu" => VI_RHYMES.contains(&rhyme) && !rhyme.starts_with(['u', 'ư', 'o']),
        "k" | "gh" | "ngh" => VI_RHYMES.contains(&rhyme) && front_vowel(rhyme),
        "c" => VI_RHYMES.contains(&rhyme) && !front_vowel(rhyme),
        "g" | "ng" => VI_RHYMES.contains(&rhyme) && !rhyme.starts_with(['i', 'e', 'ê']),
        _ => VI_RHYMES.contains(&rhyme),
    }
}

/// Whether `word` is a well-formed Vietnamese syllable: a valid initial and rhyme, at most one
/// tone, a stop-final rhyme only with sắc or nặng, and the c/k, g/gh and ng/ngh spelling rules.
fn vi_syllable_ok(word: &str) -> bool {
    let lower = word.to_lowercase();
    let mut tone = 0u8;
    let mut plain = String::with_capacity(lower.len());
    for ch in lower.chars() {
        let (base, t) = untone(ch);
        if t != 0 {
            if tone != 0 {
                return false;
            }
            tone = t;
        }
        plain.push(base);
    }
    if !plain
        .chars()
        .all(|c| c.is_ascii_lowercase() || "ăâêôơưđ".contains(c))
    {
        return false;
    }
    let stop_ok = |rhyme: &str| {
        !(rhyme.ends_with('c')
            || rhyme.ends_with("ch")
            || rhyme.ends_with('p')
            || rhyme.ends_with('t'))
            || tone == 2
            || tone == 5
    };
    // Try the longest initial first, then shorter ones (`gi` + `n` and `g` + `in` both spell gìn).
    let mut candidates: Vec<&str> = VI_INITIALS
        .iter()
        .copied()
        .filter(|i| plain.starts_with(i))
        .collect();
    candidates.push("");
    candidates.into_iter().any(|initial| {
        let rhyme = &plain[initial.len()..];
        (!rhyme.is_empty() || initial == "gi") && rhyme_fits(initial, rhyme) && stop_ok(rhyme)
    })
}

/// The word with its toned vowel given each other tone, and with the tone removed.
fn tone_variants(word: &str) -> Vec<String> {
    let chars: Vec<char> = word.chars().collect();
    let mut out = Vec::new();
    for (i, ch) in chars.iter().enumerate() {
        let (base, _) = untone(*ch);
        if let Some((_, forms)) = TONED_VOWELS.iter().find(|(b, _)| *b == base) {
            for form in forms.iter().copied().chain(std::iter::once(base)) {
                if form != *ch {
                    let mut v = chars.clone();
                    if let Some(slot) = v.get_mut(i) {
                        *slot = form;
                    }
                    out.push(v.into_iter().collect());
                }
            }
        }
    }
    out
}

fn known_word(word_nfc: &str, kind: DictKind) -> bool {
    let lower = word_nfc.to_lowercase();
    if with_user_dict(|dict| dict.contains(&lower)) {
        return true;
    }
    // Vietnamese is checked by syllable structure, so names (Nguyễn, Minh) and words missing
    // from the word list are accepted when well formed, and ill-formed syllables are reported
    // whether or not they are capitalised.
    if matches!(kind, DictKind::Vietnamese | DictKind::Both)
        && (vi_dict().contains(lower.as_str()) || vi_syllable_ok(&lower))
    {
        return true;
    }
    if matches!(kind, DictKind::English | DictKind::Both) {
        let dict = en_dict();
        if dict.contains(lower.as_str()) {
            return true;
        }
        for suf in ["s", "es", "ed", "ing", "ly", "er", "ers", "'s"] {
            if let Some(stem) = lower.strip_suffix(suf)
                && stem.len() > 2
                && (dict.contains(stem) || dict.contains(format!("{stem}e").as_str()))
            {
                return true;
            }
        }
        if let Some(stem) = lower.strip_suffix("ies")
            && stem.len() > 1
            && dict.contains(format!("{stem}y").as_str())
        {
            return true;
        }
    }
    false
}

fn edits1(word: &str) -> Vec<String> {
    if word.chars().count() > MAX_SUGGEST_LEN {
        return Vec::new();
    }
    let chars: Vec<char> = word.chars().collect();
    let mut out = Vec::new();
    let letters = "abcdefghijklmnopqrstuvwxyz";
    for i in 0..=chars.len() {
        if i < chars.len() {
            let mut deleted = String::with_capacity(word.len());
            for (j, &ch) in chars.iter().enumerate() {
                if j != i {
                    deleted.push(ch);
                }
            }
            out.push(deleted);

            if i + 1 < chars.len() {
                let mut transposed = chars.clone();
                transposed.swap(i, i + 1);
                out.push(transposed.into_iter().collect());
            }

            for c in letters.chars() {
                let mut replaced = chars.clone();
                if let Some(slot) = replaced.get_mut(i) {
                    *slot = c;
                }
                out.push(replaced.into_iter().collect());
            }
        }
        for c in letters.chars() {
            let mut inserted = Vec::with_capacity(chars.len() + 1);
            inserted.extend_from_slice(chars.get(..i).unwrap_or(&[]));
            inserted.push(c);
            inserted.extend_from_slice(chars.get(i..).unwrap_or(&[]));
            out.push(inserted.into_iter().collect());
        }
    }
    out
}

fn suggestions(word_nfc: &str, kind: DictKind) -> Vec<String> {
    let lower = word_nfc.to_lowercase();
    let mut candidates = edits1(&lower);
    if !matches!(kind, DictKind::English) {
        candidates.extend(tone_variants(&lower));
    }
    let mut out: Vec<String> = candidates
        .into_iter()
        .filter(|candidate| known_word(candidate, kind))
        .collect();
    out.sort();
    out.dedup();
    // Words from a word list come before those accepted only as well-formed syllables.
    out.sort_by_key(|c| !(vi_dict().contains(c.as_str()) || en_dict().contains(c.as_str())));
    out.truncate(6);

    let capitalized = word_nfc.chars().next().is_some_and(char::is_uppercase);
    out.into_iter()
        .map(|candidate| {
            if capitalized {
                let mut chars = candidate.chars();
                chars
                    .next()
                    .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
                    .unwrap_or(candidate)
            } else {
                candidate
            }
        })
        .collect()
}

fn is_word_char(ch: char) -> bool {
    // Combining marks belong to the letter before them, so a stray tone mark stays in its word
    // and is checked with it.
    ch.is_alphabetic()
        || ch == '\''
        || matches!(
            ch,
            '\u{300}'..='\u{36f}'
                | '\u{1ab0}'..='\u{1aff}'
                | '\u{1dc0}'..='\u{1dff}'
                | '\u{20d0}'..='\u{20ff}'
                | '\u{fe20}'..='\u{fe2f}'
        )
}

fn replace_word(text: &str, from: &str, to: &str, replace_all: bool) -> (String, usize) {
    if from.is_empty() {
        return (text.to_owned(), 0);
    }
    let whole_word = from.chars().all(is_word_char);
    let mut out = String::with_capacity(text.len());
    let mut count = 0usize;
    let mut idx = 0usize;
    while idx < text.len() {
        let rest = text.get(idx..).unwrap_or("");
        if rest.starts_with(from) {
            let boundary_before = text
                .get(..idx)
                .and_then(|s| s.chars().next_back())
                .is_none_or(|c| !is_word_char(c));
            let after_idx = idx + from.len();
            let boundary_after = text
                .get(after_idx..)
                .and_then(|s| s.chars().next())
                .is_none_or(|c| !is_word_char(c));
            if !whole_word || (boundary_before && boundary_after) {
                out.push_str(to);
                count = count.saturating_add(1);
                idx = after_idx;
                if !replace_all {
                    out.push_str(text.get(idx..).unwrap_or(""));
                    break;
                }
                continue;
            }
        }
        if let Some(ch) = rest.chars().next() {
            out.push(ch);
            idx += ch.len_utf8();
        } else {
            break;
        }
    }
    (out, count)
}

/// The misspelt words of a sheet's text cells in reading order, each with its cell and up to
/// a few suggestions: what the Spelling dialog walks through.
pub fn spelling_issues(
    sheet: &vietcell_model::sheet::Sheet,
    range: Option<vietcell_core::addr::RangeAddr>,
    language: &str,
    limit: usize,
) -> Vec<(CellAddr, String, Vec<String>)> {
    let Some(dict_kind) = resolve_dictionary(language) else {
        return Vec::new();
    };
    let mut cells: Vec<(CellAddr, &str)> = sheet
        .cells
        .iter()
        .filter(|(addr, _)| range.is_none_or(|area| area.contains(*addr)))
        .filter_map(|(addr, cell)| match &cell.content {
            CellContent::Value(Value::Text(text)) => Some((addr, text.as_str())),
            _ => None,
        })
        .collect();
    cells.sort_by_key(|(addr, _)| (addr.row(), addr.column()));
    let mut issues = Vec::new();
    for (addr, text) in cells {
        let normalized = to_nfc(text);
        for token in normalized.split(|ch: char| !is_word_char(ch)) {
            let word = token.trim_matches('\'');
            if word.chars().count() < 2 || word.chars().all(char::is_uppercase) {
                continue;
            }
            if !known_word(word, dict_kind) {
                issues.push((addr, word.to_owned(), suggestions(word, dict_kind)));
                if issues.len() >= limit {
                    return issues;
                }
            }
        }
    }
    issues
}

fn spelling(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let language = p.text("language").map(|v| v.value()).unwrap_or("");
    let Some(dict_kind) = resolve_dictionary(language) else {
        return Outcome::failed_with(
            t!("No dictionary is available for {language}"),
            [("language", language.trim().to_owned())],
        );
    };

    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };

    let sheet_param = p.text("sheet").map(|v| v.value().trim()).unwrap_or("");
    let target_sheet_name = if sheet_param.is_empty() {
        selection.sheet.as_str()
    } else {
        sheet_param
    };
    let Some(sheet) = book.sheet_named(target_sheet_name) else {
        return Outcome::failed(t!("There is no sheet with that name"));
    };

    let filter_range = if supplied(p, "range") {
        match p.range("range") {
            Ok(r) => Some(r.value()),
            Err(e) => return Outcome::failed(e.to_string()),
        }
    } else {
        None
    };

    if filter_range.is_none() && sheet.cells.used_range().is_none() {
        return Outcome::DoneWithContext {
            message: t!("No spelling issues were found"),
            arguments: Vec::new(),
            warnings: Vec::new(),
        };
    }

    let mut cells: Vec<(CellAddr, &str)> = sheet
        .cells
        .iter()
        .filter(|(addr, _)| filter_range.is_none_or(|area| area.contains(*addr)))
        .filter_map(|(addr, cell)| match &cell.content {
            CellContent::Value(Value::Text(text)) => Some((addr, text.as_str())),
            _ => None,
        })
        .collect();
    cells.sort_by_key(|(addr, _)| (addr.row(), addr.column()));

    let mut issues = Vec::new();
    let mut truncated = false;
    'cells: for (addr, text) in cells {
        let normalized = to_nfc(text);
        for token in normalized.split(|ch: char| !is_word_char(ch)) {
            let word = token.trim_matches('\'');
            if word.chars().count() < 2 || word.chars().all(char::is_uppercase) {
                continue;
            }
            if !known_word(word, dict_kind) {
                let suggs = suggestions(word, dict_kind);
                let formatted = if suggs.is_empty() {
                    format!("{}: {word}", addr.to_a1())
                } else {
                    format!("{}: {word} ({})", addr.to_a1(), suggs.join(", "))
                };
                issues.push(formatted);
                if issues.len() >= MAX_SPELLING_ISSUES {
                    truncated = true;
                    break 'cells;
                }
            }
        }
    }

    if issues.is_empty() {
        return Outcome::DoneWithContext {
            message: t!("No spelling issues were found"),
            arguments: Vec::new(),
            warnings: Vec::new(),
        };
    }

    let mut warnings = Vec::new();
    if truncated {
        warnings.push(outcome::Warning::about(
            t!("Spelling check stopped after the issue limit"),
            MAX_SPELLING_ISSUES.to_string(),
        ));
    }

    Outcome::DoneWithContext {
        message: t!("Spelling issues ({count}): {issues}"),
        arguments: vec![
            ("count", issues.len().to_string()),
            ("issues", issues.join("; ")),
        ],
        warnings,
    }
}

fn add_to_dictionary(_: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let raw = match p.text("word") {
        Ok(v) => v.value(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let word = to_nfc(raw.trim());
    if word.is_empty()
        || word.chars().count() > MAX_USER_WORD_LEN
        || word.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return Outcome::failed(t!("Enter a single word of up to 128 characters"));
    }

    let key = word.to_lowercase();
    with_user_dict(|dict| {
        dict.insert(key);
    });

    Outcome::DoneWithContext {
        message: t!("Added {word} to the user dictionary"),
        arguments: vec![("word", word)],
        warnings: Vec::new(),
    }
}

fn change_spelling(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let from_raw = match p.text("from") {
        Ok(v) => v.value(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let to_raw = match p.text("to") {
        Ok(v) => v.value(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let from = to_nfc(from_raw);
    let to = to_nfc(to_raw);
    if from.is_empty() || from.chars().count() > 32_767 || to.chars().count() > 32_767 {
        return Outcome::failed(t!("Enter a word and replacement of up to 32767 characters"));
    }
    let replace_all = p.logical("all").is_ok_and(|v| v.value());

    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let target_cell = if supplied(p, "cell") {
        match p.cell("cell") {
            Ok(c) => c.value(),
            Err(e) => return Outcome::failed(e.to_string()),
        }
    } else {
        selection.active_cell
    };

    let Some(book) = w
        .content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(sheet) = book.sheet_named(&selection.sheet) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let sheet_id = sheet.id();

    let mut total_replacements = 0usize;
    let mut updates = Vec::new();

    if replace_all {
        let mut entries: Vec<(CellAddr, &vietcell_model::cells::Cell)> = sheet
            .cells
            .iter()
            .filter(|(_, c)| matches!(c.content, CellContent::Value(Value::Text(_))))
            .collect();
        entries.sort_by_key(|(addr, _)| (addr.row(), addr.column()));

        for (addr, cell) in entries {
            let CellContent::Value(Value::Text(text)) = &cell.content else {
                continue;
            };
            let normalized = to_nfc(text);
            let (replaced, count) = replace_word(&normalized, &from, &to, true);
            if count == 0 || replaced == *text {
                continue;
            }
            let new_value = Value::text(&replaced);
            if let Err(outcome) = super::controls::check_cell_write(sheet, addr, &new_value) {
                return outcome;
            }
            let mut updated = match cell.try_clone() {
                Ok(c) => c,
                Err(e) => return Outcome::failed(e.to_string()),
            };
            updated.content = CellContent::Value(new_value);
            updates.push((addr, updated));
            total_replacements = total_replacements.saturating_add(count);
            if updates.len() > MAX_REPLACE_CELLS {
                return Outcome::failed(t!(
                    "Enter a word and replacement of up to 32767 characters"
                ));
            }
        }
    } else {
        let cell = sheet.cells.get(target_cell);
        let CellContent::Value(Value::Text(text)) = &cell.content else {
            return Outcome::failed(t!("The selected cell does not contain editable text"));
        };
        let normalized = to_nfc(text);
        let (replaced, count) = replace_word(&normalized, &from, &to, false);
        if count == 0 {
            return Outcome::failed_with(t!("No occurrence of {word} was found"), [("word", from)]);
        }
        let new_value = Value::text(&replaced);
        if let Err(outcome) = super::controls::check_cell_write(sheet, target_cell, &new_value) {
            return outcome;
        }
        let mut updated = match cell.try_clone() {
            Ok(c) => c,
            Err(e) => return Outcome::failed(e.to_string()),
        };
        updated.content = CellContent::Value(new_value);
        updates.push((target_cell, updated));
        total_replacements = count;
    }

    if updates.is_empty() {
        return Outcome::failed_with(t!("No occurrence of {word} was found"), [("word", from)]);
    }

    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Err(e) = sheet.cells.write_batch(updates) {
        return Outcome::failed(e.to_string());
    }

    Outcome::DoneWithContext {
        message: t!("Replaced {count} occurrence(s) of {from} with {to}"),
        arguments: vec![
            ("count", total_replacements.to_string()),
            ("from", from),
            ("to", to),
        ],
        warnings: Vec::new(),
    }
}

fn workbook_statistics(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    let Some(selection) = w.selection() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(sheet) = book.sheet_named(&selection.sheet) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    let end_of_sheet = sheet
        .cells
        .used_range()
        .and_then(|used| CellAddr::new(used.bottom, used.right).ok())
        .map(|addr| addr.to_a1())
        .unwrap_or_default();
    let sheet_cells = sheet
        .cells
        .iter()
        .filter(|(_, cell)| !cell.is_blank_value())
        .count();
    let sheet_formulas = sheet
        .cells
        .iter()
        .filter(|(_, cell)| matches!(cell.content, CellContent::Formula { .. }))
        .count();
    let sheet_tables = sheet.tables.len();
    let sheet_comments = sheet.notes.len().saturating_add(sheet.threads.len());

    let wb_sheets = book.sheets().len();
    let wb_cells: usize = book
        .sheets()
        .iter()
        .map(|s| s.cells.iter().filter(|(_, c)| !c.is_blank_value()).count())
        .sum();
    let wb_tables: usize = book.sheets().iter().map(|s| s.tables.len()).sum();
    let wb_names = book.names.len();

    Outcome::DoneWithContext {
        message: t!(
            "Sheet {sheet}: end {endOfSheet}, cells {cellsWithData}, tables {tables}, formulas {formulas}, charts {charts}, comments {comments}. Workbook: sheets {workbookSheets}, cells {workbookCells}, tables {workbookTables}, charts {workbookCharts}, names {names}."
        ),
        arguments: vec![
            ("sheet", sheet.name().to_owned()),
            ("endOfSheet", end_of_sheet),
            ("cellsWithData", sheet_cells.to_string()),
            ("tables", sheet_tables.to_string()),
            ("formulas", sheet_formulas.to_string()),
            (
                "charts",
                super::charts::charts_for_sheet(book, sheet.name())
                    .len()
                    .to_string(),
            ),
            ("comments", sheet_comments.to_string()),
            ("workbookSheets", wb_sheets.to_string()),
            ("workbookCells", wb_cells.to_string()),
            ("workbookTables", wb_tables.to_string()),
            (
                "workbookCharts",
                book.sheets()
                    .iter()
                    .map(|s| super::charts::charts_for_sheet(book, s.name()).len())
                    .sum::<usize>()
                    .to_string(),
            ),
            ("names", wb_names.to_string()),
        ],
        warnings: Vec::new(),
    }
}

fn is_default_sheet_name(name: &str) -> bool {
    let check_digits = |rest: &str| {
        let trimmed = rest.trim_start();
        trimmed.is_empty() || trimmed.chars().all(|c| c.is_ascii_digit())
    };
    name.strip_prefix("Sheet").is_some_and(check_digits)
        || name.strip_prefix("Trang").is_some_and(check_digits)
}

fn check_accessibility(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    let Some(book) = w
        .content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };

    let mut flagged_sheets = Vec::new();
    let mut truncated = false;

    for sheet in book.sheets() {
        if is_default_sheet_name(sheet.name()) {
            flagged_sheets.push(sheet.name().to_owned());
            if flagged_sheets.len() >= MAX_A11Y_ISSUES {
                truncated = true;
                break;
            }
        }
    }

    if flagged_sheets.is_empty() {
        return Outcome::DoneWithContext {
            message: t!("No accessibility issues were found"),
            arguments: Vec::new(),
            warnings: Vec::new(),
        };
    }

    let mut warnings = Vec::new();
    if truncated {
        warnings.push(outcome::Warning::about(
            t!("Accessibility check stopped after the issue limit"),
            MAX_A11Y_ISSUES.to_string(),
        ));
    }

    Outcome::DoneWithContext {
        message: t!("Accessibility issues ({count}): default sheet name ({sheets})"),
        arguments: vec![
            ("count", flagged_sheets.len().to_string()),
            ("sheets", flagged_sheets.join(", ")),
        ],
        warnings,
    }
}

/// Register spelling, workbook statistics, and accessibility check commands.
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    let specs = [
        CommandSpec {
            id: CommandId::new("review.spelling").map_err(|e| RegistryError::InvalidAlias {
                reason: e.to_string(),
            })?,
            label: t!("Spelling"),
            description: t!("Check spelling in text cells"),
            menu: None,
            shortcut: Some(Shortcut::new(false, false, false, "F7")),
            params: SPELLING_PARAMS,
            enabled: spec::needs_document,
            undo: Undo::ViewOnly,
            recording: Recording::Recordable,
            run: spelling,
        },
        CommandSpec {
            id: CommandId::new("review.addToDictionary").map_err(|e| {
                RegistryError::InvalidAlias {
                    reason: e.to_string(),
                }
            })?,
            label: t!("Add to dictionary"),
            description: t!("Add a word to the user dictionary"),
            menu: None,
            shortcut: None,
            params: ADD_WORD_PARAMS,
            enabled: spec::needs_document,
            undo: Undo::ViewOnly,
            recording: Recording::Recordable,
            run: add_to_dictionary,
        },
        CommandSpec {
            id: CommandId::new("review.changeSpelling").map_err(|e| {
                RegistryError::InvalidAlias {
                    reason: e.to_string(),
                }
            })?,
            label: t!("Change spelling"),
            description: t!("Replace a misspelled word in one cell or the active sheet"),
            menu: None,
            shortcut: None,
            params: CHANGE_SPELLING_PARAMS,
            enabled: spec::needs_document,
            undo: Undo::Undoable,
            recording: Recording::Recordable,
            run: change_spelling,
        },
        CommandSpec {
            id: CommandId::new("review.workbookStatistics").map_err(|e| {
                RegistryError::InvalidAlias {
                    reason: e.to_string(),
                }
            })?,
            label: t!("Workbook statistics"),
            description: t!("Show summary counts for the active sheet and workbook"),
            menu: None,
            shortcut: None,
            params: &[],
            enabled: spec::needs_document,
            undo: Undo::ViewOnly,
            recording: Recording::Recordable,
            run: workbook_statistics,
        },
        CommandSpec {
            id: CommandId::new("review.checkAccessibility").map_err(|e| {
                RegistryError::InvalidAlias {
                    reason: e.to_string(),
                }
            })?,
            label: t!("Check accessibility"),
            description: t!("Check the workbook for accessibility issues"),
            menu: None,
            shortcut: None,
            params: &[],
            enabled: spec::needs_document,
            undo: Undo::ViewOnly,
            recording: Recording::Recordable,
            run: check_accessibility,
        },
    ];
    registry.register_all(specs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nfc_normalizes_vietnamese_combining_sequences() {
        assert_eq!(to_nfc("cha\u{0300}o"), "chào");
        assert_eq!(to_nfc("Vie\u{0323}\u{0302}t"), "Việt");
        assert_eq!(to_nfc("Vie\u{0302}\u{0323}t"), "Việt");
        assert_eq!(to_nfc("Đa\u{0300} Na\u{0306}\u{0303}ng"), "Đà Nẵng");
    }

    #[test]
    fn edits1_is_capped_for_very_long_words() {
        assert_eq!(edits1("helo").len(), 54 * 4 + 25);
        assert!(edits1(&"a".repeat(MAX_SUGGEST_LEN + 1)).is_empty());
    }

    #[test]
    fn default_sheet_names_are_detected_precisely() {
        assert!(is_default_sheet_name("Sheet1"));
        assert!(is_default_sheet_name("Trang 1"));
        assert!(is_default_sheet_name("Trang 12"));
        assert!(!is_default_sheet_name("Báo cáo Q1"));
        assert!(!is_default_sheet_name("Trang chủ"));
        assert!(!is_default_sheet_name("Doanh thu"));
    }
}
