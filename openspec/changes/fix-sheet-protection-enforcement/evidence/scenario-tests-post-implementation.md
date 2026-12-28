# Kiểm thử kịch bản sau cài đặt — `fix-sheet-protection-enforcement`

> **Tạm thời.** Kết quả do tác nhân kiểm thử độc lập ghi lại khi chạy lại bộ test kịch bản trên
> nhánh đã có mã cài đặt. Chưa phải QA được chấp nhận: cần người duyệt xem lại bằng chứng này
> cùng với `scenario-tests-pre-implementation.md` trước khi dùng làm bằng chứng nghiệm thu.

## Phiên bản đã chạy

- Nhánh: `fix-sheet-protection-enforcement`, worktree `plan/wt-fix-sheet-protection-enforcement`.
- HEAD: `0c390727304c781d2ee68b8bab7a7c67b9c10582`.
- Cây làm việc lúc chạy không sạch:
  - Tệp test có một thay đổi chưa commit, do tác nhân kiểm thử sửa (xem mục "Thay đổi tệp test").
  - Có hai tệp khác cũng đã sửa nhưng chưa commit, không phải do tác nhân kiểm thử:
    `crates/engine/tests/protection_registry_walk.rs` và `tasks.md` của change. Tác nhân kiểm thử
    không đọc hay động vào hai tệp này.
- Không đọc diff cài đặt, `design.md` hay `tasks.md`.
- Toolchain: rustc/cargo 1.100.1, Windows 11.

## Lệnh đã chạy

```powershell
$env:CARGO_TARGET_DIR = "C:/Users/VUHUY/Desktop/vietcell-app/target"
cargo test -p vietcell-engine --test protection_enforcement_scenarios
```

## Kết quả

- `test result: ok. 36 passed; 0 failed; 0 ignored`.
- Biên dịch không có cảnh báo nào.
- So với gốc `75168dc` (4 đạt, 32 trượt): cả 32 test đỏ trước cài đặt nay đều xanh. Trong đó có:
  - test hồi quy dán một phần;
  - test fill down trên vùng lẫn A1:A2 (đọc spec theo nghĩa đen, điểm mơ hồ số 5 trong bằng chứng
    trước cài đặt, vẫn cần người duyệt xác nhận cách hiểu);
  - test automation qua đường tham số văn bản.

Kiểm tra tính toàn vẹn của tệp test:

- Vẫn đủ 36 `#[test]`, không có `#[ignore]`.
- Test fill down trên vùng lẫn vẫn giữ nguyên khẳng định.
- SHA-256 của tệp lúc chạy:
  `280aec305b64ae8ba9a66f06d2f96adde3374fe7e865e51ade901ba815701f78`.

## Thay đổi tệp test

Thay đổi duy nhất của tác nhân kiểm thử là theo yêu cầu làm sạch clippy (lint "checking if a
string is ascii using iterators"):

- Đổi `vi_text.chars().any(|c| !c.is_ascii())` thành `!vi_text.is_ascii()` trong
  `assert_interface_language_reason`.
- Hai biểu thức cùng nghĩa: chuỗi có ít nhất một ký tự ngoài ASCII. Khẳng định không bị nới lỏng.
- Sau đó đã chạy `rustfmt --edition 2024`.

Lần này không chạy clippy; theo điều phối, lint này được phát hiện bằng
`cargo clippy --workspace --all-targets -- -D warnings` trên một nhánh khác.

## Phần vẫn chưa kiểm thử

Giữ nguyên như bằng chứng trước cài đặt:

- chưa có test đầu-cuối qua tệp nhị phân `vietcell-cli` hay qua MCP;
- chưa kiểm thử giao diện thật;
- chưa có test cho các tùy chọn bảo vệ khác ngoài `formatCells`;
- chưa kiểm tra cách lưu băm mật khẩu sổ tính.
