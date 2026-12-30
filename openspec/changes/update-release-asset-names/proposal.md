# Proposal

## Why

DevOps yêu cầu mọi bản build mới đưa lên GitHub Releases đặt tên asset theo một format
chung `<app-id>-<version>-<platform>.zip`, mặc định có ba ZIP cho Windows, macOS và Linux,
ví dụ `vietcell-1.2.0-windows-x64.zip`, `vietcell-1.2.0-macos-arm64.zip`,
`vietcell-1.2.0-linux-x64.zip`.

Hiện tại workflow `Release` chỉ build Windows và đặt tên `VietCell-v0.1.0-Windows-x64.zip`
(chữ hoa, có tiền tố `v`, sai thứ tự hoa/thường của platform). Các bản bàn giao đã đưa lên
thủ công còn có hậu tố `-handoff.N` và `-worktree` (build từ working tree chưa commit), nên
không đối chiếu được với source. Phiên bản app hiện là `0.1.0` (`apps/vietcell`,
`apps/vietcell-cli`), chưa có tag `v*` nào.

## What Changes

- Tên asset release theo đúng format DevOps: `vietcell-<version>-<platform>.zip`, chữ
  thường, `<version>` là tag SemVer bỏ chữ `v` (`v0.1.0-rc.1` → `0.1.0-rc.1`). Mỗi ZIP kèm
  `<zip>.sha256`; manifest đổi thành `vietcell-<version>-manifest.json`.
- Workflow `Release` build và đóng gói ba nền tảng mặc định: `windows-x64` (windows-2025),
  `macos-arm64` (macos-15), `linux-x64` (ubuntu-24.04). Một job gộp kiểm tra cả ba gói rồi
  mới ghi manifest; release chỉ public khi đủ cả ba ZIP, ba checksum và manifest.
- Script đóng gói đổi thành `tools/package-release.ps1` (PowerShell 7, chạy được cả ba hệ
  điều hành), tự nhận nền tảng từ host target của `rustc`, giữ quyền thực thi cho binary
  Linux/macOS trong ZIP.
- **BREAKING** cho người đóng gói thủ công: `-BuildProfile release` từ chối working tree
  bẩn; `-AllowDirty` chỉ còn cho gói dev local. Không còn ZIP release có hậu tố `-worktree`.
- Các asset khác (ví dụ PDF hướng dẫn) vẫn có thể thêm tay vào release.

## Capabilities

### New Capabilities

- `platform/release-packaging`: tên và bộ asset bắt buộc của một GitHub Release có phiên bản.

### Modified Capabilities

(none)

## Out of scope

- Đổi tên asset của các release `handoff-*` và `latest` đã phát hành.
- Nâng phiên bản app (vẫn `0.1.0`).
- Chữ ký số, notarization macOS, `.app` bundle, trình cài đặt, tự cập nhật.
- Thêm macOS vào `ci-gate`; macOS chỉ được build/kiểm tra trong workflow `Release`.
