# Design

## Bối cảnh

`tools/ci/release_policy.py::names()` là nguồn duy nhất cho tên asset; `release_package.py`,
`publish_release.py` và kiểm tra release đã publish đều lấy từ đó. Workflow `Release` có ba
job `resolve` → `package` (Windows) → `deliver`; bản rehearsal trên main được giữ lại dưới
artifact `VietCell-release-<tag>-<sha>-<attempt>` để tag sau đó promote mà không build lại.

## Quyết định

1. **Tên asset**: `names(tag)` trả về danh sách đầy đủ (3 ZIP, 3 checksum, 1 manifest);
   thêm `archive_name(tag, platform)` và `manifest_name(tag)`. App id cố định `vietcell`,
   version = tag bỏ `v`. Tên artifact nội bộ của Actions giữ nguyên để không phá promotion.
2. **Matrix build**: job `package` chạy matrix 3 runner (windows-2025, macos-15 arm64,
   ubuntu-24.04), mỗi runner build `vietcell` + `vietcell-cli`, đóng gói, chạy demo CLI và
   kiểm tra gói của mình (`release_package.py --platform`), upload artifact tạm 1 ngày.
   `fail-fast` để một nền tảng lỗi dừng cả release.
3. **Job `assemble`** (ubuntu): tải đủ 3 gói, kiểm tra lại toàn bộ, ghi manifest schema 2
   (danh sách `packages` theo nền tảng) và upload artifact `VietCell-release-...` như cũ.
   `deliver` chỉ đọc artifact này nên logic draft → publish giữ nguyên.
4. **Script đóng gói**: `tools/package-release.ps1` dùng PowerShell 7 trên cả 3 OS (vẫn
   chạy được bằng Windows PowerShell 5.1 trên Windows). Nền tảng lấy từ dòng `host:` của
   `rustc -vV` vì binary trong `target/release` là của host target. Windows nén bằng
   `Compress-Archive` như trước; Linux/macOS nén bằng `zip -qrX` để giữ bit thực thi.
5. **Dirty tree**: profile `release` luôn từ chối working tree bẩn. Profile dev giữ
   `-AllowDirty` và hậu tố `-worktree` vì không bao giờ đưa lên Releases.
6. **Linux**: cài `libwayland-dev libxkbcommon-dev pkg-config` như job CI native.
   **macOS**: runner `macos-15` không chắc có lệnh `python`; tạo shim tới `python3` trước
   bước `rust-env` (dùng `shell: python`).
7. **README trong gói**: Windows giữ `docs/windows-release.md`; Linux/macOS dùng
   `docs/unix-release.md` (cách chạy, gỡ quarantine trên macOS, yêu cầu driver đồ họa).

8. **Kiểm chứng trước merge**: các bước build/đóng gói/kiểm tra theo nền tảng nằm trong
   composite action `.github/actions/package-release`, dùng chung cho `Release` và workflow
   mới `Package smoke`. `Package smoke` chạy trên PR chạm vào tooling đóng gói (và chạy tay
   được), build cả ba nền tảng với tag giả `v0.0.0-smoke.<run>`, không publish, giữ ZIP 7
   ngày để thử tay. Không thêm vào `ci-gate` để PR thường không tốn phút macOS.

9. **Locale của demo**: CLI chọn locale theo `LC_ALL`/`LANG`; runner macOS là `en_US` nên
   kịch bản vi-VN (`LAMBDA(x;x*2)`) lỗi (Package smoke lần 1). Script đóng gói đặt
   `LC_ALL=vi_VN.UTF-8` cho riêng tiến trình demo trên mọi nền tảng.

## Rủi ro

- macOS arm64 chưa có trong `ci-gate` (`assurance.yml` chỉ build macOS Intel bản debug);
  `Package smoke` là nơi duy nhất build macOS arm64 trước khi merge.
- Gói macOS chưa ký/notarize: người dùng phải gỡ quarantine thủ công; ghi trong README.
- Thời gian release tăng (3 runner song song, macOS tính phút cao hơn).
