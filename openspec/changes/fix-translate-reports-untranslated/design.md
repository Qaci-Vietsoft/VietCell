# Design

## Tra bảng thuật ngữ

- `translate_phrase` đổi thành hàm trả `Option<String>`: `Some(bản dịch)` khi mục dịch được trọn
  vẹn, `None` khi không. Mục rỗng sau khi cắt khoảng trắng thì không tính là mục.
- Cách khớp: so cả mục với bảng (không phân biệt hoa thường). Nếu không khớp thì tách từ và khớp
  tham lam cụm dài nhất trước (ví dụ `doanh thu`, `khu vực`). Còn một từ không khớp thì trả `None`.
- Bảng thuật ngữ giữ nguyên 19 mục.

## Kiểm tham số

- `to`: `vi` hoặc `en` (không phân biệt hoa thường). `from`: `auto`, `vi`, `en`. `auto` hiểu là
  ngôn ngữ còn lại. `from == to` thì từ chối.
- Từ chối dùng `Outcome::Unsupported { what: t!("...") }`, giống `assist_connect.rs` và
  `assist_formula.rs`. Lớp trình bày dịch câu theo mẫu "Not supported: {reason}".

## Quyết định kết quả trước khi ghi

- Dịch hết các mục vào bộ nhớ trước, sau đó mới quyết định:
  - 0 mục dịch được: trả `Unsupported`, không ghi.
  - Có mục không dịch được: trả `Outcome::Partial { done, not_done, .. }`. `done` là số mục đã dịch.
    `not_done` là danh sách địa chỉ ô (vùng), hoặc "văn bản" với `text`. Chỉ ghi các ô đã dịch.
  - Dịch được hết: trả `DoneWithText` như hiện nay.
- Với `text` có `destination`, mục duy nhất hoặc dịch được hoặc không. Vì vậy không có trường hợp một
  phần.
- `session/execute.rs` đã khôi phục trạng thái khi kết quả là `Failed` hoặc `Unsupported`. Quyết định
  trước khi ghi thì lệnh không phụ thuộc vào việc khôi phục đó. `Partial` giữ các ô đã ghi và tạo một
  bước hoàn tác (`changed_something`).

## Chuỗi giao diện

Chuỗi mới đi qua `t!` và thêm bản vi-VN vào `crates/i18n/locales/vi-VN.toml`, để cổng i18n
(`locale_check`) đạt. Địa chỉ ô trong `not_done` không dịch.
