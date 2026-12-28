# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy lệnh **Định nghĩa LAMBDA** (`formulas.defineLambda`) luôn thất
bại ở vi-VN khi hàm có tham số (RT-CALC-03, ảnh hưởng TC_FORM_01, TC_FORM_03). `name=Cong params=x
body="x*2"` báo "Invalid formula at position 8". Các dạng `params="a;b;c"`, `"a,b,c"`, `"a b c"` đều
lỗi; lệnh chỉ chạy sau khi đổi sang en-US. Hướng dẫn sử dụng đang phải cảnh báo nút này lỗi.

Nguyên nhân: `crates/engine/src/cmd/auditing.rs::define_lambda` ghép `LAMBDA({params},{body})` bằng
**dấu phẩy**, rồi phân tích chuỗi đó theo cú pháp vi-VN, nơi dấu phẩy là dấu thập phân và đối số
ngăn bằng `;`. Danh sách tham số người dùng gõ cũng được chèn nguyên văn, không tách.

Spec `model/defined-names-and-tables` yêu cầu tên có thể chứa công thức, và `calc/evaluation` yêu cầu
lambda có tham số chạy đúng. Đây là lỗi cài đặt; delta thêm scenario cho cách định nghĩa từ tham số và
thân hàm.

App: VietCell. Mã lỗi: RT-CALC-03. PIC: HuyNV99. Nhánh: `fix-define-lambda-params-vi-vn`.

## What Changes

- Tách danh sách tham số theo dấu phân cách danh sách của locale (`;` ở vi-VN), dấu phẩy hoặc
  khoảng trắng; bỏ phần rỗng.
- Ghép `LAMBDA(` tham số và thân hàm bằng **dấu phân cách đối số của locale** đang dùng, rồi phân tích
  như hiện nay. Thân hàm vẫn viết theo dạng công thức của locale (ví dụ `a+b*2`, `IF(a>0;a;0)`).
- Bỏ cảnh báo "Định nghĩa LAMBDA đang lỗi" trong hướng dẫn sử dụng.

Không **BREAKING**.

## Agent đã chọn, PIC cần xác nhận

- Chấp nhận cả ba cách ngăn tham số (`;`, `,`, khoảng trắng) vì tên tham số không chứa các ký tự này,
  thay vì chỉ chấp nhận dấu của locale.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `model/defined-names-and-tables`: requirement "A name refers to a range, a constant or a formula"
  thêm scenario định nghĩa lambda có tên từ tham số và thân hàm.

## Impact

- `crates/engine/src/cmd/auditing.rs::define_lambda`; `docs/huong-dan-su-dung/README.md`.
