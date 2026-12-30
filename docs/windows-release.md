# VietCell for Windows x64

Giải nén toàn bộ thư mục và mở `vietcell.exe`. Chọn Tệp → Mở để xem `Demo.xlsx`,
hoặc chạy `vietcell.exe Demo.xlsx`. Gói portable cần Windows và driver đồ họa tương thích.

Đây là binary tối ưu bằng Cargo profile `release`. `BUILD-INFO.json` ghi phiên bản,
commit nguồn, kết quả demo CLI và SHA-256 của hai binary. File `.zip.sha256` và manifest
đính kèm GitHub Release dùng để đối chiếu bản tải về. Giữ `ATTRIBUTION.md` và `third_party`
khi phân phối lại.

Tag có hậu tố như `-rc.1` được đánh dấu pre-release. Phiên bản phát hành không có nghĩa là
toàn bộ MVP đã hoàn tất; xem `demo-progress.md` và tài liệu trong repo để biết phạm vi đã
kiểm chứng. Gói hiện chưa có chữ ký số, trình cài đặt hoặc kênh tự cập nhật.

Để thử tính toán, thay điểm Toán ở D2 trong workbook mẫu, xem G2 và H2 cập nhật.
Ctrl+S lưu, Ctrl+Z hoàn tác, F9 tính lại, Ctrl+F1 thu/mở ribbon. `vietcell-cli.exe`
cung cấp giao diện dòng lệnh; `demo-formulas.vcs` là kịch bản đã chạy khi đóng gói.

Đóng gói từ source đã commit trên Windows:

```powershell
cargo build --locked --release -p vietcell -p vietcell-cli
powershell -NoProfile -File tools/package-release.ps1 -BuildProfile release -Version v0.1.0-rc.1
```

Script tạo `vietcell-0.1.0-rc.1-windows-x64.zip` và từ chối đóng gói release khi working tree
chưa sạch.
