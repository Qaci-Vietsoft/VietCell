# Design

- `vietcell_model::cells::SheetCells::set`: nếu nội dung là `CellContent::Value(Value::Text(s))` và
  `!is_nfc_quick(s)` khác `Yes`, thay bằng `s.nfc().collect()`. Mọi đường ghi (`set`, `write_batch`, dán,
  điền, nhập tệp) đều qua `set`, nên một chỗ là đủ. Văn bản đã NFC không cấp phát lại.
- `cmd/workbook.rs::set`: chuẩn hoá NFC chuỗi gõ vào trước `typed_input::resolve`, để công thức (và chuỗi
  trong công thức) cũng thống nhất.
- Phụ thuộc: `unicode-normalization = "=0.1.26"` cho `vietcell-model` (cùng bản `vietcell-io` đang dùng).
