# Scenario test viết trước cài đặt: fix-vietnamese-function-names (RT-CALC-08)

> Đây là bằng chứng của **agent kiểm thử độc lập**, không phải QA đã được chấp nhận. PIC chưa đọc
> các test này. Change **chưa có G1** (chưa có phê duyệt của người cho proposal/delta), nên mọi kết
> quả dưới đây chỉ là kiểm tra tạm (provisional).

- Ngày chạy: 30/12/2026, Windows 11, `rustc 1.100.1`.
- Commit gốc khi viết test: `b92d0cc838d65b50e1afdc92252aa6d8daf8dadd` (nhánh
  `fix-vietnamese-function-names`, chưa có code sửa lỗi).
- Đầu vào agent đã đọc: `proposal.md`, delta `specs/calc/function-registry/spec.md`,
  `docs/vietnamese-functions.md`, `docs/huong-dan-su-dung/README.md` (ví dụ `=VN.WORDS(1250000)`), test
  có sẵn trong `crates/engine/tests/` và `crates/ui/tests/it/` (đặc biệt `formulas_audit.rs`,
  `history.rs`), chữ ký tham số của `formulas.vnFunction` và `formula.insertFunction` (trường
  "Formula using the current locale"), hàm công khai `function_help_vi::set_vietnamese`. Không đọc
  `design.md`, `tasks.md`, diff hay ghi chú của agent cài đặt.
- Tệp test (sha256):
  - `crates/engine/tests/fix_vietnamese_function_names_scenarios.rs`:
    `46fbc7649a20c93742a86670e08091b749d2f97f7908af8024ca04eae9e6db02`
  - `crates/ui/tests/it/fix_vietnamese_function_names_scenarios.rs`:
    `d73bcebc492b8813319f7bdfb68d3db2042461be259da1308cc0565b9924bbed`
  - `crates/ui/tests/it/main.rs` (chỉ thêm `mod fix_vietnamese_function_names_scenarios;`):
    `72a1c126be2061fa91ddfded62f01104c3b54935a29aefb62472f07169ed7b92`

## Scenario ↔ test

| Scenario (delta) | Test | Kết quả trước cài đặt |
|---|---|---|
| Danh sách Hàm Việt Nam lấy từ danh mục hàm (dòng lệnh / giao diện tác tử) | engine `scenario_danh_sach_ham_viet_nam_lay_tu_danh_muc_ham` | Đỏ |
| Danh sách Hàm Việt Nam lấy từ danh mục hàm (menu Công thức → Hàm Việt Nam) | ui `fix_vietnamese_function_names_scenarios::scenario_danh_sach_ham_viet_nam_lay_tu_danh_muc_ham_trong_menu` | Đỏ |
| Lệnh Hàm Việt Nam nhận tên không phân biệt hoa thường và từ chối tên ngoài danh mục (`function=vn.words`) | engine `scenario_lenh_ham_viet_nam_nhan_ten_khong_phan_biet_hoa_thuong` | Đỏ |
| Lệnh Hàm Việt Nam nhận tên không phân biệt hoa thường và từ chối tên ngoài danh mục (`function=DOCSO`) | engine `scenario_lenh_ham_viet_nam_tu_choi_ten_ngoai_danh_muc` | Đỏ |
| Chọn một hàm trong menu Hàm Việt Nam chèn đúng hàm đó | ui `fix_vietnamese_function_names_scenarios::scenario_chon_mot_ham_trong_menu_ham_viet_nam_chen_dung_ham_do` | Đỏ |

Ba scenario cũ (tiếng Anh) của requirement không đổi nên không viết test mới.

Cách kiểm:

- Lệnh: tham số truyền dạng văn bản như dòng lệnh; kết quả đọc từ `CommandOutcome::format` (danh mục
  tiếng Việt). Tham số bị từ chối khi đọc được định dạng như dòng lệnh in ra, và được tính là "từ
  chối". Ngôn ngữ trợ giúp hàm được đặt tiếng Việt (`function_help_vi::set_vietnamese(true)`).
- "Đúng bốn hàm": mọi tên dạng `VN.*` trong kết quả phải là đúng tập {VN.WORDS, VN.NAME, VN.LUNAR,
  VN.SOLAR}; không có DOCSO, BODAU, TACHTEN, TACHHO, THUETNCN.
- "Có cú pháp và mô tả tiếng Việt": trong phần kết quả nói về từng hàm phải có `TÊN(` và có ít nhất
  một chữ cái tiếng Việt có dấu ngoài tên hàm. Đây là kiểm tra gần đúng (xem câu hỏi 2).
- "Không ô nào thay đổi": so toàn bộ ô của sổ (A1 đặt sẵn `giữ nguyên`) trước và sau; "không thêm
  bước hoàn tác": so `undo_len`.
- Menu: mở tab Công thức, bấm "Hàm Việt Nam", tìm mục theo nội dung tên trợ năng (không đoán nhãn
  chính xác). Chèn: bấm mục chứa `VN.WORDS`; hộp thoại Chèn hàm là hộp thoại của
  `formula.insertFunction` (trường "Công thức theo thiết lập vùng hiện tại", nút "Áp dụng"); trường
  phải có sẵn `VN.WORDS()` (cho phép có hoặc không dấu `=` đứng đầu); sửa bằng End, Backspace, gõ
  `1250000)`; bấm Áp dụng; A1 có công thức `VN.WORDS(1250000)` và giá trị
  `Một triệu hai trăm năm mươi nghìn`; bấm "Hoàn tác" một lần thì A1 trống, không còn công thức.
- Agent đã chạy tạm một test dò (không commit) qua nút "Chèn hàm" có sẵn: gõ `VN.WORDS()`, sửa như
  trên, bấm Áp dụng → trường có `VN.WORDS(1250000)`, A1 = `Một triệu hai trăm năm mươi nghìn`, kết
  quả `Done`. Vậy cách sửa trường và xác nhận trong test hoạt động; kết quả đỏ là do menu, không do
  dựng test.

## Lệnh đã chạy và kết quả

```
CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-d \
  cargo test -p vietcell-engine --test fix_vietnamese_function_names_scenarios
CARGO_TARGET_DIR=C:/Users/VUHUY/Desktop/vietcell-app/target/wt-d \
  cargo test -p vietcell-ui --test it fix_vietnamese_function_names_scenarios
```

Engine: biên dịch được, `0 passed; 3 failed`:

```
scenario_danh_sach_ham_viet_nam_lay_tu_danh_muc_ham: the list is exactly the four VN.* functions:
  "DOCSO(số): Đọc số tiền bằng tiếng Việt\nBODAU(văn_bản): … THUETNCN(thu_nhập_tính_thuế): …"
  left: []  right: ["VN.LUNAR", "VN.NAME", "VN.SOLAR", "VN.WORDS"]
scenario_lenh_ham_viet_nam_nhan_ten_khong_phan_biet_hoa_thuong:
  `function=vn.words` must be accepted regardless of case:
  status: "failed", text: "Tham số function có lựa chọn không hợp lệ: vn.words"
scenario_lenh_ham_viet_nam_tu_choi_ten_ngoai_danh_muc:
  the refusal must name VN.WORDS: text: "Tham số function có lựa chọn không hợp lệ: DOCSO"
```

UI: biên dịch được, `0 passed; 2 failed` (366 test khác bị lọc):

```
scenario_danh_sach_ham_viet_nam_lay_tu_danh_muc_ham_trong_menu:
  the menu must list VN.WORDS; labels seen: [… "Hàm Việt Nam", "DOCSO - Đọc số thành chữ",
  "BODAU - Bỏ dấu tiếng Việt", "TACHTEN - Tách tên", "THUETNCN - Thuế TNCN", …]
scenario_chon_mot_ham_trong_menu_ham_viet_nam_chen_dung_ham_do:
  the menu must offer VN.WORDS; labels: [… cùng các mục cũ …]
```

Kết quả đỏ khớp mô tả lỗi RT-CALC-08.

## Ghi chú cho người cài đặt / PIC

- Test UI cũ `crates/ui/tests/it/formulas_audit.rs::reaches_formulas_vn_function` (bấm mục BODAU) sẽ
  hỏng sau khi sửa, như proposal đã nêu. Đó là test cũ, không phải scenario test của agent này.

## Cần người xem

- Cách menu trình bày tên và mô tả (đọc dễ, đúng chính tả tiếng Việt) và hộp thoại Chèn hàm mở đúng
  chỗ: test chỉ kiểm nội dung trợ năng, không kiểm hình.

## Câu hỏi cho PIC

1. Scenario 1 nói mỗi hàm có **cú pháp** và mô tả tiếng Việt cho cả ba nơi, kể cả menu; proposal chỉ
   nói menu hiện "tên và mô tả tiếng Việt". Test menu hiện **chỉ** đòi tên và mô tả tiếng Việt (phần
   không mơ hồ); test lệnh đòi cả cú pháp. Menu có phải hiện cú pháp không?
2. "Mô tả tiếng Việt" được kiểm gần đúng (có chữ cái tiếng Việt có dấu ngoài tên hàm). PIC có muốn
   chốt nội dung mô tả cụ thể (ví dụ theo `docs/vietnamese-functions.md`) để kiểm chặt hơn không?
3. Lệnh từ chối `DOCSO` bằng lỗi tham số (`failed`) hay `unsupported` đều được test chấp nhận, miễn là
   không thành công và nêu đủ bốn hàm `VN.*`. PIC có cần trạng thái cụ thể không?
