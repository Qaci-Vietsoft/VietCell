# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy lệnh **Dịch** (`review.translate`) trả lại nguyên văn mà vẫn
báo thành công (RT-EDIT-28, mức Trung bình; ảnh hưởng TC_REV_03). Tái hiện
(`qa/retest-2026-12-21/repro/chinh-sua/repro-EDIT-28.txt`): `review.translate text="Xin chào" from=vi
to=en` trả `done-with-text "Xin chào"`. Lệnh cũng nhận `to=xx`. Khi dịch một vùng có `destination`,
lệnh chép nguyên văn sang ô đích và báo thành công.

Spec `engine/command-registry`, requirement "Results report warnings and unsupported outcomes",
yêu cầu kết quả phân biệt thành công, một phần và từ chối vì chưa hỗ trợ, và không trình bày kết quả
một phần hay chưa hỗ trợ là thành công. Nguyên nhân, trong `crates/engine/src/cmd/collab_extra.rs`:

- `translate_phrase` chỉ tra một bảng thuật ngữ cài sẵn 19 mục (vi ↔ en). Từ không có trong bảng được
  trả lại y nguyên, và hàm không cho biết từ nào đã dịch.
- `translate_cmd` luôn trả `Outcome::DoneWithText`. Lệnh không kiểm `to` (mọi giá trị khác `vi` đều
  coi là tiếng Anh) và bỏ qua `from`. Nó ghi ô đích trước khi biết có dịch được hay không.

Dịch văn bản tuỳ ý cần một dịch vụ dịch hoặc AI. Theo `docs/process/README.md`, VietCell không gọi
cloud AI khi chưa qua Shield AI. Vì vậy change này không thêm khả năng dịch. Nó chỉ làm cho kết quả
báo đúng những gì lệnh đã làm được.

App: VietCell. Mã lỗi: RT-EDIT-28. PIC: HuyNV99. Nhánh: `fix-translate-reports-untranslated`.

## What Changes

- `to` chỉ nhận `vi` hoặc `en`; `from` chỉ nhận `auto`, `vi` hoặc `en`, và phải khác `to`. Giá trị
  khác thì lệnh trả `unsupported` và không ghi gì.
- Một mục (văn bản `text`, hoặc một ô văn bản trong `range`) chỉ được coi là đã dịch khi mọi từ của
  nó nằm trong bảng thuật ngữ. Có thể khớp cụm nhiều từ như `doanh thu`. Mục còn lại là chưa dịch
  được.
- Không mục nào dịch được: lệnh trả `unsupported` ("chưa dịch được văn bản này"). Kết quả không trả
  nguyên văn, không ghi ô đích và không tạo bước hoàn tác.
- Một phần dịch được: lệnh trả `partial`. Kết quả nêu số mục đã dịch và địa chỉ các ô chưa dịch
  được. Chỉ ô đã dịch được ghi vào vùng đích, trong một bước hoàn tác.
- Mọi mục dịch được: lệnh trả `done-with-text` như hiện nay.

Có thay đổi hành vi với kịch bản đang dựa vào việc lệnh luôn thành công: chúng sẽ nhận `unsupported`
hoặc `partial`. Đây là sửa lỗi, không phải **BREAKING** về tệp.

Ngoài phạm vi: dịch thật bằng dịch vụ hoặc AI (cần Shield AI và quyết định nhà cung cấp), mở rộng
bảng thuật ngữ, và giao diện hộp thoại Dịch, ngoài việc hiện đúng kết quả lệnh trả về.

## Agent đã chọn, PIC cần xác nhận

- Kết quả một phần (`partial`) ghi các ô dịch được và để trống ô chưa dịch được. Cách khác là từ chối
  cả lệnh khi có bất kỳ ô nào không dịch được.
- Mục có một số từ không nằm trong bảng thuật ngữ được coi là chưa dịch được. Hiện nay lệnh trả kiểu
  lai như `Báo cáo Month`; sau sửa không trả kiểu đó nữa.
- `from` phải khác `to`. Nếu cùng ngôn ngữ thì lệnh trả `unsupported`.
- Giữ tên lệnh và nút Dịch. Không ẩn tính năng dù hiện chỉ có bảng thuật ngữ.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `engine/command-registry`: requirement "Results report warnings and unsupported outcomes" thêm
  scenario cho lệnh Dịch: ngôn ngữ chưa hỗ trợ, văn bản không dịch được, vùng dịch được một phần, và
  văn bản dịch được.

## Impact

- `crates/engine/src/cmd/collab_extra.rs`: `translate_phrase`, `translate_cmd`, `TRANSLATE_PARAMS`.
- `crates/i18n/locales/vi-VN.toml`: chuỗi mới qua `t!`.
- `docs/huong-dan-su-dung/README.md`, `docs/feature-matrix.md`: ghi rõ Dịch chỉ dùng bảng thuật ngữ
  cài sẵn, nếu hai tài liệu này có nhắc.
