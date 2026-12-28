# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy ảnh chèn vào sổ tính **không được lưu vào XLSX** (RT-ANA-08;
ảnh hưởng TC_INS_03, TC_FILE_01). Lệnh `object.insertImage` chỉ ghi đường dẫn tệp ảnh và chuỗi
`bytes:<kích thước>` vào tên ẩn `_vc_objects`. Hậu quả:

- Mở tệp trong Excel hay ứng dụng khác thì không có ảnh.
- Mở lại trong VietCell trên máy khác, hoặc sau khi tệp ảnh gốc bị đổi tên/xoá, thì ảnh mất.
- Ảnh trong tệp do ứng dụng khác ghi không được đọc vào.

Spec `model/visual-objects` yêu cầu "An image object SHALL store its source bytes and format
unchanged" và "the stored bytes are byte-identical to the source file". Cài đặt hiện tại không
lưu dữ liệu ảnh, nên đây là lỗi cài đặt.

App: VietCell. Mã lỗi: RT-ANA-08. PIC: HuyNV99. Nhánh: `fix-xlsx-embed-pictures`.

## What Changes

- Khi chèn ảnh, sổ tính giữ **dữ liệu ảnh gốc** (PNG, JPEG, GIF; tối đa 20 MB như giới hạn hiện
  có), không còn phụ thuộc tệp trên đĩa. Đường dẫn chỉ còn là thông tin nguồn.
- Lưu XLSX ghi ảnh thành ảnh thật của định dạng gói (phần drawing + media), neo đúng ô, đúng kích
  thước hiển thị, kèm văn bản thay thế. Dữ liệu ảnh ghi nguyên byte, không mã hoá lại.
- Mở XLSX đọc ảnh từ phần drawing (do VietCell hay ứng dụng khác ghi) thành đối tượng ảnh có dữ
  liệu, neo, kích thước và văn bản thay thế.
- Ảnh vượt giới hạn hoặc định dạng không hỗ trợ trong tệp được báo theo từng đối tượng (vị trí,
  lý do), phần còn lại của tệp vẫn mở. Giữ requirement "Object counts and sizes are bounded".
- Sổ đã lưu bằng bản cũ (chỉ có đường dẫn): khi mở, nếu tệp ảnh còn ở đường dẫn đó thì nạp dữ
  liệu ảnh; nếu không thì báo ảnh thiếu, nêu đường dẫn, thay vì im lặng.
- In và xuất PDF dùng dữ liệu ảnh đã lưu.

Không **BREAKING** về lệnh. `object.insertImage` giữ tham số.

## Không làm

- Đối tượng không dịch khi chèn/xoá hàng (RT-ANA-01): change riêng.
- Hình khối, hộp văn bản, WordArt, biểu tượng, biểu đồ vẫn lưu như hiện nay (tên ẩn); ghi thành
  đối tượng gốc của định dạng gói là change sau (RT-X-07).
- Cắt ảnh (crop) nếu chưa có trong mô hình: không thêm ở change này.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `model/visual-objects`: requirement "Images are placed, scaled and cropped without re-encoding"
  thêm scenario lưu/mở lại, mở trong ứng dụng khác, đọc ảnh từ tệp ứng dụng khác, tệp nguồn bị
  xoá; nội dung requirement giữ nguyên.

## Impact

- Mã: `crates/engine/src/cmd/visual_objects.rs` (lưu dữ liệu ảnh), mô hình sổ tính
  (`crates/model`) nơi giữ dữ liệu ảnh, `crates/io` (ghi/đọc drawing và media),
  `crates/engine/src/cmd/file.rs` (chuyển đổi), `crates/engine/src/printing/drawings.rs` (vẽ từ dữ
  liệu đã lưu).
- Bộ nhớ: ảnh nằm trong bộ nhớ của sổ; ảnh được chia sẻ (`Arc`) giữa các bản chụp hoàn tác, không
  sao chép.
- Tài liệu: `docs/file-formats.md`, mục chưa lưu được trong `docs/huong-dan-su-dung/README.md`.
