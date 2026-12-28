# Kiểm thử scenario trước khi cài đặt — `fix-local-time-now-today` (RT-CALC-07)

- Ngày: 2026-12-28
- Người thực hiện: agent kiểm thử độc lập (phiên riêng, tách khỏi agent cài đặt)
- Trạng thái: **bằng chứng agent, tạm thời (provisional)**. Chưa phải QA được chấp nhận: cần người
  review bằng chứng này. Không có phê duyệt, chữ ký hay kết quả G2/G3/G4 nào được ghi ở đây.
- Revision kiểm thử: `5156c546126f7d24c32785e0fe36cd55cc1f1ea2` (nhánh `fix-local-time-now-today`,
  mã chưa sửa), cộng các thay đổi chưa commit liệt kê dưới đây.

## Đầu vào spec

| Tệp | sha256 |
| --- | --- |
| `openspec/changes/fix-local-time-now-today/proposal.md` | `2659aaf142fc166e94963f3304a7680aa0ec955bf1aa8e272193e9e301033d07` |
| `openspec/changes/fix-local-time-now-today/specs/calc/evaluation/spec.md` | `45fc43d0df4972ac6e759f77792fda957bb5298851f94d18e549afbf2e7457c4` |

## Những gì đã đọc / không đọc

Đã đọc:

- Hai tệp spec ở trên.
- Test có sẵn để học cách điều khiển phiên: `crates/engine/tests/formulas.rs` (phần đầu: tạo
  `Session`, `file.new`, `cell.set`, đọc `cached_value()`; các chỗ dùng `formula.recalculate`),
  `crates/engine/tests/support/mod.rs` (phần đầu).
- API công khai: enum `Value` trong `crates/core/src/value.rs`.
- Cấu hình: `crates/engine/Cargo.toml`, `[workspace.lints]` và `resolver` trong `Cargo.toml` gốc,
  `clippy.toml`, các dòng `chrono` trong `Cargo.lock` và các `crates/*/Cargo.toml`, job `wasm` trong
  `.github/workflows/ci.yml`, phần đầu `xtask/src/layers.rs` (chính sách dev-dependency).
- Dùng grep trên `crates/engine/src` chỉ để tìm tên lệnh (`formula.recalculate`) và tên trường
  `date_system`; không mở nội dung các hàm đó.

Không đọc: `design.md`, `tasks.md`, lịch sử git của mã sản phẩm, và mã tính toán
(`crates/engine/src/calculation.rs`, thư viện `gridcraft`).

## Tệp test

- `crates/engine/tests/local_time_now_scenarios.rs`
- sha256 (sau `cargo fmt`): `6292f80be782e690bb0f1f8a6b14d4cf1e814fdc77860deb16ccfdf547bb88e7`

Cách làm: test điều khiển engine như người dùng: nhập công thức bằng `cell.set` (mỗi lần nhập
tính lại sổ tính), bấm F9 bằng `formula.recalculate`, rồi đọc giá trị đã tính của ô. Giá trị mong
đợi lấy từ đồng hồ và múi giờ của hệ điều hành qua `chrono::Local`, đọc ngay trước và ngay sau lần
tính lại. NOW phải nằm trong cửa sổ `[trước − 2 phút, sau + 2 phút]` theo giờ địa phương. TODAY phải
bằng ngày địa phương đọc trước hoặc đọc sau, để không chập chờn quanh nửa đêm. Một ô hiệu chuẩn
`=DATE(2026;12;28)` kiểm tra cách test tự đổi ngày giờ ra số serial (gốc 1899-12-30, hệ 1900),
nên lỗi epoch của test không thể giả làm (hay che) RT-CALC-07. Nếu độ lệch múi giờ của máy là 0
(CI chạy UTC), giờ địa phương trùng UTC và test qua mà không cần xử lý riêng.

## Ánh xạ scenario → test

| Scenario (delta `calc/evaluation`) | Test | Kiểm tra |
| --- | --- | --- |
| NOW and TODAY use local time | `now_and_today_return_the_local_date_and_time_not_utc` | Sau khi nhập `=NOW()`, `=TODAY()`, `=HOUR(NOW())` và sau F9: NOW trong cửa sổ giờ địa phương ±2 phút; TODAY bằng ngày địa phương; TODAY = phần ngày của NOW; HOUR(NOW()) bằng giờ địa phương. Gom mọi sai lệch rồi mới báo, kèm giá trị UTC và độ lệch múi giờ. |
| One instant per recalculation | `every_now_cell_in_one_recalculation_shows_the_same_instant` | 150 ô `=NOW()` và 150 ô `=NOW()+0`, một lần F9: mọi giá trị bằng nhau từng bit; `=TODAY()` bằng phần ngày của NOW. |

Giới hạn phủ: vế "kể cả trong những giờ mà ngày địa phương đã sang ngày hôm sau so với UTC" chỉ
được kiểm khi bộ test chạy trong khoảng 00:00–07:00 giờ máy (UTC+7). Test không thể đổi đồng hồ hay
múi giờ của hệ điều hành (trên Windows, `chrono::Local` đọc múi giờ hệ thống, không theo biến `TZ`).
Vế "dùng UTC khi không xác định được độ lệch" cũng không kiểm được từ test.

## Kết quả trên mã chưa sửa

Máy: Windows 11, múi giờ hệ điều hành UTC+7 (Asia/Ho_Chi_Minh). Chạy lúc khoảng 23:09 giờ máy
ngày 2026-12-28 (16:09 UTC, cùng ngày, nên vế "ngày đã sang hôm sau" **không** được kiểm trong lần
chạy này).

Lệnh: `CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-clippy cargo test -p vietcell-engine --test local_time_now_scenarios`

```text
running 2 tests
test now_and_today_return_the_local_date_and_time_not_utc ... FAILED
test every_now_cell_in_one_recalculation_shows_the_same_instant ... ok

[after entry] A1 =NOW() observed 46384.673046412034 (2026-12-28 16:09:11.210), expected local time in [2026-12-28 23:07:11.088, 2026-12-28 23:11:11.214] (±2 min); UTC at the time was 46384.673046463715 (2026-12-28 16:09:11.214); OS offset +7 h
[after F9] A1 =NOW() observed 46384.67304678241 (2026-12-28 16:09:11.242), expected local time in [2026-12-28 23:07:11.215, 2026-12-28 23:11:11.248] (±2 min); UTC at the time was 46384.67304685537 (2026-12-28 16:09:11.248); OS offset +7 h
[after F9] A3 =HOUR(NOW()) observed 16, expected the local hour 23 (UTC hour 16)

test result: FAILED. 1 passed; 1 failed
```

Diễn giải:

- `now_and_today_return_the_local_date_and_time_not_utc` **FAIL đúng như mong đợi** (đỏ trước khi
  sửa). Giá trị NOW quan sát được trùng giờ UTC (chênh dưới 5 ms), thấp hơn giờ địa phương đúng
  7 giờ (≈ 0,2917 ngày); `HOUR(NOW())` cho 16 thay vì 23. Đây chính là RT-CALC-07, không phải lỗi
  của test: ô hiệu chuẩn `DATE(2026;12;28)` qua. TODAY không báo sai vì lúc chạy ngày UTC và ngày
  địa phương trùng nhau.
- `every_now_cell_in_one_recalculation_shows_the_same_instant` **PASS** trước khi sửa. Đúng với
  proposal ("như hiện nay"): test này là bảo vệ hồi quy, không phải bằng chứng lỗi.

## Kiểm tra công cụ

- `cargo fmt -p vietcell-engine` rồi `cargo fmt -p vietcell-engine --check`: sạch.
- `cargo clippy -p vietcell-engine --tests -- -D warnings`: sạch (cùng `CARGO_TARGET_DIR` ở trên).
- Toolchain: rustc 1.100.1, cargo 1.100.1.
- `Cargo.lock`: không đổi (`git diff --stat Cargo.lock` rỗng), vì `vietcell-ui` đã bật tính năng
  `clock` của chrono 0.4.45. CI chạy `--locked` không bị ảnh hưởng.
- Chưa chạy `cargo xtask ci --no-skips` hay `cargo xtask layers`.

## Thay đổi phụ trợ

Thêm một dev-dependency, chỉ cho test, vào `crates/engine/Cargo.toml`:

```toml
[dev-dependencies]
# Scenario tests for NOW()/TODAY() read the OS local clock to compute the expected value.
chrono = { version = "0.4.45", default-features = false, features = ["clock"] }
```

Không đổi dependency của bản build sản phẩm (resolver 3 không đưa tính năng của dev-dependency vào
bản build thường). Job wasm của CI chỉ `cargo check` `vietcell-io` và `vietcell-pdf`.

## Ràng buộc với agent cài đặt

Agent cài đặt **không được sửa, tắt, `#[ignore]` hay nới lỏng** `crates/engine/tests/local_time_now_scenarios.rs`.
sha256 của tệp phải vẫn là `6292f80be782e690bb0f1f8a6b14d4cf1e814fdc77860deb16ccfdf547bb88e7` khi
kiểm thử độc lập xác minh bản đã build. Nếu test có vẻ sai, ghi lại và báo để agent/phiên kiểm thử
độc lập xem lại theo spec.
