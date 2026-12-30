# Design

## Bối cảnh

- `Workbook::cell_styles: Vec<(String, Style)>` giữ định nghĩa kiểu tự đặt; `find_custom_style`
  so tên không phân biệt hoa thường và bỏ dấu (`search_key`).
- `cell_style` dựng `Style` mới cho mỗi kiểu ô khác nhau: chép định nghĩa (giữ định dạng số cũ nếu
  định nghĩa là `General`; với Comma/Currency/Percent chỉ đổi định dạng số), `book.styles.intern`,
  rồi `write_batch`.
- `StyleTable` intern theo nội dung (`HashMap<Style, StyleId>`) và chỉ thêm, không xoá.
- `export_book` đã thêm các tên ẩn `_vc_cf`, `_vc_threads`, `_vc_tables` (lọc bỏ khi chép tên thường,
  `decode` khi mở).

## Liên kết ô–kiểu

- Thêm vào `Style` trường `#[serde(default, skip_serializing_if = "Option::is_none")]
  pub named: Option<String>` (tên kiểu như lưu trong `cell_styles`). Trường tham gia `Eq`/`Hash` nên
  hai ô cùng định dạng nhưng khác liên kết có hai `StyleId` khác nhau.
- `cell_style`: với kiểu tự đặt, `st.named = Some(tên chuẩn trong cell_styles)`. Với kiểu dựng sẵn
  không đặt (dựng sẵn không định nghĩa lại được trong change này).
- Định dạng trực tiếp (`home.bold`…) chép `Style` cũ rồi sửa một thuộc tính, nên tự giữ `named`.
- `export_format` (`crates/io/src/spreadsheet.rs`) không đọc `named`; các so sánh "ô chưa định dạng"
  dùng `StyleId::DEFAULT` nên không bị ảnh hưởng.

## Định nghĩa lại

Trong `new_cell_style`, khi tên đã có:

1. `old = định nghĩa cũ`, `new = định nghĩa mới`.
2. Với mỗi `(id, st)` trong `book.styles.iter()` có `st.named` khớp tên: dựng `st2` theo từng nhóm
   `font`, `fill`, `borders`, `align`, `num_fmt`, `protection`: nếu `st.<nhóm> == old.<nhóm>` thì
   lấy `new.<nhóm>`, ngược lại giữ. Riêng `num_fmt`: nếu `old.num_fmt` là `General` (ô giữ định dạng
   số của mình khi áp) thì giữ của ô. Ghi `map[id] = intern(st2)`.
3. Duyệt mọi trang, mọi ô có `style ∈ map` và đổi sang `map[style]` (cùng cách `write_batch`); cả kiểu
   mặc định của hàng/cột nếu mô hình có.
4. Thay định nghĩa trong `cell_styles`. Toàn bộ nằm trong một lệnh nên là một bước hoàn tác (phiên
   chụp trạng thái trước lệnh).

Chi phí O(số ô có định dạng) cho mỗi lần định nghĩa lại; chấp nhận được vì thao tác hiếm.

## Lưu và mở lại

- Kho tên ẩn mới `crate::style_store` (`NAME = "_vc_cellstyles"`), JSON:
  `{ "styles": [{ "name", "style" }], "uses": [{ "sheet", "name", "ranges": ["A1:A50", …] }] }`.
  `uses` gom các ô liên tiếp cùng kiểu thành vùng chữ nhật theo hàng để gọn.
- `export_book`: thêm tên ẩn nếu có kiểu tự đặt; lọc tên này khỏi danh sách tên thường như các kho
  khác.
- `import_book`: `decode` khôi phục `cell_styles`; với mỗi vùng trong `uses`, đặt `named` cho kiểu
  của các ô trong vùng (intern lại). Tên kiểu không còn trong `styles` hoặc vùng sai thì bỏ qua.
- Giới hạn: tên ẩn tuân theo giới hạn độ dài công thức tên (8192 ký tự) như các kho khác; nếu vượt
  thì kho tách nhiều phần theo cách `table_store`/`cf_store` đang làm (kiểm khi cài đặt), không âm
  thầm cắt.

## Kiểm thử

- Scenario test bằng lệnh theo delta: áp kiểu cho vùng 50 ô, định nghĩa lại, kiểm định dạng từng ô;
  ô sửa riêng; ô không áp kiểu; hoàn tác; lưu XLSX, mở lại, áp kiểu và định nghĩa lại.
- Test đơn vị cho mã hoá/giải mã `style_store`.
