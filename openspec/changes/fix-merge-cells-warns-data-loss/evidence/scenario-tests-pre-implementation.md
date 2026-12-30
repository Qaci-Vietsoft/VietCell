# Scenario test viết trước cài đặt: fix-merge-cells-warns-data-loss (RT-EDIT-17)

> Đây là bằng chứng của **agent kiểm thử độc lập**, không phải QA đã được chấp nhận. PIC chưa đọc
> các test này. Change **chưa có G1** (chưa có phê duyệt của người cho proposal/delta), nên mọi kết
> quả dưới đây chỉ là kiểm tra tạm (provisional).

- Ngày chạy: 30/12/2026, Windows 11, `rustc 1.100.1`.
- Commit gốc khi viết test: `479cc77430b0cfaa0230b3202d4d99e4bbe7cb3a` (nhánh
  `fix-merge-cells-warns-data-loss`, chưa có code sửa lỗi).
- Đầu vào agent đã đọc: `proposal.md`, delta `specs/engine/command-registry/spec.md`, test có sẵn
  trong `crates/engine/tests/` (đặc biệt `merge_borders_scenarios.rs`), kiểu công khai
  `CommandOutcome`/`FormattedOutcome`. Không đọc `design.md`, `tasks.md`, diff hay ghi chú của agent
  cài đặt.
- Tệp test: `crates/engine/tests/fix_merge_cells_warns_data_loss_scenarios.rs`
  - sha256: `872ec82d4f51f88c249da91d611febebb68dc0d79e171c35837dd3b281a2dfbd`

## Scenario ↔ test

| Scenario (delta) | Test | Kết quả trước cài đặt |
|---|---|---|
| Gộp ô có dữ liệu báo các ô bị xoá giá trị | `scenario_gop_o_co_du_lieu_bao_cac_o_bi_xoa_gia_tri` | Đỏ |
| Gộp theo hàng và gộp căn giữa cũng báo ô bị xoá giá trị | `scenario_gop_theo_hang_va_gop_can_giua_cung_bao_o_bi_xoa_gia_tri` (chạy `home.mergeAcross` và `home.mergeCenter`, mỗi lệnh trên một sổ riêng) | Đỏ |
| Gộp ô không mất dữ liệu thì không cảnh báo mất dữ liệu | `scenario_gop_o_khong_mat_du_lieu_thi_khong_canh_bao_mat_du_lieu` | **Đạt ngay** (test giữ hồi quy) |

Ba scenario cũ (tiếng Anh) của requirement không đổi nên không viết test mới.

Cách kiểm:

- Lệnh chạy qua `Session::execute`; kết quả đọc từ `CommandOutcome::format` với danh mục tiếng
  Việt. Đây là trạng thái (`done-with-warnings`) mà dòng lệnh và giao diện tác tử báo; giao diện
  cũng hiển thị từ cùng kết quả này. Không có test riêng chạy tệp thực thi CLI hay giao diện (xem
  mục cần người xem).
- "Cảnh báo nêu B1 và A2, không nêu A1 hay B2": cảnh báo được tách thành từ theo ký tự không phải
  chữ/số, nên `A12` không bị tính là `A1`, nhưng `A1:B2` bị tính là nêu cả `A1` và `B2`.
- Scenario 3 dùng `home.fillColor colour=FFFF00` để tô nền B1. Vì không có vùng gộp sẵn để hấp thụ,
  cảnh báo duy nhất lệnh gộp có thể có ở đây là cảnh báo mất dữ liệu; test vì vậy đòi trạng thái
  `done` (thành công không cảnh báo). Test đạt ngay trên code hiện tại, đúng như mong đợi: nó chỉ chặn
  việc cài đặt báo nhầm khi không mất gì.

## Lệnh đã chạy và kết quả

```
CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-d \
  cargo test -p vietcell-engine --test fix_merge_cells_warns_data_loss_scenarios
```

Kết quả: biên dịch được, `1 passed; 2 failed`. Lỗi chính:

```
scenario_gop_o_co_du_lieu_bao_cac_o_bi_xoa_gia_tri:
  merging over data must be success with warnings, not plain success:
  FormattedOutcome { status: "done", text: "Đã hoàn tất", warnings: [], ... }
  left: "done"  right: "done-with-warnings"
scenario_gop_theo_hang_va_gop_can_giua_cung_bao_o_bi_xoa_gia_tri:
  (cùng lỗi, ở lệnh đầu tiên home.mergeAcross)
  left: "done"  right: "done-with-warnings"
```

Kết quả đỏ khớp mô tả lỗi RT-EDIT-17 (lệnh báo `done`, không cảnh báo).

## Cần người xem

- Cảnh báo hiện trên giao diện (thanh trạng thái/hộp thông báo) sau khi gộp: test chỉ kiểm kết quả
  lệnh, không kiểm cách giao diện trình bày nó.
- Đường dòng lệnh và giao diện tác tử không được chạy riêng; chúng dùng cùng `CommandOutcome`.

## Câu hỏi cho PIC

1. Theo scenario, cảnh báo "không nêu A1 hay B2". Nếu cảnh báo trích cả vùng gộp (ví dụ "Gộp
   A1:B2 đã xoá giá trị ở B1, A2"), test sẽ coi đó là có nêu A1 và B2 và báo không đạt. PIC xác nhận
   cảnh báo không được trích vùng gộp, hay cho phép trích vùng?
2. Mục "quá nhiều ô thì nêu vài ô đầu và tổng số" (proposal) không có scenario nên không có test.
