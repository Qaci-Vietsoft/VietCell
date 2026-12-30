# Báo cáo kiểm chứng sau cài đặt: fix-describe-refuses-overwrite (RT-ANA-05)

- Ngày: 2026-12-29
- Người thực hiện: agent kiểm thử độc lập (phiên riêng), **không** phải người.
- Trạng thái: **bằng chứng QA của agent, chưa có người review.** Đây không phải nghiệm thu của con
  người, không thay cho phê duyệt G1, cho việc người xem xét bằng chứng QA hay cho G2/G3/G4.
- Agent không đọc `design.md`, `tasks.md`, diff cài đặt hay lịch sử git của sản phẩm. Agent không
  commit, không push, không đổi nhánh. Agent chỉ tạo tệp này và thư mục `evidence/qa/`.

## Bản được kiểm

| Mục | Giá trị |
|---|---|
| Worktree / nhánh | `plan/wt-fix-describe-refuses-overwrite`, `fix-describe-refuses-overwrite` |
| HEAD | `4c4a52fb28472a5e56a9d182a4c3d9f2d03c4cf7` (merge-base với main: `b1683fb49df906dd9c1af0d710d0d97abeb2ab22`) |
| CLI của HEAD | build debug qua `cb.sh` (`CB_DIR=wt-impl`), sha256 `b3cba070e5d8da5915c39082002bed947b87e4f78cfa14825d56c75e8f84189b`. Log build có 7 dòng `Compiling vietcell-*`, tất cả từ `plan\wt-fix-describe-refuses-overwrite\...` |
| CLI đối chiếu main | `cli-main.exe`, build debug từ `plan/wt-main` @ `acd5dc5` (main có cả `b1683fb` và thêm RT-CALC-06, không liên quan), sha256 `a64eec001674ff9ed09959247c9b30967ed33de17ed647eed68078a8760146a1` |

## Đầu vào và mã băm

| Tệp | sha256 | Khớp bằng chứng trước cài đặt? |
|---|---|---|
| `proposal.md` | `3213ed77a1aee24e1cc075f6ff17c4f8fee65a3b314137422ed67561c8d2f3b5` | Khớp |
| `specs/analysis/data-tools/spec.md` | `c7651c3b2318f569a9016443ee0e24cdbb2af23b7bef5fae521415c1a434f983` | Khớp |
| `crates/engine/tests/describe_overwrite_scenarios.rs` (test kịch bản độc lập) | `8ec3ac697cf9fe109a60e1b5456738414da5adc250e57d9a6c623e8a79a574ac` | **Khớp**: tệp test không bị sửa |

Đã đọc thêm: `evidence/scenario-tests-pre-implementation.md`, requirement gốc "Every data tool is a
command available headless and reports its effect" trong `openspec/specs/analysis/data-tools/spec.md`,
mục S26 và ANA-05 của `qa/retest-2026-12-21/phan-tich.md`, `repro/phan-tich/R08.vcs`, tham số
`analysis.describe` từ `vietcell-cli list --json` (`range`, `destination?`, `labels?`).
`docs/commands.md` không có mục `analysis.describe`.

## Đã chạy

1. `cb.sh <worktree> test -p vietcell-engine --no-fail-fast --test describe_overwrite_scenarios
   --test whatif_solver_scenarios --test flash_fill_t2c_scenarios` (lane `wt-impl`), rc=0:
   - `describe_overwrite_scenarios`: **10 đạt / 0 lỗi / 0 bỏ qua** (trước cài đặt là 3 đạt, 7 lỗi);
   - `whatif_solver_scenarios`: 18/18 đạt;
   - `flash_fill_t2c_scenarios`: 14/14 đạt.
   Chưa chạy toàn bộ test engine/workspace. Phần đó do CI đảm nhiệm, report này không thay cho CI.
2. Hộp đen qua CLI (`vietcell-cli script --json`, mỗi case một phiên mới, đọc lại bằng
   `file.exportCsv`): 28 case trong `evidence/qa/cases_B.py` và `cases_B2.py`, chạy trên cả CLI của
   HEAD và CLI main. Log ở `evidence/qa/cli-head-4c4a52f.txt`, `cli-main-acd5dc5.txt` và
   `cli-text-in-input-head-then-main.txt`. Harness: `evidence/qa/h.py`.

Giới hạn: CLI `script` dừng ở dòng lỗi đầu tiên (exit 1), nên qua CLI **không quan sát được** trạng
thái sổ sau một lần từ chối. Các ý "không ghi gì" và "không thêm bước hoàn tác" chỉ được kiểm bằng
test engine (ảnh chụp nội dung và `undo_len`).

## Kết quả theo scenario

| Scenario / khẳng định | Bằng chứng | Kết luận |
|---|---|---|
| Delta, scenario mới: C2 có chữ, đích C1 thì lệnh thất bại và nêu vùng đích | R08 (B01): `failed`, "Vùng đích đã có dữ liệu. Vùng kết quả: C1:D6", rc=1. Test `scenario_describe_refuses_destination_holding_text` đạt | ĐẠT |
| Delta: đích A3 phủ lên đầu vào A1:A8 thì thất bại | B02: `failed`, "… Vùng kết quả: A3:B8". Test `scenario_describe_refuses_destination_covering_input` đạt | ĐẠT |
| Delta: khi từ chối thì không ghi gì, không thêm bước hoàn tác | Hai test trên và `control_describe_retry_at_empty_destination_after_refusal` đạt (so ảnh chụp, đếm undo). Qua CLI: không kiểm được | ĐẠT (test engine); CLI: KHÔNG KIỂM ĐƯỢC |
| Delta: đích trống thì ghi kết quả và báo vùng đã ghi | B03: `done-with-text` "Đã ghi thống kê mô tả vào C1:D6", CSV đúng 6×2 ô (Số lượng 3, Trung bình 7, ĐLC mẫu 2, Nhỏ nhất 5, Lớn nhất 9). Test `scenario_describe_reports_the_range_it_wrote` đạt | ĐẠT |
| Scenario gốc "Each operation is one undo step" (với describe) | B17: một lần `history.undo` thì C1:D6 trống, A1:A3 giữ nguyên. B18: undo rồi redo thì bảng trở lại. Test `…_as_one_undo_step` đạt | ĐẠT |
| Proposal: dùng thông báo "Vùng đích đã có dữ liệu." | Mọi lần từ chối | ĐẠT |
| Proposal: đích chồng lên đầu vào thì từ chối, kể cả khi ô bị chồng đang trống | B07 (A1:A8, chỉ A1:A3 có số, đích A5): từ chối, "A5:B10". B08 (đích A1): từ chối | ĐẠT |
| Proposal: ô có công thức là ô không trống | B04 (`=1+1` ở D5) và B05 (`=T(1)`, giá trị là chuỗi rỗng): từ chối | ĐẠT |
| Proposal (PIC cần xác nhận): ô chỉ có định dạng coi là trống | B06 (in đậm và tô nền C1:E20): ghi vào C1:D6 | ĐẠT |
| Biên: sát mép trang | B10 (XFD1) và B11 (C1048575): "vượt quá giới hạn trang tính", không ghi. B12a/B12b (vừa khít, có một ô bị chiếm ở góc xa D1048576 hoặc XFD6): từ chối. B12c/B12d (vừa khít, trống): ghi, báo `XFC1048571:XFD1048576` và `XFC1:XFD6` | ĐẠT |
| Biên: labels bật/tắt | B13/B14: ghi đúng, báo C1:D6. B25 (labels=true, D1 có "x"): từ chối, xem quan sát O-B3 | ĐẠT |
| Biên: nhiều cột đầu vào | B15/B16: báo D1:G6. B24 (chỉ G6, góc xa của khối cột thứ hai, có dữ liệu): từ chối | ĐẠT |
| Biên: dữ liệu ngay sát ngoài khối (E1, C7) | B23: ghi, hai ô ngoài khối giữ nguyên | ĐẠT |
| Biên: không nêu `destination` (mặc định C1) mà C1 có dữ liệu | B20: từ chối, nêu C1:D6 (trên main thì ghi đè) | ĐẠT |
| Biên: ô chỉ chứa dấu cách | B26: từ chối (ô có giá trị chữ) | ĐẠT |
| Scenario gốc "Automation receives the full effect report", "A partial outcome is not reported as success" | Hai scenario này không nằm trong phạm vi change (nói về xoá trùng, hợp nhất, bỏ qua ô). Xem O-B2 | KHÔNG KIỂM ĐƯỢC trong phạm vi change |

Đối chiếu main (`acd5dc5`): mọi case từ chối ở trên (B01, B02, B04, B05, B07, B08, B12a, B12b, B20,
B24, B25, B26) đều `done` trên main và ghi đè. Như vậy lỗi RT-ANA-05 có trên main và được sửa ở HEAD.

## Lỗi và quan sát

Không thấy lỗi mức Chặn, Cao hay Trung bình thuộc phạm vi change.

- **O-B1 · Thấp (đề xuất) · có sẵn trên main.** Không nêu `destination` thì kết quả báo "Đã dùng mặc
  định: destination = A1", nhưng bảng thực tế ghi vào C1:D6 (B19, B20). Dòng báo mặc định sai với
  hành vi. Tái hiện: A1:A3 = 5, 7, 9; `analysis.describe range=A1:A3`. Không chặn change này.
- **O-B2 · Thấp/Trung bình (đề xuất) · có sẵn trên main · ngoài phạm vi.** Ô chữ trong vùng đầu vào bị
  bỏ qua mà không báo (B28: A2="abc", kết quả Số lượng 2 và không có cảnh báo). Requirement gốc đòi báo
  "what it skipped". Nên ghi vào sổ lỗi riêng (gần ANA-23); không chặn change này.
- **O-B3 · quan sát, không phải lỗi.** Với labels=true, ô D1 nằm trong hình chữ nhật C1:D6 nhưng lệnh
  không bao giờ ghi vào đó. Nếu D1 có dữ liệu, lệnh vẫn từ chối (B25). Cách này hợp lý vì vùng kết quả
  được báo là C1:D6. PIC có thể xác nhận.
- **O-B4 · quan sát.** Thông báo từ chối nêu cả vùng kết quả (ví dụ "C1:D6") nhưng không nêu ô nào
  đang có dữ liệu. Spec chỉ đòi nêu vùng đích, nên điều này đạt yêu cầu.
- `destination` trên trang khác (`S2!C1`) bị bộ phân tích tham số từ chối (rc=2) ở cả HEAD và main,
  ngoài phạm vi.

## Ghi chú quy trình

- Bằng chứng trước cài đặt ghi rằng G1 là phê duyệt chung trước của PIC; agent không coi đó là G1
  riêng cho delta này. Cổng G1 vẫn cần người xác nhận.
- Trong phiên này, agent có lần dọn khóa build cũ của chính mình trên lane `wt-clippy`. Do đó một lần
  build A/B ban đầu có thể đã chạy chồng nhau. Mọi kết quả của lần đó đã bị bỏ. CLI và kết quả test
  trong report này lấy từ lần chạy lại sạch trên lane `wt-impl`, có log chứng minh nguồn từ worktree
  này.

## Kết luận tổng thể

**ĐẠT (bằng chứng agent)** cho mọi scenario trong delta và các khẳng định của proposal ở bản
`4c4a52f`. Test kịch bản độc lập đạt 10/10, sha256 tệp test không đổi, và lỗi gốc R08 không còn tái
hiện. Còn hai quan sát mức Thấp đã có sẵn trên main (O-B1, O-B2), không chặn. Trước khi merge vẫn
cần: người review bằng chứng QA này, G1 riêng, phê duyệt PR và CI xanh theo `AGENTS.md`.
