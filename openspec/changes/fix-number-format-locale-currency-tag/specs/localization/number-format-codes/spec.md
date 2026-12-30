## ADDED Requirements

### Requirement: Thẻ tiền tệ và locale trong ngoặc vuông được đọc

Mã định dạng SHALL nhận thẻ `[$<ký hiệu>-<mã locale>]`, `[$<ký hiệu>]` và `[$-<mã locale>]`, với mã
locale là số thập lục phân. Ký hiệu trong thẻ SHALL được in tại vị trí của thẻ, thẻ không có ký hiệu
SHALL NOT in gì, và chữ trong thẻ SHALL NOT được đọc thành trường ngày giờ. Mã SHALL được lưu nguyên
văn.

#### Scenario: Mã tiền đồng của Excel vi-VN được nhận và hiển thị

- **WHEN** locale dữ liệu là vi-VN, A1 chứa 1500000 và lệnh `home.numberFormat` chạy với
  `code="#,##0 [$₫-42A]"` trên A1
- **THEN** lệnh thành công, A1 hiển thị `1.500.000 ₫` và mã định dạng của A1 là `#,##0 [$₫-42A]`

#### Scenario: Ký hiệu đứng trước số

- **WHEN** locale dữ liệu là vi-VN, A1 chứa 1500000 và được định dạng `[$₫-42A] #,##0`, A2 chứa 1500000
  và được định dạng `[$₫]#,##0`
- **THEN** A1 hiển thị `₫ 1.500.000` và A2 hiển thị `₫1.500.000`

#### Scenario: Chữ trong thẻ không thành trường ngày giờ

- **WHEN** locale dữ liệu là vi-VN, A1 chứa 1500000 và được định dạng `#,##0.00 [$USD-409]`
- **THEN** A1 hiển thị `1.500.000,00 USD`

#### Scenario: Thẻ chỉ có mã locale không in gì

- **WHEN** locale dữ liệu là vi-VN, A1 chứa 46070 và được định dạng `[$-42A]dd/mm/yyyy`
- **THEN** A1 hiển thị `17/02/2026`

#### Scenario: XLSX lưu và mở lại giữ nguyên mã

- **WHEN** sổ có A1 định dạng `#,##0 [$₫-42A]` được lưu XLSX rồi mở lại
- **THEN** `numFmt` trong `xl/styles.xml` có `formatCode` là `#,##0 [$₫-42A]` và A1 sau khi mở lại hiển
  thị `1.500.000 ₫`

#### Scenario: Thẻ sai bị từ chối, ô giữ định dạng cũ

- **WHEN** A1 đang định dạng `0.00` và lệnh `home.numberFormat` chạy với `code="#,##0 [$₫-42G]"`
- **THEN** lệnh thất bại với thông báo mã định dạng không hợp lệ và A1 vẫn định dạng `0.00`
