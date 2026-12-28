# Proposal

## Why

Từ PR #58 (`b28dcb3`, 17/12/2026), hộp thoại tham số điền sẵn các trường vùng/ô từ vùng đang chọn
(ví dụ đang chọn A1 thì trường **Vùng** hiện `A1`). PR #59 (`c37af37`) muốn trường điền sẵn được
bôi đen toàn bộ khi nhận focus, để gõ là thay thế, như hộp vùng của Excel. Nhưng việc bôi đen chỉ
chạy khi `gained_focus()` đúng, và trường được focus **lúc hộp thoại mở** lại nhận focus ở cuối
khung hình, sau lần kiểm tra đó. Vì vậy trường đầu tiên, tức trường người dùng gõ vào nhiều nhất,
không bao giờ được bôi đen.

Hậu quả: mở **Khoá vùng** khi đang chọn A1, gõ `B2:C3` rồi bấm OK thì giá trị thành `A1B2:C3`, và
lệnh thất bại với "Định dạng vùng dữ liệu không hợp lệ". Tệ hơn, gõ thêm vào một ô điền sẵn có thể
cho ra một địa chỉ hợp lệ nhưng sai (ví dụ `A1` gõ thêm `0` thành `A10`), và lệnh chạy trên ô khác
với ý người dùng. Lỗi xảy ra ở mọi hộp thoại có trường điền sẵn từ vùng chọn: Goal Seek, Data
Table, Consolidate, Describe, Khoá vùng, Xoá sparkline…

Lỗi tìm thấy khi phân tích 59 test giao diện đỏ (RT-CI-02, xem
`evidence/rt-ci-02-nguyen-nhan.md` nhóm C2): sáu test đỏ vì giá
trị bị nối (`A6A1:A3`, `A1C1:D2`, `A3A1`, `B3B1:B2`…). Ghi thành lỗi mới **RT-X-10** (Cao, agent đề
nghị).

App: VietCell. Mã lỗi: RT-X-10 (một phần RT-CI-02). PIC: HuyNV99. Nhánh:
`fix-range-field-prefill-selection`.

## What Changes

- Khi hộp thoại mở và trường nhận focus đầu tiên có giá trị điền sẵn, toàn bộ giá trị đó được
  bôi đen ngay khi trường nhận focus, để phím gõ đầu tiên thay thế giá trị.
- Giữ nguyên hành vi đã có khi chuyển tới trường điền sẵn khác bằng Tab hoặc bấm chuột từ ngoài
  vào: bôi đen toàn bộ.
- Bấm chuột vào bên trong một trường **đang có focus** vẫn đặt con trỏ tại chỗ bấm, như mọi ô nhập
  văn bản, để người dùng sửa một phần giá trị.
- Trường trống hoặc trường không điền sẵn từ vùng chọn: không đổi.
- Sáu test giao diện đỏ vì giá trị bị nối (danh sách trong `tasks.md`) được sửa phần trợ giúp gõ
  cho đúng hành vi trên: gõ ngay sau khi mở hộp thoại, hoặc chọn hết (`Ctrl+A`) sau khi bấm vào
  trường đang có focus. Đây là test do agent cài đặt viết trước quy trình VietSoft, không phải
  scenario test độc lập.

Không **BREAKING**.

## Không làm

- Các nhóm khác của RT-CI-02 (ribbon Home vẽ lại, ô chọn thiếu tên, macOS, màu viết cứng, ảnh
  mốc, tài liệu): mỗi nhóm là change riêng.
- Hộp thoại dài (hơn 7 trường) bị dịch lên sau khi mở (nhóm C3): chưa rõ ảnh hưởng người dùng,
  để change cập nhật test giao diện xem xét.
- Không đổi cách chọn giá trị điền sẵn (lấy từ vùng chọn nào, cho tham số nào).

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `ui/dialogs-and-panes`: thêm requirement "A field prefilled from the selection is replaced by
  typing".

## Impact

- Mã: `crates/ui/src/sheet_tabs.rs` (hiển thị trường hộp thoại tham số, đoạn bôi đen khi nhận
  focus và yêu cầu focus ban đầu).
- Test: scenario test mới của agent kiểm thử độc lập (`crates/ui/tests/it/`); sửa trợ giúp gõ
  trong sáu test hiện có.
- Không đổi engine, lệnh, định dạng tệp hay chuỗi dịch.
