# Scenario test viết trước cài đặt: fix-translate-reports-untranslated (RT-EDIT-28)

> Đây là bằng chứng của **agent kiểm thử độc lập**, không phải QA đã được chấp nhận. PIC chưa đọc
> các test này. Change **chưa có G1** (chưa có phê duyệt của người cho proposal/delta), nên mọi kết
> quả dưới đây chỉ là kiểm tra tạm (provisional).

- Ngày chạy: 30/12/2026, Windows 11, `rustc 1.100.1`.
- Commit gốc khi viết test: `76f824e56509c6d37284e6bea4876839411d0e9a` (nhánh
  `fix-translate-reports-untranslated`, chưa có code sửa lỗi).
- Đầu vào agent đã đọc: `proposal.md`, delta `specs/engine/command-registry/spec.md`, test có sẵn
  trong `crates/engine/tests/`, chữ ký tham số công khai của `review.translate` (`text`, `range`,
  `from`, `to`, `destination`). Không đọc `design.md`, `tasks.md`, diff hay ghi chú của agent cài đặt.
- Tệp test: `crates/engine/tests/fix_translate_reports_untranslated_scenarios.rs`
  - sha256: `f5d2d326004b0b08db99e50f8309c861b75f3cfb7880487c07e83dc8a56b734f`

## Scenario ↔ test

| Scenario (delta) | Test | Kết quả trước cài đặt |
|---|---|---|
| Dịch sang ngôn ngữ chưa hỗ trợ bị từ chối | `scenario_dich_sang_ngon_ngu_chua_ho_tro_bi_tu_choi` | Đỏ |
| Văn bản không dịch được không được báo là thành công | `scenario_van_ban_khong_dich_duoc_khong_duoc_bao_la_thanh_cong` | Đỏ |
| Vùng chỉ dịch được một phần báo phần còn lại | `scenario_vung_chi_dich_duoc_mot_phan_bao_phan_con_lai` | Đỏ |
| Văn bản dịch được vẫn trả bản dịch | `scenario_van_ban_dich_duoc_van_tra_ban_dich` | **Đạt ngay** (test giữ hồi quy) |

Ba scenario cũ (tiếng Anh) của requirement không đổi nên không viết test mới.

Cách kiểm:

- Tham số truyền dạng văn bản như dòng lệnh (`ParamValues::from_text`); trạng thái đọc từ
  `CommandOutcome::format` (danh mục tiếng Việt), là trạng thái dòng lệnh và giao diện tác tử báo.
- "B1 không đổi": B1 được đặt sẵn `cũ` trước khi chạy lệnh, để "không đổi" có nghĩa.
- "Lịch sử hoàn tác không thêm bước nào": so `history().undo_len()` trước và sau.
- "Nói văn bản chưa dịch được": test **không** đòi đúng câu chữ của proposal; nó đòi trạng thái
  `unsupported`, kết quả không phải `DoneWithText`, chữ kết quả không rỗng và khác `Xin chào`.
- "Nêu A2": chữ kết quả và cảnh báo được tách thành từ; phải có từ `A2`.

## Lệnh đã chạy và kết quả

```
CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-d \
  cargo test -p vietcell-engine --test fix_translate_reports_untranslated_scenarios
```

Kết quả: biên dịch được, `1 passed; 3 failed`. Lỗi chính:

```
scenario_dich_sang_ngon_ngu_chua_ho_tro_bi_tu_choi:
  FormattedOutcome { status: "done-with-text", text: "Revenue", ... }
  left: "done-with-text"  right: "unsupported"
scenario_van_ban_khong_dich_duoc_khong_duoc_bao_la_thanh_cong:
  FormattedOutcome { status: "done-with-text", text: "Xin chào", ... }
  left: "done-with-text"  right: "unsupported"
scenario_vung_chi_dich_duoc_mot_phan_bao_phan_con_lai:
  FormattedOutcome { status: "done-with-text", text: "Revenue\nXin chào", ... }
  left: "done-with-text"  right: "partial"
```

Kết quả đỏ khớp mô tả lỗi RT-EDIT-28 (lệnh nhận `to=xx`, trả nguyên văn `Xin chào` là thành công).

## Cần người xem

- Hộp thoại Dịch trên giao diện hiện đúng trạng thái `unsupported`/`partial`: không có test giao
  diện riêng; giao diện dùng cùng kết quả lệnh.

## Câu hỏi cho PIC

1. Scenario "Văn bản dịch được vẫn trả bản dịch" không nêu `destination`. Test chỉ kiểm trường hợp
   không có `destination`. Khi có `destination` và dịch được hết, ô đích có phải được ghi trong một
   bước hoàn tác không? (Không có scenario nên không có test.)
2. Các lựa chọn trong mục "Agent đã chọn, PIC cần xác nhận" của proposal (ghi một phần, mục có từ
   lạ coi là chưa dịch, `from` phải khác `to`) chỉ được kiểm qua scenario 3; trường hợp `from=to`
   không có scenario nên không có test.
