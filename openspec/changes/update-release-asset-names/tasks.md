# Tasks

## 1. Tên asset

- [x] 1.1 `release_policy.py`: `archive_name`, `manifest_name`, `names()` trả đủ 7 asset theo format `vietcell-<version>-<platform>.zip`
- [x] 1.2 `release_package.py`: kiểm tra theo nền tảng (binary, bit thực thi Unix, `platform` trong BUILD-INFO), chế độ `--platform`, manifest schema 2
- [x] 1.3 `publish_release.py`: release notes liệt kê SHA-256 từng nền tảng
- [x] 1.4 `test_release.py`: ghim tên literal, fixture 3 nền tảng, thiếu nền tảng / mất bit thực thi bị từ chối

## 2. Đóng gói

- [x] 2.1 Đổi `tools/package-windows-preview.ps1` thành `tools/package-release.ps1`, nhận nền tảng từ `rustc -vV`, `.exe` chỉ trên Windows, nén giữ quyền thực thi trên Unix
- [x] 2.2 Profile `release` từ chối working tree bẩn kể cả khi có `-AllowDirty`
- [x] 2.3 Thêm `docs/unix-release.md`; cập nhật `docs/windows-release.md`, `docs/windows-preview.md`, `docs/ci-cd.md`

## 3. Workflow

- [x] 3.1 `release.yml`: job `package` matrix 3 nền tảng, job `assemble` ghi manifest, `deliver` đọc artifact của `assemble`
- [x] 3.2 `preview.yml`: dùng script mới
- [x] 3.4 Composite action `package-release` dùng chung; workflow `Package smoke` build 3 nền tảng trên PR
- [x] 3.3 Chạy actionlint ghim phiên bản và `python -m unittest discover -s tools/ci -p 'test_*.py'`

## 4. Xác minh

- [x] 4.1 Sau merge: rehearsal `Release` dry run trên main, kiểm tra đủ 3 ZIP đúng tên và chạy được
      (2026-12-29: dry run 52549390744 trên b232a18 đạt cả 3 nền tảng; tên đúng `vietcell-0.1.0-<platform>.zip`;
      "chạy được" = demo CLI chạy trong bước đóng gói của từng nền tảng; chưa ai mở ứng dụng giao diện bằng tay)
