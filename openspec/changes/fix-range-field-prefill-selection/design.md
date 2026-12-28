# Design

## Bối cảnh

`crates/ui/src/sheet_tabs.rs` vẽ từng trường của hộp thoại tham số bằng `TextEdit`. Sau khi vẽ:

1. Nếu `output.response.gained_focus()` và giá trị không rỗng thì đặt vùng chọn văn bản từ 0 đến
   hết rồi lưu trạng thái (`c37af37`).
2. Nếu `self.focus_pending` thì gọi `response.request_focus()` cho trường đầu tiên, rồi đặt
   `focus_pending = false`.

Trong egui 0.37, `gained_focus()` chỉ đúng ở khung hình mà trường có focus còn khung trước thì
chưa (`!had_focus_last_frame && has_focus`). Trường đầu tiên được `request_focus()` **sau** bước 1
của khung mở hộp thoại. Ở khung kế tiếp, trường đã có focus từ khung trước nên `gained_focus()` sai.
Kết quả là trường này không bao giờ được bôi đen.

## Quyết định

- Khi gọi `request_focus()` cho focus ban đầu, bôi đen giá trị ngay lúc đó: đặt vùng chọn của
  `TextEditState` và lưu lại trong cùng khung hình. Như vậy không phụ thuộc vào `gained_focus()`.
- Giữ nguyên bước 1 cho Tab và bấm chuột từ ngoài vào, vì đường này đã đúng.
- Chỉ áp dụng cho trường không rỗng, giống điều kiện hiện có.
- Không đổi việc bấm vào trường đang có focus: egui đặt con trỏ tại chỗ bấm, đúng scenario
  "Clicking inside the focused field edits in place".

Phương án đã loại: chọn hết ở mọi khung hình khi trường có focus mà chưa có phím nào được gõ. Cách
này phải lưu thêm trạng thái "đã gõ chưa" và chặn luôn thao tác bấm để sửa một phần.

## Test

- Agent kiểm thử độc lập viết scenario test trong `crates/ui/tests/it/` từ delta spec. Test lái
  giao diện qua `egui_kittest` như người dùng: mở hộp thoại khi có vùng chọn, gõ phím, bấm OK, rồi
  kiểm tra tham số lệnh hoặc kết quả trên sổ.
- Sáu test hiện có bấm vào trường đang có focus rồi gõ, nên con trỏ nằm cuối giá trị điền sẵn.
  Theo scenario "edits in place", sau bản sửa các test này vẫn đỏ. Sửa trợ giúp gõ của chúng:
  gõ thẳng vào trường đang có focus, hoặc `Ctrl+A` sau khi bấm (cách mà `editing_tools.rs` và
  `axis_format.rs` đang làm). Không đổi điều test kiểm tra.

## Rủi ro

- Trường đầu tiên bị bôi đen thì phím Mũi tên đầu tiên bỏ vùng chọn thay vì di chuyển con trỏ
  trong văn bản. Đây là hành vi chuẩn của ô nhập văn bản và của hộp vùng Excel.
