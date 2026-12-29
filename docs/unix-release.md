# VietCell cho macOS arm64 và Linux x64

Giải nén toàn bộ thư mục, mở terminal trong thư mục `VietCell` rồi chạy `./vietcell`, hoặc
`./vietcell Demo.xlsx` để mở workbook mẫu. `./vietcell-cli` là giao diện dòng lệnh;
`demo-formulas.vcs` là kịch bản đã chạy khi đóng gói.

VietCell chọn locale theo `LC_ALL`/`LANG`. Kịch bản mẫu viết theo quy ước Việt Nam (dấu `;`
giữa đối số, `9,25`), nên khi máy đặt `en_US` hãy chạy
`LC_ALL=vi_VN.UTF-8 ./vietcell-cli script < demo-formulas.vcs`.

- **macOS (Apple Silicon)**: gói chưa ký số và chưa notarize. Nếu macOS chặn mở, chạy
  `xattr -dr com.apple.quarantine VietCell` trên thư mục đã giải nén rồi mở lại.
- **Linux x64**: cần trình điều khiển đồ họa hỗ trợ Vulkan hoặc OpenGL và phiên Wayland
  hoặc X11.

Đây là binary tối ưu bằng Cargo profile `release`. `BUILD-INFO.json` ghi phiên bản, nền
tảng, commit nguồn, kết quả demo CLI và SHA-256 của hai binary. File `.zip.sha256` và
manifest đính kèm GitHub Release dùng để đối chiếu bản tải về. Giữ `ATTRIBUTION.md` và
`third_party` khi phân phối lại.

Tag có hậu tố như `-rc.1` được đánh dấu pre-release. Phiên bản phát hành không có nghĩa là
toàn bộ MVP đã hoàn tất; xem `demo-progress.md` và tài liệu trong repo để biết phạm vi đã
kiểm chứng. Gói hiện chưa có chữ ký số, trình cài đặt hoặc kênh tự cập nhật.

Đóng gói từ source đã commit (cần PowerShell 7 và lệnh `zip`):

```sh
cargo build --locked --release -p vietcell -p vietcell-cli
pwsh -NoProfile -File tools/package-release.ps1 -BuildProfile release -Version v0.1.0-rc.1
```
