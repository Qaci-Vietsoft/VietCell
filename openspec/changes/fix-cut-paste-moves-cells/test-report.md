# Báo cáo kiểm thử độc lập: `fix-cut-paste-moves-cells` (RT-EDIT-07)

- Ngày: 2026-12-29
- Người kiểm thử: agent QA độc lập. Agent này không viết mã cài đặt và không đọc `design.md`, `tasks.md`,
  diff cài đặt hay lịch sử git của mã sản phẩm.
- Trạng thái: **bằng chứng QA do agent tạo, chưa có người duyệt.** Đây không phải nghiệm thu của con
  người và không thay cho G2/G3/G4. Trong `evidence/` không có bản ghi G1 nào, nên báo cáo này dùng spec
  được định danh bằng sha256 ở dưới và không gọi spec đó là "đã duyệt".

## 1. Đối tượng kiểm thử

| Mục | Giá trị |
| --- | --- |
| Worktree | `plan/wt-fix-cut-paste-moves-cells`, nhánh `fix-cut-paste-moves-cells` |
| Revision (HEAD) | `929667388c654fac6b65bb645c9b6aef67e25386` (cây làm việc sạch) |
| `vietcell-cli` đã build (bản sao riêng `cli-A.exe`) | sha256 `0e5c117f3947a8122648c1978847cfa2fe7dd990f2e3113867bb6593ab26a09a` |
| `proposal.md` | sha256 `c06744230c41d10bc65ce887fe924b3658c95990abe9543b9daaa6475dde9cc5`, khớp với bản ghi trong evidence |
| Delta `specs/engine/editing-operations/spec.md` | sha256 `7271ed3a8087a9aa827c4544d66935f819219e2bc3b129b00cce46a3a1e5fb4e`, khớp |
| Kiểm thử kịch bản độc lập `crates/engine/tests/cut_paste_scenarios.rs` | sha256 `a7310ebaf89a00b6dd309c2f00fdfef3724e518c9784fcd0dd315f95fe9e4644`, **khớp** với `evidence/scenario-tests-pre-implementation.md`, nên file không bị sửa |
| CLI đối chứng "gần main" | `qa-calc0305/cli-main.exe` (sha256 `a64eec00…46a1`). Đây là bản build main có sẵn từ một phiên QA trước trong ngày, **không ghi revision**, nên chỉ dùng làm tham khảo về hành vi trước khi sửa |

Mọi lần build đều đi qua wrapper khoá `cb.sh`, làn `CB_DIR=wt-clippy`. Agent không gọi cargo trực tiếp và
không đặt `CARGO_TARGET_DIR`.

## 2. Những gì đã chạy

1. `cargo build -p vietcell-cli`: rc 0.
2. `cargo test -p vietcell-engine --no-fail-fast` (cả bộ kiểm thử engine): rc 0, **682 passed, 0 failed,
   0 ignored**, trong 62 suite.
   - `cut_paste_scenarios`: `10 passed; 0 failed; 0 ignored`. Mười kiểm thử từng thất bại trước khi cài
     đặt nay đều đạt.
   - `clipboard`: 6 passed. `comments_protection_scenarios` và `paste_special_scenarios` đều đạt.
   - Nhật ký: `evidence/qa/cargo-test-engine.log`.
3. Kiểm thử hộp đen bằng `cli-A.exe script --json`, mỗi kịch bản là một phiên riêng. Trạng thái được đọc
   từ tệp XLSX đã lưu (bằng openpyxl và zipfile) và từ CSV xuất ra. `tA.py` có 72 lần kiểm tra (59 đạt,
   13 không đạt; giải thích ở mục 3 và 4) và 27 ghi nhận. Ngoài ra có các đầu dò trong `tA2.py`,
   `tA3.py`, `tA4.py`. Script và nhật ký nằm ở `evidence/qa/`.
4. Workbook đối chứng (`CTRL`): đặt trực tiếp ghi chú, liên kết, luồng bình luận và tên định nghĩa vào
   ô đích, rồi lưu. Cả bốn đều đi khứ hồi đúng, nên khi một thuộc tính đi sai sau thao tác chuyển thì lỗi
   thuộc về thao tác chuyển, không phải bộ ghi tệp. Luồng bình luận được lưu trong tên ẩn `_vc_threads`.

**Giới hạn:** `vietcell-cli script` dừng ở lệnh đầu tiên thất bại. Vì vậy với các lệnh bị từ chối (ví dụ
dán vào ô bị khoá), CLI không cho xem trạng thái **sau** lần từ chối đó. Phần đó được ghi là KHÔNG KIỂM
ĐƯỢC. Trong `qa-A-log.txt`, các dòng `[FAIL] E7a/E7b/E7c/E7d/E7e … <missing>` là do giới hạn này của
harness, không phải lỗi sản phẩm.

## 3. Kết quả theo scenario

### Delta spec

| Scenario | Kết quả | Bằng chứng |
| --- | --- | --- |
| Cutting and pasting moves the cells, their notes and the references to them | **ĐẠT** | Sau khi cắt: A1 = 5, C1 = `=A1*10` ra 50, ghi chú vẫn ở A1 (xem cả XLSX lẫn CSV). Sau khi dán vào E5: E5 = 5 kèm ghi chú; A1 trống và không còn ghi chú; C1 = `=E5*10` ra 50. Một lần hoàn tác khôi phục đủ; một lần làm lại áp dụng lại đủ (D1). Kiểm thử kịch bản cũng đạt. |
| A cut formula moves with its own references | **ĐẠT** | Cắt A1:A2 (2, `=A1*3`) rồi dán sang `Dich!B1`: `Dich!B2` = `=B1*3` ra 6; nguồn trống; D1 thành `=Dich!B2+1` ra 7; một lần hoàn tác khôi phục (D2). |

### Spec gốc (requirement được sửa)

| Scenario | Kết quả | Ghi chú |
| --- | --- | --- |
| Cut source survives until paste | **ĐẠT** ở mức lệnh / **KHÔNG KIỂM ĐƯỢC** phần phím Esc trên giao diện | Cắt mà không dán thì không đổi gì (D1, E10). Sao chép một khối khác thì bỏ dấu cắt (E10b). Registry không có lệnh huỷ cắt nào (`list --json`; lệnh dò `edit.cancelCut` không tồn tại), và `docs/keyboard-shortcuts.md` chỉ có Esc "khi đang sửa". Hành vi Esc trên giao diện chưa được kiểm. |
| Cut moves references rather than adjusting them | **ĐẠT, có ngoại lệ** | Đạt với tham chiếu tương đối và tuyệt đối (`$A$1` → `$F$5`), vùng, tham chiếu từ trang khác (E10c), tham chiếu tràn `A1#` (E8), và tên định nghĩa có tên trang. **Chưa đạt với tên định nghĩa không kèm tên trang**, xem lỗi QA-CP-01. |
| Copy preserves annotations | Không kiểm lại | Không thuộc phạm vi thay đổi này (EDIT-11 là lỗi riêng). |

### Các điểm trong proposal

| Hạng mục | Kết quả | Bằng chứng |
| --- | --- | --- |
| `edit.cut` không đổi ô nào và không tạo bước hoàn tác | ĐẠT | E10: cắt rồi hoàn tác thì bước bị huỷ là `cell.set C1`, A1 vẫn là 5. |
| Dán sau khi cắt chuyển giá trị, công thức, định dạng (đậm), liên kết, ghi chú và luồng bình luận trong một bước hoàn tác | ĐẠT | E2, D1 |
| Tên định nghĩa trỏ vào nguồn đi theo | ĐẠT với tên có tên trang (N3, N4, N6, kiểm thử kịch bản); **CHƯA ĐẠT** với tên kiểu `=$A$1` (N1, N2, N5, N7, N9, E2) | QA-CP-01 |
| Dán lần hai sau một lần cắt thì dán bản sao | ĐẠT | E4; hoàn tác lần dán thứ hai vẫn giữ việc chuyển |
| Cho phép cắt ô có công thức | ĐẠT | D2. Tham chiếu ra ngoài khối không bị dịch: `=B10*2` giữ nguyên, sang trang khác thành `='Trang 1'!B10*2` (E1) |
| Chọn lựa chờ PIC: nguồn bị sửa giữa lúc cắt và lúc dán thì chuyển nội dung hiện tại | Khớp proposal, **chờ PIC** | E5: E5 = 9, A1 trống, C1 = `=E5*10` |
| Chọn lựa chờ PIC: `edit.pasteSpecial` với khối cắt bị từ chối, kèm thông báo | Khớp proposal, **chờ PIC** | E6: "Ô đã cắt chỉ dán được bằng lệnh Dán; hãy dùng Sao chép nếu muốn Dán đặc biệt"; trước đó không có gì đổi |

### Trường hợp biên do QA chọn

| Ca | Kết quả | Ghi chú |
| --- | --- | --- |
| Nguồn và đích chồng lên nhau theo cột (A1:A4 → A2) | ĐẠT | Giá trị đúng; `SUM(A1:A3)` → `SUM(A2:A4)` = 6; `=A1` → `=A2`; hoàn tác đúng (E3) |
| Chồng theo đường chéo (A1:B2 → B2) | ĐẠT | X3 |
| Cắt neo của mảng tràn `=SEQUENCE(3)` | ĐẠT | Tràn lại ở C5:C7; `SUM(A1#)` → `SUM(C5#)` (E8) |
| Cắt một ô con trong vùng tràn | Ghi nhận | Lệnh cắt được nhận; lệnh dán bị từ chối, thông báo "Hãy sửa ô gốc của công thức mảng…" (E8b). Không mất dữ liệu. |
| Trang tính bảo vệ, nguồn bị khoá | ĐẠT (từ chối) | `edit.cut` bị từ chối, thông báo "Ô đang được bảo vệ, không thể chỉnh sửa." (E7a, E7b, E7e) |
| Trang tính bảo vệ, đích bị khoá (cùng trang hoặc khác trang) | ĐẠT phần từ chối; **KHÔNG KIỂM ĐƯỢC** trạng thái sau đó | `edit.paste` thất bại, không báo thành công (E7c, E7d). Không xem được trạng thái sau khi bị từ chối (xem giới hạn ở mục 2). |
| Trang tính bảo vệ, chuyển giữa hai ô không khoá | ĐẠT khi không có công thức phụ thuộc nằm trong ô khoá (E7g, E7h); **CHƯA ĐẠT** khi có (E7f, E7i) | QA-CP-03 |
| Trang nguồn bị xoá trước khi dán | ĐẠT | Lệnh dán bị từ chối: "Không còn các ô đã cắt; hãy cắt lại" (X1) |
| Chèn hoặc xoá hàng giữa lúc cắt và lúc dán | **CHƯA ĐẠT** | QA-CP-02 (X2, X7) |
| Lưu tệp giữa lúc cắt và lúc dán | ĐẠT | Tệp lưu giữa chừng vẫn giữ nguồn; lần dán sau đó vẫn chuyển (X4) |
| Công thức trỏ vào ô đích bị ghi đè (`H1 = E5`) | Ghi nhận (spec không nói) | H1 vẫn là `=E5` và nay ra giá trị vừa chuyển tới. Excel sẽ đổi thành `#REF!` (E9). |
| Tham chiếu vùng chỉ chồng một phần (`SUM(A1:A3)` khi chỉ cắt A1:A2) | Ghi nhận | Không đổi, giống Excel (E2) |
| Ô gộp (A1:B1) | Ghi nhận | Vùng gộp không đi theo khi chuyển; A1:B1 vẫn gộp, ô trống (X5). Sao chép cũng không mang theo vùng gộp, cả trên HEAD lẫn CLI đối chứng (X8). Vì vậy đây là hạn chế có sẵn, không phải hồi quy. |
| Cắt nguyên cột A:A | Ghi nhận | Bị từ chối vì giới hạn 100.000 ô có sẵn (X6) |

## 4. Lỗi phát hiện

### QA-CP-01: Tên định nghĩa không kèm tên trang không đi theo khi cắt-dán. Đề xuất: **Trung bình**

- Tái hiện (`tA2.py` N7, `tA.py` N1):
  1. `cell.set A1 = 1`
  2. `formula.defineName name=Ten definition="=$A$1"`. Lệnh nhận định nghĩa này và tính ra đúng 1.
  3. `cell.set C1 = =SUM(Ten)`. C1 ra 1.
  4. Chọn A1, `edit.cut`; chọn E5, `edit.paste`.
- Thực tế: `Ten` vẫn là `$A$1` và **C1 lặng lẽ đổi từ 1 thành 0**, không có cảnh báo nào. Tên dạng vùng
  (`=$A$1:$A$2`) và tên dạng biểu thức (`=$A$1+0`) cũng bị y hệt.
- Mong đợi (proposal: "mọi công thức (kể cả tên định nghĩa) trỏ vào vùng nguồn chuyển sang trỏ vào vùng
  đích"): `Ten` trỏ vào E5 và C1 vẫn là 1.
- Đối chứng: với `='Trang 1'!$A$1`, hoặc tên tạo từ vùng chọn (định nghĩa rỗng), tên đi theo đúng (N3,
  N4, N6). Kiểm thử kịch bản dùng cách tạo từ vùng chọn nên không bắt được lỗi này.
- Có sẵn trên main hay không: **chưa xác minh trên main.**
  - Ở HEAD này, `row.insert` cũng để nguyên tên `=$A$1` không kèm tên trang, còn tên có tên trang thì
    được điều chỉnh (`evidence/qa/rowins-probe.txt`, `rowins_probe.sh`). Vậy lỗ hổng với tên không kèm
    tên trang có cả ở đường chèn hàng tại HEAD.
  - CLI đối chứng (revision không rõ) không điều chỉnh tên nào khi chèn hàng. Nghĩa là mã điều chỉnh tên
    ở HEAD mới hơn bản đối chứng. QA không phân biệt được mã đó đến từ change này hay từ
    `fix-defined-names-on-row-column-edit`, nên không thể kết luận lỗi có sẵn từ trước.
  - Người duyệt cần chuyển lỗi này cho change thích hợp. Lỗi vẫn ảnh hưởng tới yêu cầu của proposal
    change này.
  - Mức có thể nâng lên Cao nếu hộp thoại tên trên giao diện tạo ra định nghĩa không kèm tên trang; QA
    chưa kiểm phần giao diện.

### QA-CP-02: Chèn hoặc xoá hàng/cột giữa lúc cắt và lúc dán làm dán chuyển nhầm ô mà vẫn báo thành công. Đề xuất: **Trung bình**

- Tái hiện (`tA4.py` X7):
  1. A1 = 1, A2 = 2, A3 = 3, C1 = `=A2*10`, C2 = `=A3*10`.
  2. Chọn A2, `edit.cut`.
  3. `row.delete at=1`. Số 2 dời lên A1, số 3 dời lên A2.
  4. Chọn E5, `edit.paste`.
- Thực tế: lệnh dán báo `done` ("Đã hoàn tất"). Nhưng ô được chuyển sang E5 là **số 3** (ô hiện nằm ở
  địa chỉ A2 cũ), không phải số 2 mà người dùng đã cắt. Công thức trỏ vào số 3 bị viết lại thành
  `=E5*10`.
- Biến thể X2: cắt A1, `row.insert at=1`, rồi dán. Lệnh vẫn báo thành công, nhưng thứ được chuyển là ô
  trống mới; số 5 vẫn nằm ở A2.
- Không mất dữ liệu và có thể hoàn tác. Nhưng nội dung bị chuyển nhầm mà không có cảnh báo, và kết quả
  báo thành công là sai. Excel bỏ dấu cắt khi có thay đổi cấu trúc. Lựa chọn đang chờ PIC ("nguồn bị sửa
  thì chuyển nội dung hiện tại") nói về nội dung bị sửa, không nói về địa chỉ bị dời. PIC cần quyết định:
  bỏ dấu cắt, hoặc cho dấu cắt dời theo.
- Có sẵn trên main hay không: không. Trên main, lệnh cắt xoá nguồn ngay nên đường này chưa tồn tại; lỗi
  do thay đổi này đưa vào.

### QA-CP-03: Trên trang bảo vệ, chuyển giữa hai ô không khoá bị từ chối khi một ô khoá có công thức trỏ vào nguồn. Đề xuất: **Thấp**

- Tái hiện (`tA.py` E7f, E7i):
  1. A1 = 5, C1 = `=A1*10`, C1 khoá.
  2. A1 và E5 được đặt `locked=false`; `review.protectSheet`.
  3. Cắt A1, dán vào E5.
- Thực tế: lệnh dán thất bại với "Ô đang được bảo vệ, không thể chỉnh sửa." Thông báo không nêu ô nào
  gây ra việc từ chối. Nếu không có C1, hoặc C1 không khoá, việc chuyển thành công (E7g, E7h).
- Mong đợi theo spec `workbook-structure` ("Unlocked cell is editable on a protected sheet"): thao tác chỉ
  nhắm vào ô không khoá thì phải thành công. Việc viết lại tham chiếu trong ô khoá không phải là sửa nội
  dung do người dùng thực hiện. Excel cho phép việc này và cập nhật công thức.
- Lệnh từ chối an toàn: không mất dữ liệu, có lý do. Lỗi do thay đổi này đưa vào, vì đường chuyển là
  đường mới.

### Ghi nhận quy trình (không phải lỗi sản phẩm)

Evidence trước cài đặt đã báo trước rằng hai kiểm thử cũ trong `crates/engine/tests/clipboard.rs` sẽ
thất bại khi cài đặt đúng spec. Hai kiểm thử đó là `cut_clears_only_after_copy_succeeds_and_undo_restores_source`
và `formula_copy_preserves_formula_and_cut_preserves_the_source`. Ở HEAD:

- kiểm thử thứ nhất không còn; thay vào đó là `cut_leaves_the_source_until_paste_moves_it_and_undo_restores_it`;
- kiểm thử thứ hai vẫn giữ tên nhưng nay đạt, nên nội dung đã được sửa.

Thư mục `evidence/` **không có bản ghi người duyệt xác nhận** việc sửa hai kiểm thử này. QA không đọc
`tasks.md`, nên không biết việc này có được ghi ở đó hay không. Người duyệt cần kiểm tra.

## 5. Kết luận

- Kiểm thử kịch bản độc lập: 10/10 đạt, file không bị sửa (sha256 khớp). Bộ kiểm thử engine: 682/682 đạt.
- Hai scenario của delta: **ĐẠT**. Lỗi RT-EDIT-07 như mô tả trong bản tái hiện đã được sửa.
- Các lỗi còn lại: QA-CP-01 (Trung bình), QA-CP-02 (Trung bình), QA-CP-03 (Thấp). Không có lỗi Chặn
  hoặc Cao.
- Phần chưa kiểm được: phím Esc trên giao diện; trạng thái sau một lần dán bị từ chối trên trang bảo vệ.
- **Kết luận chung của agent: ĐẠT CÓ ĐIỀU KIỆN.** Hành vi chính theo spec đúng. Hai lỗi Trung bình cần
  người duyệt quyết định: sửa trong change này, hoặc ghi vào sổ lỗi để theo dõi. Hai lựa chọn đang chờ
  PIC xác nhận. Báo cáo này không phải nghiệm thu của con người.

## 6. Tệp bằng chứng (`evidence/qa/`)

- `sha256.txt`: sha256 của CLI đã build, của CLI đối chứng và của file kiểm thử kịch bản.
- `cargo-test-engine.log`: nhật ký `cargo test -p vietcell-engine --no-fail-fast`.
- `qalib.py`, `tA.py`, `tA2.py`, `tA3.py`, `tA4.py`: script kiểm thử hộp đen.
- `qa-A-log.txt`, `qa-A2-log.txt`, `qa-A3-log.txt`, `qa-A4-log.txt`: từng lệnh, kết quả JSON và từng
  lần kiểm tra trên `cli-A.exe`.
- `rowins_probe.sh`, `rowins-probe.txt`: đầu dò tên không kèm tên trang khi `row.insert`, chạy trên
  `cli-A.exe` và CLI đối chứng.
- `qa-A-mainproxy-log.txt`, `qa-A4-mainproxy-log.txt`: cùng các kịch bản chạy trên CLI đối chứng. Bản
  `qa-A-mainproxy-log.txt` được chạy với một phiên bản harness sớm hơn và chỉ dùng để tham khảo hành vi
  trước khi sửa: lệnh cắt xoá nguồn ngay, và ô có công thức bị từ chối cắt.
