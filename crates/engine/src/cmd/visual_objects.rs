//! Visual object commands (`object.insertImage`, `object.insertTextBox`, `object.insertShape`,
//! `object.insertWordArt`, `object.insertIcon`, `object.insertSmartChip`, `object.update`,
//! `object.delete`), equation (`insert.equation`), and header/footer (`page.setHeaderFooter`).

use super::*;
use crate::cmd::charts::{load_json_name, store_json_name};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Read;
use vietcell_i18n::t;
use vietcell_model::Workbook;

const OBJECTS_NAME: &str = "_vc_objects";
const MAX_IMAGE_BYTES: u64 = 20 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VisualObject {
    pub id: String,
    pub kind: String,
    pub subtype: String,
    pub sheet: String,
    pub anchor: String,
    pub width: f64,
    pub height: f64,
    pub text: String,
    pub alt_text: String,
    #[serde(default)]
    pub extra: String,
    #[serde(default)]
    pub revision: u64,
}

pub fn objects_for_sheet(book: &Workbook, sheet_name: &str) -> Vec<VisualObject> {
    let Some(entry) = book
        .names
        .iter()
        .find(|n| n.scope.is_none() && n.name.eq_ignore_ascii_case(OBJECTS_NAME))
    else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<VisualObject>>(&entry.formula)
        .unwrap_or_default()
        .into_iter()
        .filter(|o| o.sheet == sheet_name)
        .collect()
}

fn document(state: State) -> Enabled {
    if state.has_document {
        Enabled::Yes
    } else {
        Enabled::No {
            reason: t!("No workbook is open"),
        }
    }
}

fn supplied(p: &ValidatedParams, name: &str) -> bool {
    !p.defaults().iter().any(|d| d.name == name)
}

fn next_object_id(objects: &[VisualObject], prefix: &str) -> String {
    let max_num = objects
        .iter()
        .filter_map(|o| o.id.strip_prefix(prefix))
        .filter_map(|s| s.parse::<u64>().ok())
        .max()
        .unwrap_or(0);
    format!("{prefix}{}", max_num.saturating_add(1))
}

pub(crate) fn detect_image_format(header: &[u8]) -> Option<&'static str> {
    if header.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) {
        return Some("png");
    }
    if header.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some("jpeg");
    }
    if header.starts_with(b"GIF87a") || header.starts_with(b"GIF89a") {
        return Some("gif");
    }
    None
}

fn normalize_shape_kind(raw: &str) -> Option<&'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "rectangle" | "rect" => Some("rectangle"),
        "roundedrectangle" | "rounded_rectangle" | "roundrect" => Some("roundedRectangle"),
        "oval" | "ellipse" => Some("oval"),
        "circle" => Some("circle"),
        "triangle" => Some("triangle"),
        "diamond" => Some("diamond"),
        "arrow" | "rightarrow" => Some("arrow"),
        "line" => Some("line"),
        "star" => Some("star"),
        "pentagon" => Some("pentagon"),
        "hexagon" => Some("hexagon"),
        "callout" => Some("callout"),
        "heart" => Some("heart"),
        "plus" => Some("plus"),
        "cloud" => Some("cloud"),
        _ => None,
    }
}

fn normalize_chip_kind(raw: &str) -> Option<&'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "person" => Some("person"),
        "file" => Some("file"),
        "date" => Some("date"),
        "place" => Some("place"),
        "stock" => Some("stock"),
        "currency" => Some("currency"),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
fn insert_object(
    w: &mut dyn Workspace,
    prefix: &str,
    kind: &str,
    subtype: &str,
    anchor_override: &str,
    width: f64,
    height: f64,
    text: String,
    alt_text: String,
    extra: String,
) -> Outcome {
    if width <= 0.0 || height <= 0.0 || !width.is_finite() || !height.is_finite() {
        return Outcome::failed("Kích thước đối tượng phải lớn hơn 0");
    }
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let anchor = if anchor_override.trim().is_empty() {
        selection.active_cell.to_a1()
    } else {
        anchor_override.trim().to_owned()
    };

    let mut objects: Vec<VisualObject> = load_json_name(book, OBJECTS_NAME);
    let id = next_object_id(&objects, prefix);
    objects.push(VisualObject {
        id,
        kind: kind.to_owned(),
        subtype: subtype.to_owned(),
        sheet: selection.sheet,
        anchor,
        width,
        height,
        text,
        alt_text,
        extra,
        revision: 1,
    });
    if let Err(outcome) = store_json_name(book, OBJECTS_NAME, &objects) {
        return outcome;
    }
    Outcome::Done
}

fn insert_image(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let path = match p.text("path") {
        Ok(v) => v.value().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let anchor = p
        .text("anchor")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();
    let alt_text = p
        .text("altText")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();
    let width = p.number("width").map(|v| v.value()).unwrap_or(200.0);
    let height = p.number("height").map(|v| v.value()).unwrap_or(150.0);

    let meta = match std::fs::metadata(&path) {
        Ok(m) => m,
        Err(_) => return Outcome::failed("Không thể đọc tệp ảnh"),
    };
    if meta.len() > MAX_IMAGE_BYTES {
        return Outcome::failed("Kích thước ảnh vượt quá giới hạn cho phép (20 MB)");
    }

    let mut file = match File::open(&path) {
        Ok(f) => f,
        Err(_) => return Outcome::failed("Không thể đọc tệp ảnh"),
    };
    let mut header = [0u8; 16];
    let read_n = match file.read(&mut header) {
        Ok(n) => n,
        Err(_) => return Outcome::failed("Không thể đọc tệp ảnh"),
    };
    let Some(header_slice) = header.get(..read_n) else {
        return Outcome::failed("Tệp không phải ảnh hợp lệ (PNG, JPEG hoặc GIF)");
    };
    let Some(fmt) = detect_image_format(header_slice) else {
        return Outcome::failed("Tệp không phải ảnh hợp lệ (PNG, JPEG hoặc GIF)");
    };

    insert_object(
        w,
        "img",
        "image",
        fmt,
        &anchor,
        width,
        height,
        path,
        alt_text,
        format!("bytes:{}", meta.len()),
    )
}

fn insert_textbox(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let text = match p.text("text") {
        Ok(v) => v.value().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let anchor = p
        .text("anchor")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();
    let alt_text = p
        .text("altText")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();
    let width = p.number("width").map(|v| v.value()).unwrap_or(180.0);
    let height = p.number("height").map(|v| v.value()).unwrap_or(80.0);

    insert_object(
        w,
        "textbox",
        "textbox",
        "textbox",
        &anchor,
        width,
        height,
        text,
        alt_text,
        String::new(),
    )
}

fn insert_shape(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let raw_kind = match p.text("kind") {
        Ok(v) => v.value().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let Some(kind) = normalize_shape_kind(&raw_kind) else {
        return Outcome::failed("Loại hình khối không được hỗ trợ");
    };
    let anchor = p
        .text("anchor")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();
    let text = p
        .text("text")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();
    let alt_text = p
        .text("altText")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();
    let width = p.number("width").map(|v| v.value()).unwrap_or(100.0);
    let height = p.number("height").map(|v| v.value()).unwrap_or(50.0);

    insert_object(
        w,
        "shape",
        "shape",
        kind,
        &anchor,
        width,
        height,
        text,
        alt_text,
        String::new(),
    )
}

fn insert_wordart(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let text = match p.text("text") {
        Ok(v) => v.value().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    if text.trim().is_empty() {
        return Outcome::failed("Nội dung WordArt không được để trống");
    }
    let style = p
        .text("style")
        .map(|v| v.value().to_owned())
        .unwrap_or_else(|_| "classic".into());
    let anchor = p
        .text("anchor")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();
    let width = p.number("width").map(|v| v.value()).unwrap_or(240.0);
    let height = p.number("height").map(|v| v.value()).unwrap_or(80.0);

    insert_object(
        w,
        "wordart",
        "wordart",
        &style,
        &anchor,
        width,
        height,
        text,
        String::new(),
        String::new(),
    )
}

fn insert_icon(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let name = match p.text("name") {
        Ok(v) => v.value().trim().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    if name.is_empty() {
        return Outcome::failed("Tên biểu tượng không được để trống");
    }
    let anchor = p
        .text("anchor")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();
    let color = p
        .text("color")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();
    let width = p.number("width").map(|v| v.value()).unwrap_or(48.0);
    let height = p.number("height").map(|v| v.value()).unwrap_or(48.0);

    insert_object(
        w,
        "icon",
        "icon",
        &name,
        &anchor,
        width,
        height,
        String::new(),
        name.clone(),
        color,
    )
}

fn insert_smart_chip(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let raw_kind = match p.text("kind") {
        Ok(v) => v.value().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let Some(kind) = normalize_chip_kind(&raw_kind) else {
        return Outcome::failed("Loại thẻ thông minh không được hỗ trợ");
    };
    let label = match p.text("label") {
        Ok(v) => v.value().trim().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    if label.is_empty() {
        return Outcome::failed("Nhãn thẻ thông minh không được để trống");
    }
    let target = p
        .text("target")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();
    let anchor = p
        .text("anchor")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();

    insert_object(
        w,
        "chip",
        "smartChip",
        kind,
        &anchor,
        140.0,
        28.0,
        label,
        String::new(),
        target,
    )
}

fn update_object(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let id = match p.text("id") {
        Ok(v) => v.value().trim().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };

    let mut objects: Vec<VisualObject> = load_json_name(book, OBJECTS_NAME);
    let Some(pos) = objects.iter().position(|o| o.id == id) else {
        return Outcome::failed("Không tìm thấy đối tượng");
    };
    let Some(mut obj) = objects.get(pos).cloned() else {
        return Outcome::failed("Không tìm thấy đối tượng");
    };

    if supplied(p, "anchor")
        && let Ok(cell) = p.cell("anchor")
    {
        obj.anchor = cell.value().to_a1();
    }
    if supplied(p, "width")
        && let Ok(w_val) = p.number("width")
    {
        let width = w_val.value();
        if width <= 0.0 || !width.is_finite() {
            return Outcome::failed("Chiều rộng đối tượng phải lớn hơn 0");
        }
        obj.width = width;
    }
    if supplied(p, "height")
        && let Ok(h_val) = p.number("height")
    {
        let height = h_val.value();
        if height <= 0.0 || !height.is_finite() {
            return Outcome::failed("Chiều cao đối tượng phải lớn hơn 0");
        }
        obj.height = height;
    }
    if supplied(p, "altText")
        && let Ok(alt) = p.text("altText")
    {
        obj.alt_text = alt.value().to_owned();
    }
    if supplied(p, "text")
        && let Ok(txt) = p.text("text")
    {
        obj.text = txt.value().to_owned();
    }
    obj.revision = obj.revision.saturating_add(1);

    if let Some(slot) = objects.get_mut(pos) {
        *slot = obj;
    }
    if let Err(outcome) = store_json_name(book, OBJECTS_NAME, &objects) {
        return outcome;
    }
    Outcome::Done
}

fn delete_object(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let id = match p.text("id") {
        Ok(v) => v.value().trim().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };

    let mut objects: Vec<VisualObject> = load_json_name(book, OBJECTS_NAME);
    let before = objects.len();
    objects.retain(|o| o.id != id);
    if objects.len() == before {
        return Outcome::failed("Không tìm thấy đối tượng");
    }
    if let Err(outcome) = store_json_name(book, OBJECTS_NAME, &objects) {
        return outcome;
    }
    Outcome::Done
}

fn insert_equation(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let text = match p.text("text") {
        Ok(v) => v.value().to_owned(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    if text.trim().is_empty() {
        return Outcome::failed("Phương trình không được để trống");
    }
    let anchor = p
        .text("anchor")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();
    let width = p.number("width").map(|v| v.value()).unwrap_or(200.0);
    let height = p.number("height").map(|v| v.value()).unwrap_or(60.0);

    insert_object(
        w,
        "eq",
        "equation",
        "linear",
        &anchor,
        width,
        height,
        text,
        String::new(),
        String::new(),
    )
}

fn translate_header_footer_fields(raw: &str) -> Result<String, Outcome> {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(idx) = rest.find("&[") {
        let Some(before) = rest.get(..idx) else {
            break;
        };
        out.push_str(before);
        let Some(after_open) = rest.get(idx + 2..) else {
            return Err(Outcome::failed(
                "Mã trường đầu trang/chân trang không hợp lệ",
            ));
        };
        let Some(close_idx) = after_open.find(']') else {
            return Err(Outcome::failed(
                "Mã trường đầu trang/chân trang không hợp lệ",
            ));
        };
        let Some(token) = after_open.get(..close_idx) else {
            return Err(Outcome::failed(
                "Mã trường đầu trang/chân trang không hợp lệ",
            ));
        };
        let code = match token.trim().to_lowercase().as_str() {
            "trang" | "page" => "&P",
            "tổng" | "tổng số trang" | "pages" => "&N",
            "ngày" | "date" => "&D",
            "giờ" | "time" => "&T",
            "tên tệp" | "file" => "&F",
            "tên trang" | "tab" | "sheet" => "&A",
            "đường dẫn" | "path" => "&Z",
            "ảnh" | "picture" => "&G",
            _ => {
                return Err(Outcome::failed(
                    "Mã trường đầu trang/chân trang không hợp lệ",
                ));
            }
        };
        out.push_str(code);
        rest = after_open.get(close_idx + 1..).unwrap_or("");
    }
    out.push_str(rest);
    Ok(out)
}

fn set_header_footer(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let field_names = [
        ("headerLeft", true, 0usize),
        ("headerCenter", true, 1usize),
        ("headerRight", true, 2usize),
        ("footerLeft", false, 0usize),
        ("footerCenter", false, 1usize),
        ("footerRight", false, 2usize),
    ];

    let mut updates: Vec<(bool, usize, String)> = Vec::new();
    for (name, is_header, idx) in field_names {
        if supplied(p, name)
            && let Ok(val) = p.text(name)
        {
            let translated = match translate_header_footer_fields(val.value()) {
                Ok(s) => s,
                Err(outcome) => return outcome,
            };
            updates.push((is_header, idx, translated));
        }
    }

    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(sheet_id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };

    for (is_header, idx, val) in updates {
        let target = if is_header {
            sheet.print.header.get_mut(idx)
        } else {
            sheet.print.footer.get_mut(idx)
        };
        if let Some(slot) = target {
            *slot = val;
        }
    }
    Outcome::Done
}

const INSERT_IMAGE_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("path", ParamKind::Text, t!("Image file path")),
    ParamSpec::optional("anchor", ParamKind::Text, t!("Anchor cell"), ""),
    ParamSpec::optional("altText", ParamKind::Text, t!("Alternative text"), ""),
    ParamSpec::optional("width", ParamKind::Number, t!("Width"), "200"),
    ParamSpec::optional("height", ParamKind::Number, t!("Height"), "150"),
];

const INSERT_TEXTBOX_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("text", ParamKind::Text, t!("Text box content")),
    ParamSpec::optional("anchor", ParamKind::Text, t!("Anchor cell"), ""),
    ParamSpec::optional("altText", ParamKind::Text, t!("Alternative text"), ""),
    ParamSpec::optional("width", ParamKind::Number, t!("Width"), "180"),
    ParamSpec::optional("height", ParamKind::Number, t!("Height"), "80"),
];

const INSERT_SHAPE_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("kind", ParamKind::Text, t!("Shape kind")),
    ParamSpec::optional("anchor", ParamKind::Text, t!("Anchor cell"), ""),
    ParamSpec::optional("width", ParamKind::Number, t!("Width"), "100"),
    ParamSpec::optional("height", ParamKind::Number, t!("Height"), "50"),
    ParamSpec::optional("text", ParamKind::Text, t!("Shape text"), ""),
    ParamSpec::optional("altText", ParamKind::Text, t!("Alternative text"), ""),
];

const INSERT_WORDART_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("text", ParamKind::Text, t!("WordArt text")),
    ParamSpec::optional("style", ParamKind::Text, t!("WordArt style"), "classic"),
    ParamSpec::optional("anchor", ParamKind::Text, t!("Anchor cell"), ""),
    ParamSpec::optional("width", ParamKind::Number, t!("Width"), "240"),
    ParamSpec::optional("height", ParamKind::Number, t!("Height"), "80"),
];

const INSERT_ICON_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("name", ParamKind::Text, t!("Icon name")),
    ParamSpec::optional("anchor", ParamKind::Text, t!("Anchor cell"), ""),
    ParamSpec::optional("width", ParamKind::Number, t!("Width"), "48"),
    ParamSpec::optional("height", ParamKind::Number, t!("Height"), "48"),
    ParamSpec::optional("color", ParamKind::Text, t!("Icon color"), ""),
];

const INSERT_SMART_CHIP_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("kind", ParamKind::Text, t!("Smart chip kind")),
    ParamSpec::required("label", ParamKind::Text, t!("Smart chip label")),
    ParamSpec::optional("target", ParamKind::Text, t!("Smart chip target"), ""),
    ParamSpec::optional("anchor", ParamKind::Text, t!("Anchor cell"), ""),
];

const UPDATE_OBJECT_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("id", ParamKind::Text, t!("Object ID")),
    ParamSpec::optional("anchor", ParamKind::Cell, t!("Anchor cell"), "A1"),
    ParamSpec::optional("width", ParamKind::Number, t!("Width"), "0"),
    ParamSpec::optional("height", ParamKind::Number, t!("Height"), "0"),
    ParamSpec::optional("altText", ParamKind::Text, t!("Alternative text"), ""),
    ParamSpec::optional("text", ParamKind::Text, t!("Object text"), ""),
];

const DELETE_OBJECT_PARAMS: &[ParamSpec] =
    &[ParamSpec::required("id", ParamKind::Text, t!("Object ID"))];

const EQUATION_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("text", ParamKind::Text, t!("Equation text")),
    ParamSpec::optional("anchor", ParamKind::Text, t!("Anchor cell"), ""),
    ParamSpec::optional("width", ParamKind::Number, t!("Width"), "200"),
    ParamSpec::optional("height", ParamKind::Number, t!("Height"), "60"),
];

const HEADER_FOOTER_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("headerLeft", ParamKind::Text, t!("Header left"), ""),
    ParamSpec::optional("headerCenter", ParamKind::Text, t!("Header center"), ""),
    ParamSpec::optional("headerRight", ParamKind::Text, t!("Header right"), ""),
    ParamSpec::optional("footerLeft", ParamKind::Text, t!("Footer left"), ""),
    ParamSpec::optional("footerCenter", ParamKind::Text, t!("Footer center"), ""),
    ParamSpec::optional("footerRight", ParamKind::Text, t!("Footer right"), ""),
];

/// Register visual object, equation, and header/footer commands.
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    type Entry = (
        &'static str,
        &'static str,
        &'static [ParamSpec],
        spec::RunFn,
    );
    let entries: [Entry; 10] = [
        (
            "object.insertImage",
            t!("Insert image"),
            INSERT_IMAGE_PARAMS,
            insert_image,
        ),
        (
            "object.insertTextBox",
            t!("Insert text box"),
            INSERT_TEXTBOX_PARAMS,
            insert_textbox,
        ),
        (
            "object.insertShape",
            t!("Insert shape"),
            INSERT_SHAPE_PARAMS,
            insert_shape,
        ),
        (
            "object.insertWordArt",
            t!("Insert WordArt"),
            INSERT_WORDART_PARAMS,
            insert_wordart,
        ),
        (
            "object.insertIcon",
            t!("Insert icon"),
            INSERT_ICON_PARAMS,
            insert_icon,
        ),
        (
            "object.insertSmartChip",
            t!("Insert smart chip"),
            INSERT_SMART_CHIP_PARAMS,
            insert_smart_chip,
        ),
        (
            "object.update",
            t!("Update object"),
            UPDATE_OBJECT_PARAMS,
            update_object,
        ),
        (
            "object.delete",
            t!("Delete object"),
            DELETE_OBJECT_PARAMS,
            delete_object,
        ),
        (
            "insert.equation",
            t!("Insert equation"),
            EQUATION_PARAMS,
            insert_equation,
        ),
        (
            "page.setHeaderFooter",
            t!("Header and footer"),
            HEADER_FOOTER_PARAMS,
            set_header_footer,
        ),
    ];
    for (id, label, params, run) in entries {
        registry.register(CommandSpec {
            id: CommandId::new(id).map_err(|e| RegistryError::InvalidAlias {
                reason: e.to_string(),
            })?,
            label,
            description: label,
            menu: None,
            shortcut: None,
            params,
            enabled: document,
            undo: Undo::Undoable,
            recording: Recording::Recordable,
            run,
        })?;
    }
    Ok(())
}
