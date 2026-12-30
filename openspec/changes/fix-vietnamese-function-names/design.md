# Design

## Bối cảnh

- `crates/engine/src/calc_vn.rs::CATALOGUE` liệt kê `(tên, cú pháp)` của `VN.WORDS`, `VN.NAME`,
  `VN.LUNAR`, `VN.SOLAR`; `calculation::functions()` đưa chúng vào danh mục hàm chung (cờ `extension`).
- `crates/engine/src/function_help_vi.rs` có mô tả tiếng Việt cho `VN.WORDS`, `VN.NAME`, `VN.LUNAR`, thiếu
  `VN.SOLAR`.
- `crates/engine/src/cmd/auditing.rs`: `formulas.vnFunction` là `Undo::ViewOnly`, tham số `function`
  (`ParamSpec::choice`, so khớp chính xác chữ thường) và `input`; `vn_function` tự tính kết quả.
- `crates/ui/src/gridcraft/ribbon.rs`: menu "Vietnam functions" gửi
  `Action::RunWith("formulas.vnFunction", function=<docso…>)`.
- Hộp thoại lệnh `sheet_tabs::Dialog` của `formula.insertFunction` có sẵn danh sách thư viện hàm; bấm
  một hàm thì đặt ô nhập đầu tiên thành `TÊN()`.

## Quyết định

- **Engine.** Đổi `function` thành `ParamKind::Text`, mặc định `list`. So khớp không phân biệt hoa thường
  với `list` và với tên trong `calc_vn::CATALOGUE`.
  - `list`: trả văn bản, mỗi dòng một hàm `cú pháp: mô tả` (mô tả theo ngôn ngữ giao diện qua
    `function_help_vi`, giống hộp thoại Chèn hàm).
  - Một tên `VN.*`: trả cú pháp, mô tả và một ví dụ (`=VN.WORDS(1250000)`, `=VN.NAME("Nguyễn Văn An")`,
    `=VN.LUNAR(DATE(2026;2;17))`, `=VN.SOLAR(1;1;2026)`, viết theo dấu phân cách của ngôn ngữ dữ liệu).
  - Tên khác: `Outcome::failed_with` nêu tên đã nhập và bốn tên `VN.*`.
  - Giữ `Undo::ViewOnly`, không ghi sổ tính. Bỏ `input` và các hàm phụ không còn dùng.
- **Giao diện.** Menu Hàm Việt Nam dựng từ `calc_vn::CATALOGUE` (nhãn: tên và mô tả). Bấm một mục gửi một
  hành động mới của ribbon (ví dụ `Action::InsertFunction(name)`); `shell.rs` mở `sheet_tabs::Dialog` cho
  `formula.insertFunction` rồi đặt ô nhập đầu tiên thành `NAME()`, như nút trong thư viện hàm. Lệnh
  `formulas.vnFunction` vẫn có binding ribbon để kiểm tra khả năng tới được.
- **Chuỗi dịch.** Bỏ bốn khoá `DOCSO - …`, `BODAU - …`, `TACHTEN - …`, `THUETNCN - …` trong
  `vi-VN.toml`; thêm chuỗi mới nếu có (thông báo từ chối).
- **Mô tả `VN.SOLAR`.** Thêm "Đổi ngày âm lịch sang dương lịch." vào `function_help_vi`.

## Rủi ro

- Script cũ dùng `function=docso…`/`input` bị từ chối (đã ghi BREAKING nhỏ).
- Test UI `reaches_formulas_vn_function` bấm mục BODAU: sửa sang mục `VN.WORDS` và kiểm hộp thoại Chèn
  hàm mở với `VN.WORDS()`.
- Hướng dẫn sử dụng đang được sửa ở nhánh khác (`fix-user-guide-after-retest`); khi gộp cần đối chiếu để
  không xung đột ở hai cảnh báo ⚠️.
