# VietCell Windows preview

Giải nén toàn bộ thư mục, mở `vietcell.exe`, rồi chọn Tệp → Mở để mở `Demo.xlsx`.
Bạn cũng có thể chạy `vietcell.exe Demo.xlsx` từ thư mục đã giải nén. Bản preview không
cần cài đặt; ứng dụng cần Windows có trình điều khiển đồ họa tương thích.

Trong workbook mẫu, thay điểm Toán ở D2 để xem tổng ở G2 và named LAMBDA ở H2 cập nhật.
J2 chứa mảng động SEQUENCE. Ctrl+F1 thu/mở ribbon, Ctrl+S lưu, Ctrl+Z hoàn tác, F9 tính
lại. Thanh công thức có nút chèn hàm; tab Công thức có thư viện hàm và quản lý tên vùng.

Đây là bản dùng thử trong giai đoạn hoàn thiện MVP. Bộ tính nạp 516 tên hàm; số lượng
này không có nghĩa mọi hàm đã đạt đầy đủ tính tương thích Excel. In/PDF, biểu đồ/PivotTable,
một số định dạng file, chức năng Việt Nam, AI và cộng tác còn đang phát triển. Xem
`demo-progress.md` và repo để biết phạm vi đã kiểm chứng. Việc đổi định dạng hoặc lưu file
bên ngoài có thể cần xác nhận chuyển đổi trong ứng dụng.

Đây là build preview theo profile dev đã tối ưu cho vòng phát triển, chưa phải gói cài đặt
production có chữ ký hoặc kênh tự cập nhật. `BUILD-INFO.json` ghi commit, profile và SHA-256
các binary; file `.sha256` bên cạnh ZIP kiểm tra tính toàn vẹn bản tải về. Giữ lại thư mục
`third_party` và `ATTRIBUTION.md` khi phân phối bản preview.

CI tạo ZIP Windows sau khi các bước kiểm tra trên Windows đạt yêu cầu; có thể tải ở phần
Artifacts của run tương ứng. Các bản preview được phát hành còn có link tải trong GitHub Releases.

Để đóng gói từ source trên Windows, chạy `cargo build --locked -p vietcell -p vietcell-cli`,
sau đó `powershell -File tools/package-windows-preview.ps1`. Script tạo workbook mẫu qua
CLI thật và từ chối gói gắn commit khi working tree chưa sạch. `-AllowDirty` chỉ dùng cho
gói kiểm tra local và đánh dấu rõ `worktree` trong tên file cùng manifest.
