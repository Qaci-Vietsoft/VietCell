# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy lưu sổ tính thành XLSX (định dạng mặc định, TC_FILE_01)
**âm thầm bỏ** một số thiết lập của trang tính. Mở lại thì các thiết lập đó mất hết, không có cảnh
báo nào:

- Ràng buộc dữ liệu (danh sách, số, ngày, giờ, độ dài, công thức) cùng mức cảnh báo và thông báo.
  Mở lại, ô nhập được giá trị sai (RT-X-04, trùng EDIT-05; ảnh hưởng TC_DATA_05, TC_INS_08).
- Cố định/chia khung, mức thu phóng, ẩn/hiện đường lưới, ẩn/hiện tiêu đề hàng cột (RT-X-04, trùng
  EDIT-31, FILE-13; ảnh hưởng TC_VIEW_02).
- Phân cấp hàng/cột (nhóm, trạng thái thu gọn, vị trí hàng tổng) nên tổng phụ mất cấu trúc
  (RT-ANA-07; ảnh hưởng TC_DATA_08).

Spec `io/spreadsheet-package` đã yêu cầu "Everything the model carries round-trips", nêu rõ
"frozen panes and outlines" và "validation". Mô hình trang tính đã có các thuộc tính này
(`Sheet::validations`, `freeze`, `view_zoom`, `show_gridlines`, `show_headings`, `outlines`), nhưng
lớp tệp (`crates/io`) không có chỗ chứa nên không ghi ra cũng không đọc vào. Vì vậy đây là lỗi cài
đặt.

App: VietCell. Mã lỗi: RT-X-04, RT-ANA-07. PIC: HuyNV99. Nhánh:
`fix-xlsx-sheet-settings-round-trip`.

## What Changes

- Lưu XLSX ghi thêm, theo dạng chuẩn của định dạng gói:
  - ràng buộc dữ liệu của từng trang: loại, giới hạn, công thức hoặc danh sách, mức cảnh báo,
    tiêu đề và nội dung thông báo lỗi, thông báo nhập, hiện mũi tên chọn;
  - khung nhìn trang: điểm cố định khung, mức thu phóng, đường lưới, tiêu đề hàng cột;
  - phân cấp: cấp của từng hàng/cột, trạng thái thu gọn, hàng tổng ở dưới/cột tổng ở phải.
- Mở XLSX đọc lại đúng các phần trên, kể cả từ tệp do ứng dụng bảng tính khác ghi.
- Lưu rồi mở lại cho kết quả tương đương: ràng buộc kiểu chặn vẫn chặn, khung vẫn cố định, nhóm
  vẫn thu gọn đúng như trước khi lưu.
- Thuộc tính trong tệp không đọc được (ví dụ ràng buộc với công thức sai cú pháp) được bỏ qua kèm
  cảnh báo nêu tên trang và vùng, không làm hỏng việc mở cả tệp.

Không **BREAKING**. Tệp cũ (không có các phần này) mở như trước.

## Không làm

- Lưu ảnh (RT-ANA-08), sổ có ô ở xa không lưu được (RT-X-01): change riêng.
- Bộ lọc tự động, bảng, bình luận luồng, biểu đồ, pivot, sparkline, ảnh nền, kiểu ô tự đặt, bảo
  vệ sổ tính (RT-EDIT-29, RT-X-07, RT-ANA-10, RT-EDIT-18, RT-EDIT-16): mức Trung bình, change sau.
- Ràng buộc dữ liệu khi dán/điền (RT-EDIT-06) và vùng ràng buộc không dịch khi chèn hàng
  (RT-EDIT-20): change riêng.
- Không đổi cách lưu các định dạng khác (.xls, .ods, .csv).

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `io/spreadsheet-package`: requirement "Everything the model carries round-trips" thêm scenario
  cho ràng buộc dữ liệu, khung nhìn trang và phân cấp; nội dung requirement giữ nguyên.

## Impact

- Mã: `crates/io/src/lib.rs` (thêm trường vào `FileSheet`/`FileLayout`), bộ ghi
  `crates/io/src/spreadsheet.rs`, `crates/io/src/layout.rs`, bộ đọc trong `crates/io/src/package*`,
  phần chuyển đổi sổ tính ↔ tệp trong `crates/engine/src/cmd/file.rs`.
- Test: scenario test của agent kiểm thử độc lập (lưu rồi mở lại bằng lệnh); test đọc tệp mẫu do
  ứng dụng khác ghi.
- Tài liệu: `docs/file-formats.md` (bảng những gì được lưu), mục "chưa lưu được" trong
  `docs/huong-dan-su-dung/README.md`.
