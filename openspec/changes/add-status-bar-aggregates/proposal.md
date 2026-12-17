# Proposal

## Why

Trong Excel, chọn một vùng số là thấy ngay Tổng, Trung bình, Đếm ở thanh trạng thái. Đây là
cách người dùng kiểm tra nhanh số liệu mà không cần gõ công thức. Spec `ui/application-shell`
đã yêu cầu thanh trạng thái hiện các giá trị tổng hợp của vùng chọn, nhưng chưa cài đặt: thanh
trạng thái hiện chỉ có dòng hướng dẫn. Requirement hiện nói "documented configurable set" mà
chưa nêu tập đó.

App: VietCell. CEL-10.2 (WBS 2.11 View — thanh công thức và các thành phần khung cửa sổ).
Đợt: MVP. PIC: HuyNV99. Nhánh: `add-status-bar-aggregates`.

## What Changes

- Thanh trạng thái hiện Trung bình, Đếm và Tổng của vùng chọn (mặc định), cùng Đếm số, Nhỏ
  nhất, Lớn nhất khi người dùng bật bằng menu chuột phải trên thanh trạng thái.
- Số hiển thị theo locale đang dùng (vi-VN: `1.234,5`).
- Lựa chọn bật/tắt được lưu trong cài đặt ứng dụng.
- Vùng chọn cả cột hoặc cả trang tính chỉ duyệt phần có dữ liệu.
- Thêm requirement ghi rõ tập tổng hợp; requirement gốc giữ nguyên.

**Ngoài phạm vi**: thanh tiến trình cho thao tác dài và báo trạng thái tính toán thủ công
(cùng requirement, change khác lo); tổng hợp trên nhiều vùng không liền kề chỉ tính vùng đang
hoạt động.

## Capabilities

### New Capabilities

### Modified Capabilities
- `ui/application-shell`: thêm hai requirement nêu rõ "documented configurable set" của
  requirement thanh trạng thái: tập mặc định, tập bật thêm được và cách tính theo loại ô.

## Impact

- `crates/ui/src/shell.rs` (thanh trạng thái), tính toán tổng hợp trên ô hiện có
  (`SheetCells::within_used`).
- Cài đặt ứng dụng (lưu lựa chọn), `crates/i18n/locales/vi-VN.toml`.
