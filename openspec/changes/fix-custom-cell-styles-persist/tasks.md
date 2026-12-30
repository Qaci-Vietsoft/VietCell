# Tasks

## 1. Test theo scenario (agent kiểm thử độc lập, trước khi cài đặt)

- [ ] 1.1 Agent kiểm thử (phiên riêng, chỉ nhận proposal và delta spec) viết scenario test cho các
      scenario mới; chạy thấy đỏ trên `main`. PIC đọc test.

## 2. Cài đặt

- [ ] 2.1 `Style` có trường tên kiểu đã áp; `home.cellStyle` ghi liên kết cho kiểu tự đặt.
- [ ] 2.2 `home.newCellStyle` với tên đã có cập nhật mọi ô đang dùng kiểu theo nhóm thuộc tính, một
      bước hoàn tác.
- [ ] 2.3 Kho tên ẩn lưu định nghĩa kiểu và liên kết ô–kiểu; `export_book`/`import_book` dùng kho này.
- [ ] 2.4 Bỏ "kiểu ô tự đặt" khỏi bảng mất dữ liệu khi lưu trong `docs/huong-dan-su-dung/README.md`.

## 3. Kiểm chứng

- [ ] 3.1 Scenario test đạt.
- [ ] 3.2 `cargo test --workspace` và `cargo test -p vietcell-ui --test it` không có test mới đỏ so
      với `main`; `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check` sạch.
- [ ] 3.3 Chạy lại tái hiện RT-EDIT-18 bằng CLI (`repro-EDIT-18.txt` rồi `repro-EDIT-18b.txt`).
- [ ] 3.4 Agent kiểm thử độc lập chạy trên bản build của nhánh, ghi `test-report.md`.
- [ ] 3.5 Cập nhật `defects.csv` (RT-EDIT-18), `changes.csv`, `tests.csv`, `daily.csv`.
