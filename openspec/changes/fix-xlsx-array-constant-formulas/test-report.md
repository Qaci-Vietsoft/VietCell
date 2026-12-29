# Báo cáo kiểm thử độc lập: `fix-xlsx-array-constant-formulas` (QA-A-01)

- Ngày: 2026-12-29
- Người kiểm thử: agent QA độc lập. Agent không viết mã cài đặt và không đọc `design.md`, `tasks.md`,
  diff cài đặt hay lịch sử git của mã sản phẩm.
- Trạng thái: **bằng chứng QA do agent tạo, chưa có người duyệt.** Đây không phải nghiệm thu của con
  người và không thay cho G2/G3/G4. Trong `evidence/` không có bản ghi G1. Báo cáo dùng spec được định
  danh bằng sha256 bên dưới, không gọi spec đó là "đã duyệt".

## 1. Đối tượng kiểm thử

| Mục | Giá trị |
| --- | --- |
| Worktree | `plan/wt-fix-xlsx-array-constant-formulas`, nhánh `fix-xlsx-array-constant-formulas` |
| Revision (HEAD) | `4a6a55bdf5aacfc9799d771030132cc98c172ef7` (cây làm việc sạch) |
| `vietcell-cli` đã build (bản sao riêng `cli-B.exe`) | sha256 `01d0ea01d27d49dc936699dea18774d6325ecd5fdfa183be024ec1c020dceab0` |
| `proposal.md` | sha256 `3c7b97f2729e266a887c9f77812d93535ad51d18c6005382a7362ef578e4fab7`, khớp với evidence |
| Delta `specs/io/spreadsheet-package/spec.md` | sha256 `05c62fc6f9de35380c09fff5422a64adebade5af60773cac3f23786016fe3455`, khớp |
| Kiểm thử kịch bản độc lập `crates/engine/tests/xlsx_array_constant_scenarios.rs` | sha256 `1f1949e2023b592333499a4fb77a4c51e3e91662c471deb84b550c297b6e9c24`, **khớp** với `evidence/scenario-tests-pre-implementation.md`; file không bị sửa |
| CLI đối chứng "gần main" | `qa-calc0305/cli-main.exe`, sha256 `a64eec001674ff9ed09959247c9b30967ed33de17ed647eed68078a8760146a1`. Đây là bản main có sẵn từ một phiên QA trước trong ngày, **không ghi revision**; chỉ dùng để tham khảo hành vi trước khi sửa |

Mọi lần build đều đi qua wrapper khoá `cb.sh` (`CB_DIR=wt-clippy`). Agent không gọi cargo trực tiếp.
`qa/retest-2026-12-21/` không có mục nào cho QA-A-01; mã lỗi này đến từ đợt QA của
`fix-array-constant-display-separators`, như proposal ghi.

## 2. Những gì đã chạy

1. `cargo build -p vietcell-cli`: rc 0.
2. Lần chạy cargo test đầu tiên (khoảng 07:05) dừng lúc biên dịch vì ổ C: đầy: `There is not enough
   space on the disk. (os error 112)`. Lúc đó chỉ còn khoảng 90 MB trống, do các phiên build song song
   dùng chung máy. Đây là lỗi môi trường, không phải lỗi sản phẩm (`evidence/qa/cargo-first-attempt-disk-full.txt`).
   Khi ổ đĩa đã được giải phóng, agent chạy lại qua cùng wrapper khoá:
   - `cargo test -p vietcell-engine --no-fail-fast --test xlsx_array_constant_scenarios --test files`:
     rc 0.
     - `xlsx_array_constant_scenarios`: **`6 passed; 0 failed; 0 ignored`**. Năm kiểm thử từng thất bại
       trước khi cài đặt nay đều đạt.
     - `files`: `32 passed; 0 failed`.
     - Nhật ký: `evidence/qa/cargo-test-engine-scenarios-files.log`.
     - sha256 của file kiểm thử kịch bản sau khi chạy vẫn là `1f1949e2…9c24`.
   - `cargo test -p vietcell-io`: **KHÔNG KIỂM ĐƯỢC**. Lần đầu hỏng vì ổ đĩa đầy. Lần chạy lại xếp hàng
     chờ khoá build dùng chung hơn 30 phút mà chưa tới lượt. Agent đã dừng lần chạy lại này (khi đó chưa
     giữ khoá) để không chiếm hàng đợi của các phiên khác. Bộ kiểm thử này là kiểm tra hồi quy bổ sung,
     không phải kiểm thử kịch bản bắt buộc. Nên chạy trên CI.
3. Kiểm thử hộp đen bằng `cli-B.exe script --json`:
   - `tB.py`: 47 lần kiểm tra và 10 ghi nhận.
   - `tB2.py`: 4 lần kiểm tra, chạy trên tệp ngoại lai.
   - Văn bản công thức được đọc **trực tiếp từ XML thô** `xl/worksheets/sheet1.xml` bên trong tệp
     `.xlsx`, bằng Python `zipfile` cộng regex trên phần tử `<f>`, không đi qua trình đọc của VietCell.
   - Kết quả tính được so bằng CSV xuất ra trước khi lưu và sau khi mở lại rồi `formula.recalculate`,
     và bằng giá trị cache trong tệp.
4. Chạy lại cùng các script trên CLI đối chứng, để xác nhận rằng các kiểm tra phân biệt được bản có lỗi
   với bản đã sửa.

## 3. Kết quả theo scenario

### Delta: "A formula that starts or ends with an array constant round-trips"

| Phần của scenario | Kết quả | Bằng chứng (XML thô trong `xl/worksheets/sheet1.xml`) |
| --- | --- | --- |
| `={1,2,3}` (tràn) | **ĐẠT** | `<f t="array" ref="A1:C1">{1,2,3}</f>`; sau khi mở lại: A1:C1 = 1, 2, 3 |
| `={1,2,3}*{4;5}` | **ĐẠT** | `<f t="array" ref="A3:C4">{1,2,3}*{4;5}</f>`; sau khi mở lại: 4, 8, 12 / 5, 10, 15 |
| `=SUM({1,2})+{3}` | **ĐẠT** | `<f t="array" ref="A6">SUM({1,2})+{3}</f>`; sau khi mở lại: 6 |
| "each cell holds the same formula and the same results" | **ĐẠT** | Mở lại, tính lại, lưu lại: văn bản `<f>` và thuộc tính giống hệt lần lưu đầu. CSV kết quả trước khi lưu và sau khi mở lại trùng khớp hoàn toàn (B2). |
| Như trên, gõ dưới vi-VN (`={1\2\3}`, `={1\2\3}*{4;5}`, `=SUM({1\2})+{3}`) | **ĐẠT** | Lưu ở dạng trao đổi `{1,2,3}`, `{1,2,3}*{4;5}`, `SUM({1,2})+{3}`; kết quả giống hệt sau khi mở lại (B3, B3b) |

Trên CLI đối chứng, chính các kiểm tra này thất bại đúng như QA-A-01. Tệp lưu `1,2,3`,
`1,2,3}*{4;5`, `SUM({1,2})+{3`, và sau khi mở lại thì kết quả sai (ví dụ A13 `=SUM(A1:C1)` ra 1 thay vì 6).
Kiểm tra vì vậy phân biệt được bản có lỗi với bản đã sửa.

### Các scenario khác của requirement (hồi quy)

| Scenario | Kết quả | Ghi chú |
| --- | --- | --- |
| Formulas are written in the interchange form | ĐẠT trong phạm vi đã kiểm | `=SUM(A1:C1;1)` gõ dưới vi-VN được lưu thành `SUM(A1:C1,1)`; `={1,5\2,5}` được lưu thành `{1.5,2.5}` |
| Two saves are byte-identical | ĐẠT | Hai lần lưu liền nhau ra cùng sha256 (B1) |
| Round trip preserves the model / Vietnamese text and names survive | Hồi quy qua bộ kiểm thử `files` (32/32 đạt) | QA không viết thêm kiểm thử hộp đen riêng cho hai scenario này |

### Trường hợp biên do QA chọn

| Ca | Kết quả | Ghi chú |
| --- | --- | --- |
| Hằng mảng 1×1 không tràn `={5}` | ĐẠT | `{5}` |
| Ngoặc nhọn nằm trong chuỗi: `={"{","}"}`, `="{"&{1,2}`, `="}x{"`, `=LEN("{}")`, `={"a";"b"}&"}"` | ĐẠT | Văn bản lưu giống hệt công thức gõ vào. Không có ngoặc nào bị bỏ hay bị thêm. |
| Công thức thường (`SUM(A1:C1)`, `1+2`) | ĐẠT | Không đổi, **không** có thêm `t="array"` hay `ref` |
| Không còn sót chuỗi `{=` nào trong gói (sheet, workbook.xml, tên định nghĩa) | ĐẠT | B1, B4, B5 |
| Công thức mảng kiểu cũ (CSE) từ tệp ngoại lai: `<f t="array" ref="A1:A3">B1:B3*2</f>` và `<f t="array" ref="D1">SUM(B1:B3*{1;2;3})</f>` | ĐẠT | Mở, tính lại, lưu: giữ nguyên văn bản và `t="array" ref=…`; kết quả 2, 4, 6 và 14 (B4) |
| Tệp ngoại lai có `{1,2,3}` / `{7}` dạng mảng và `SUM({1,2,3})`, mở rồi **sửa một ô khác** rồi lưu | ĐẠT | Giữ ngoặc (B6). Trên CLI đối chứng, `{1,2,3}` và `{7}` mất ngoặc. Nếu không sửa ô nào thì cả hai bản đều giữ ngoặc, có lẽ vì tệp gốc được ghi lại nguyên vẹn, nên ca không sửa không phân biệt được hai bản. |
| Tên định nghĩa `Hang = {1,2,3}` | ĐẠT | `<definedName name="Hang">{1,2,3}</definedName>` (B5) |
| Công thức có hằng mảng nhưng ra một giá trị (`SUM({1,2})+{3}`, `{5}`) | Ghi nhận | Được ghi là mảng 1×1 (`t="array" ref="A6"`). CLI đối chứng cũng ghi như vậy, nên đây không phải thay đổi do change này. Spec không quy định điểm này. |
| Định dạng có điều kiện và ràng buộc dữ liệu có công thức chứa hằng mảng | Không kiểm | Ngoài phạm vi thời gian. Phép tìm `{=` trên toàn gói không thấy gì ở các tệp đã tạo. |

## 4. Lỗi phát hiện

Change này không gây ra lỗi sản phẩm nào trong scenario delta.

### QA-XA-01: Locale soạn thảo không đi khứ hồi qua XLSX. Có sẵn từ trước, đề xuất: **Trung bình**

Lỗi này thuộc cùng requirement "Everything the model carries round-trips" (mục "the authoring locale")
nhưng **không do change này gây ra**.

- Tái hiện (`evidence/qa/locale_probe.sh`, kết quả ở `locale-probe.txt`):
  1. `data.setLocale locale=en-US`, `cell.set A1 = =SUM(1,2)`, `file.saveAs en.xlsx`.
  2. Ở một phiên mới: `file.open en.xlsx`, gõ `cell.set B1 = =SUM(1,2)`, rồi xuất CSV.
- Thực tế: A1 = 3, nhưng B1 = `1,2`. Công thức gõ sau khi mở lại được hiểu theo vi-VN (`SUM(1.2)`), và CSV
  dùng dấu phân cột `;`. Trong gói không có chuỗi `en-US` hay chuỗi locale nào.
- Mong đợi: tệp mở lại vẫn ở locale soạn thảo en-US.
- Có sẵn từ trước: có. CLI đối chứng cho kết quả giống hệt, nên không phải hồi quy do change này. Đề nghị
  ghi vào sổ lỗi để theo dõi riêng.

## 5. Kết luận

- Scenario delta: **ĐẠT** đủ ba công thức, ở cả en-US và vi-VN. XML thô của sheet giữ nguyên ngoặc, và
  kết quả giống hệt sau khi mở lại.
- Hồi quy: công thức thường không đổi; công thức CSE kiểu cũ giữ nguyên; không có `{=` lọt vào tệp;
  hai lần lưu giống hệt từng byte.
- Kiểm thử kịch bản độc lập: 6/6 đạt, file không bị sửa (sha256 khớp). Bộ `files` của engine: 32/32
  đạt. `vietcell-io`: KHÔNG KIỂM ĐƯỢC (môi trường; cần chạy trên CI).
- Lỗi có sẵn từ trước, ngoài scenario delta: QA-XA-01 (locale soạn thảo không đi khứ hồi, Trung bình).
  Không có lỗi do change này gây ra.
- **Kết luận chung của agent: ĐẠT.** Báo cáo này không phải nghiệm thu của con người.

## 6. Tệp bằng chứng (`evidence/qa/`)

- `sha256.txt`: sha256 của CLI đã build, của CLI đối chứng và của file kiểm thử kịch bản.
- `cargo-test-engine-scenarios-files.log`: nhật ký lần chạy lại `xlsx_array_constant_scenarios` và `files`.
- `cargo-first-attempt-disk-full.txt`: các dòng lỗi môi trường (ổ đĩa đầy) của lần chạy đầu.
- `qalib.py`, `tB.py`, `tB2.py`: script kiểm thử hộp đen.
- `qa-B-log.txt`, `qa-B2-log.txt`: từng lệnh, kết quả JSON và từng lần kiểm tra trên `cli-B.exe`.
- `qa-B-mainproxy-log.txt`, `qa-B2-mainproxy-log.txt`: cùng script chạy trên CLI đối chứng. Bản
  `qa-B-mainproxy-log.txt` được chạy với một phiên bản harness sớm hơn, trước khi bộ so sánh CSV được
  làm không phụ thuộc dấu phân cột.
- `locale_probe.sh`, `locale-probe.txt`: đầu dò locale soạn thảo cho QA-XA-01, chạy trên `cli-B.exe` và
  CLI đối chứng.
- `raw-sheet-xml-formulas.txt`: các phần tử `<c><f>` trích từ XML thô của `b-en1.xlsx` và `b-vi.xlsx`.
- `xlsx/b-en1.xlsx`, `xlsx/b-vi.xlsx`, `xlsx/b-legacy-out.xlsx`: các tệp đã lưu, để người duyệt tự mở
  ra xem.
