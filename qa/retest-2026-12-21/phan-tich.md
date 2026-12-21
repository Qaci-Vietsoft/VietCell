# Báo cáo kiểm thử hộp đen VietCell: phân tích, đối tượng hình ảnh, tự động hoá và cộng tác

- Bản dựng: `scratchpad\bin\vietcell-cli.exe`, dựng từ commit a4e1566 (mã nguồn main hiện tại).
- Cách chạy: `vietcell-cli script --json`. Mỗi kịch bản chạy trên một phiên mới. Đặt
  `VIETCELL_RECOVERY_DIR` trỏ vào thư mục `qa-analysis\rec`.
- Đọc lại kết quả bằng `file.exportCsv`, hoặc `file.saveAs` rồi mở XLSX bằng Python zipfile.
- Số liệu kiểm bằng Python (statistics, quy hoạch tuyến tính giải tay, tổng pivot).
- Căn cứ: các spec `analysis/*`, `automation/*`, `render/*`, `model/chart-definition`,
  `model/visual-objects`, `engine/command-registry`, cùng `docs/commands.md`,
  `docs/feature-matrix.md` và `docs/huong-dan-su-dung/README.md`. Không đọc mã nguồn hay test.
- Kịch bản tái hiện nằm trong `qa-analysis\repro\*.vcs`. Kịch bản thăm dò nằm trong `qa-analysis\s\*.vcs`.
- Tôi không quan sát được trạng thái sau một lệnh thất bại: CLI `script` dừng ngay ở dòng lỗi
  đầu tiên (exit 1), các dòng sau không chạy.

## 1. Bảng kịch bản

| ID | Lệnh | Tham chiếu spec | Kết quả |
|---|---|---|---|
| S01 | `script` có id lạ (`foo.bar`) | scripts-and-recording "unknown command id is refused before running" | PASS (exit 2, không dòng nào chạy) |
| S02 | `automate.stopAction` làm một dòng của kịch bản | scripts-and-recording "A script cannot stop itself" | FAIL → ANA-17 |
| S03 | Mã thoát: cảnh báo, không hỗ trợ, thiếu tham số, tham số lạ, tệp hỏng | command-line "Exit codes…" | FAIL → ANA-27 (tệp hỏng → 3: PASS) |
| S04 | Chế độ người đọc: cảnh báo ra stderr | command-line "Redirection does not lose them" | FAIL → ANA-27 |
| S05 | `list --json` có đủ lệnh và tham số | command-line "Listing matches the registry" | PASS (249 lệnh). Thiếu danh sách lựa chọn → ANA-33 |
| S06 | Lệnh con có tên: inspect, convert, eval, print, render, `--help` | command-line "Named subcommands" | GAP |
| S07 | `data.textToColumns`: dấu phân cách, ký tự bao, kiểu text giữ số 0 đầu | data-tools "Qualified field…", "leading zeros" | PASS |
| S08 | `data.textToColumns mode=fixedWidth` trên chữ Việt | data-tools "character positions" | PASS |
| S09 | `data.textToColumns` khi vùng đích đã có dữ liệu | data-tools "Overwrite is reported…" | PASS (từ chối) |
| S10 | `data.textToColumns` + hoàn tác | data-tools "one undo step" | PASS. Kết quả trả về không kèm số liệu → ANA-23 |
| S11 | `data.removeDuplicates`: đếm, không phân biệt hoa thường, phân biệt dấu, hoàn tác | data-tools "Duplicate removal…" | PASS (2/5). Có lỗi chính tả "giự" → ANA-30 |
| S12 | `data.removeDuplicates columns=1` hoặc `columns=Tên` | command-registry "Warnings are translated" | FAIL → ANA-26 |
| S13 | `data.flashFill` + hoàn tác | data-tools "Pattern fill…" | PASS về dữ liệu. Không nêu dòng chưa điền → ANA-23 |
| S14 | `data.trimWhitespace`, `data.cleanupSuggestions` | data-tools "full effect report" | PASS |
| S15 | `data.columnStats`: số liệu so với Python | — | PASS. `mean` = 0.0 khi không có số → ANA-30 |
| S16 | `data.consolidate` theo nhãn, nhiều thứ tự, có liên kết | data-tools "Consolidation by label…", "Linked consolidation" | PASS (cập nhật khi nguồn đổi) |
| S17 | `data.consolidate` theo nhãn chỉ có cột trái (`topRow=false`) | data-tools "Consolidation by label" | FAIL → ANA-04 |
| S18 | `data.consolidate`: nhãn thiếu, ô không phải số, theo vị trí | data-tools "label missing… reported", "Non-numeric… reported" | FAIL → ANA-22 |
| S19 | `data.relationship`: tạo, trùng, bảng lạ, hoàn tác | — | PASS |
| S20 | `data.subtotal` trên dữ liệu đã sắp xếp, `showLevels`, hoàn tác | data-tools "Subtotal rows appear…", "Outline collapses" | PASS |
| S21 | `data.subtotal` trên dữ liệu chưa sắp xếp | data-tools "Unsorted data is reported" | PASS (có cảnh báo) |
| S22 | `data.subtotal` 10 000 dòng | hiệu năng, "never hang" | FAIL → ANA-16 |
| S23 | `group`, `ungroup`, `hideDetail`, `showDetail`, `outlineSettings`, rồi lưu XLSX | lưu và mở lại outline | FAIL → ANA-07 |
| S24 | `hideDetail` trên hàng chưa nhóm | command-registry "SHALL NOT silently do nothing" | FAIL → ANA-29 |
| S25 | `analysis.describe`: số liệu so với Python | — | PASS |
| S26 | `analysis.describe` khi vùng đích có dữ liệu hoặc trùng vùng nguồn | data-tools "never a bare success" và mất dữ liệu | FAIL → ANA-05 |
| S27 | `analysis.describe range=A:A`, `data.columnStats range=A:A` | dùng cả cột | FAIL (thấp) → ANA-35 |
| S28 | `analysis.forecastSheet` dương tính và âm tính | — | PASS. Mất định dạng ngày → ANA-31 |
| S29 | `home.analyzeData`, `pivot.recommend` | — | PASS. Dấu thập phân "9.00" → ANA-30 |
| S30 | `whatif.goalSeek` hội tụ trên PMT, hoàn tác | what-if "A solvable case converges" | PASS (5 lần lặp, đạt 9 000 000) |
| S31 | `whatif.goalSeek` không đạt được | what-if "Non-convergence is reported…" | FAIL → ANA-24 |
| S32 | `whatif.goalSeek` ô đích không có công thức, hoặc ô thay đổi không liên quan | what-if "A non-formula target is refused" | PASS / FAIL → ANA-24 |
| S33 | `whatif.dataTable` 1 biến và 2 biến, ô lỗi, hoàn tác | what-if "One-variable…", "Two-variable…", "erroring combination" | PASS |
| S34 | `whatif.dataTable` tính lại khi công thức hoặc đầu vào đổi; lưu và mở lại | what-if "Results recompute on change", "Data table definition survives" | FAIL → ANA-06 |
| S35 | `scenarioSave`/`Apply`/`Delete`, hoàn tác 5 ô | what-if "Showing a scenario is one undo step" | PASS |
| S36 | Kịch bản có tên và ghi chú tiếng Việt, lưu rồi mở lại | what-if "Vietnamese scenario names… round-trip" | PASS (chỉ VietCell đọc được, qua tên ẩn `_sc_scenarios`) |
| S37 | Kịch bản sau khi chèn hoặc xoá hàng | what-if "A scenario referring to deleted cells is reported" | FAIL → ANA-03 |
| S38 | `solver.run`: LP, số nguyên, nhị phân, min, giá trị đích, phi tuyến, hoàn tác | what-if "A linear problem is solved", "Integer…" | PASS (36 tại (2,6); số nguyên 33; min 10) |
| S39 | `solver.run`: vô nghiệm, không bị chặn, giới hạn lặp, quá 200 biến | what-if "Infeasible…", "Limit reached…", "limits are named" | PASS |
| S40 | `solver.run`: kết quả báo giá trị mục tiêu; mô hình lưu cùng sổ | what-if "Optimizer from automation", "Optimizer model survives a round trip" | FAIL → ANA-25 |
| S41 | `pivot.create`: tổng và trung bình, đối chiếu Python, tổng chung trung bình | pivot-tables "Average grand total is not an average of averages" | PASS |
| S42 | `pivot.create` trên 10 000 dòng | — | PASS (tổng khớp Python, khoảng 6 giây kể cả nhập CSV) |
| S43 | Pivot dùng nguồn cũ cho đến khi `pivot.refresh` | pivot-tables "Source change does not alter…", "Refresh picks up" | PASS |
| S44 | Pivot: trường văn bản ở vùng giá trị | pivot-tables "Text field defaults to count" | FAIL → ANA-13 |
| S45 | Pivot: nguồn có giá trị lỗi, ô trống | pivot-tables "An error in the source is reported" | FAIL → ANA-11 |
| S46 | Pivot: ô không có bản ghi | pivot-tables "Empty-cell text…" | FAIL → ANA-12 |
| S47 | Pivot: các hàm stdev, var, product, count numbers | pivot-tables "Aggregation functions…" | FAIL → ANA-14 |
| S48 | Pivot: bộ lọc `Tỉnh:Huế` (đúng); `Tỉnh=Huế` hoặc trường không có | pivot-tables "Filter field restricts the report" | PASS / FAIL → ANA-15 |
| S49 | Pivot: nguồn là tên bảng | pivot-tables "range or a table" | FAIL → ANA-34 |
| S49b | Pivot: thứ tự mục theo bảng chữ cái tiếng Việt | pivot-tables "Vietnamese labels sort by locale collation" | GAP (không có lệnh sắp xếp; mặc định theo lần xuất hiện đầu tiên: Huế, Hà Nội, Ân Thi…) |
| S50 | Pivot: chèn hàng trong vùng nguồn | pivot-tables "Insertion adjusts the source range" | FAIL → ANA-02 |
| S51 | Pivot: vùng đích chồng dữ liệu; `update`, `delete`, `insertChart`; id lạ | pivot-tables "Overlapping output is refused" | PASS |
| S52 | `insert.slicer`, `insert.timeline`, `table.insertSlicer`, `slicer.*`, `timeline.*` | pivot-filter-surfaces (mọi requirement) | FAIL → ANA-19 (cả 11 lệnh trả về `unsupported`) |
| S53 | `chart.insert` column, line, pie, scatter, area, bar, doughnut, radar, waterfall, combo | chart-definition "Building a chart headless" | PASS |
| S54 | `chart.insert` bubble, stock, histogram, box-whisker, treemap | chart-definition "Supported chart types are declared" | FAIL → ANA-20 |
| S55 | `chart.update` (kiểu, tiêu đề, trục, error bar, vùng, neo), `chart.delete`, hoàn tác | chart-definition | PASS |
| S56 | `chart.update`: trục min ≥ max, `axisMin=abc`, id lạ | chart-definition | PASS (từ chối bằng tiếng Việt) |
| S57 | `chart.insert` với neo không hợp lệ, `errorBar` âm | visual-objects | FAIL → ANA-28 |
| S58 | `chart.insert range=A:C` và `A:D` trên 10 000 dòng | yêu cầu tốc độ cả cột | PASS (dưới 1 giây sau khi nhập) |
| S59 | `chart.insert` vùng nhiều khối (`A1:A4;C1:C4`) | phạm vi nhiệm vụ | FAIL → ANA-32 |
| S60 | Tiêu đề biểu đồ tiếng Việt, lưu rồi mở lại | chart-definition | PASS trong VietCell; FAIL về định dạng XLSX → ANA-09 |
| S61 | Kết quả lệnh có trả về id hoặc định nghĩa đối tượng vừa tạo | chart-definition "Listing…", visual-objects "Listing objects", sparklines "Listing…" | FAIL → ANA-21 |
| S62 | `sparkline.insert` line, column, winloss; `clear`; hoàn tác; giá trị ô được giữ | sparklines "Cell content coexists…" | PASS |
| S63 | `sparkline.insert` trên vùng rỗng hoặc có lỗi; `clear` khi không có sparkline | sparklines "Errors are omitted and reported", "all-empty range… says so" | FAIL → ANA-29 |
| S64 | `sparkline.insert` 10 000 dòng | sparklines "bounded" | PASS |
| S65 | `object.insertImage`, `Shape`, `Icon`, `TextBox`, `WordArt`, `SmartChip`; `object.update`, `object.delete`; hoàn tác | visual-objects | PASS |
| S66 | Ảnh lỗi, ảnh không có, BMP, kích thước 0 hoặc âm, loại hình lạ | visual-objects "Degenerate size is refused", "Unsupported format…" | PASS |
| S67 | Tên biểu tượng lạ, kiểu WordArt lạ, neo không hợp lệ | visual-objects | FAIL → ANA-28 |
| S68 | Đối tượng, biểu đồ, sparkline khi chèn hoặc xoá hàng và cột | visual-objects "Insert shifts an anchored object", sparklines "Insert adjusts…" | FAIL → ANA-01 |
| S69 | Byte của ảnh sau khi lưu XLSX | visual-objects "Scaling does not re-encode…" | FAIL → ANA-08 |
| S70 | `page.setBackground` / `clearBackground` / hoàn tác; lưu | — | PASS trong phiên; FAIL khi lưu → ANA-10 |
| S71 | `macro.record`, `macro.play`, `automation.script` chạy không giao diện | command-line "command executable in the GUI SHALL be executable here", scripts "Stepping is available headless" | FAIL → ANA-18 |
| S72 | `history.groupBegin`/`End`, `automate.stopAction` khôi phục nhóm đang mở | scripts-and-recording "Stopping restores undo" | PASS |
| S73 | `collab.share`, `collab.lockRange` dương tính và âm tính; lưu | — | PASS (lưu trong tên ẩn). `collab.share` không tham số vẫn chạy → ANA-29 |
| S74 | Khoá vùng có chặn sửa ô không | model/range-permissions (ngoài đầu vào của tôi) | GAP (`cell.set` vào vùng do "Bình" khoá vẫn thành công) |
| S76 | Hoàn tác `pivot.create`, `data.consolidate`, `analysis.forecastSheet` | command-registry "A document change is undoable" | PASS (vùng ra được xoá; trang "Dự báo" mất) |
| S77 | Hoàn tác `data.group`, `data.ungroup`, `collab.lockRange` | command-registry | PASS |
| S78 | Xoá các hàng mà đối tượng phủ lên | visual-objects "Deleting the spanned cells deletes the object" | FAIL → ANA-01 |
| S75 | Không có dòng "gặp lỗi ngoài dự kiến" hay panic nào trong mọi lần chạy | no-panic | PASS |

## 2. Lỗi

Mỗi lỗi dưới đây đã tái hiện 2 lần bằng kịch bản tối thiểu (`repro\Rxx.vcs` hoặc `repro\Lx.vcs`),
trừ khi ghi khác. Kịch bản viết theo cú pháp `script`. Các dòng `cell.set` dữ liệu được rút gọn.

### ANA-01 · Cao · Đối tượng, biểu đồ và sparkline không dịch theo khi chèn hoặc xoá hàng, cột
- Spec: `model/visual-objects` "Objects survive structural edits…" (Insert shifts an anchored
  object; Deleting the spanned cells deletes the object). `render/sparklines` "Sparklines follow
  structural edits". `model/chart-definition` "Chart follows its data".
- Tái hiện (`repro\R01.vcs`):
  ```
  cell.set cell=C5 text=1
  cell.set cell=D5 text=2
  object.insertShape kind=rectangle anchor=D5 width=50 height=20
  chart.insert range=C5:D6 type=column anchor=F5
  sparkline.insert source=C5:D5 destination=E5
  row.insert at=1 count=2
  file.saveAs path=R01.xlsx
  ```
- Mong đợi: neo thành D7 và F7; vùng biểu đồ C7:D8; sparkline nguồn C7:D7, đích E7.
- Thực tế, trong XLSX:
  - `"anchor":"D5"`
  - `"range":"C5:D6"`
  - `"source":"C5:D5","destination":"E5"`
- Hệ quả: biểu đồ vẽ sai ô. Lần thử thêm `column.insert` cũng cho kết quả y nguyên.
- Xoá hàng (`repro\U4.vcs`): hình neo ở D5, chạy `row.delete at=4 count=4` (xoá hết các hàng hình
  phủ). Hình vẫn còn với `"anchor":"D5"`, không bị xoá và không có báo cáo nào. Mong đợi: hình bị
  xoá (hoàn tác được) và kết quả có báo.
- Tái hiện 2 lần: có.

### ANA-02 · Cao · Pivot không theo chèn hàng, refresh cho tổng sai và để lại hàng cũ
- Spec: `analysis/pivot-tables` "Pivot tables follow structural edits…" (Insertion adjusts the
  source range).
- Tái hiện (`repro\R02.vcs`):
  - Nguồn A1:B3 gồm X=5, Y=2.
  - `pivot.create source=A1:B3 destination=D1 rows=Nhóm values="Giá trị"`
  - `row.insert at=3`, sau đó nhập Z=10 vào A3:B3.
  - `pivot.refresh id=pivot1`
- Mong đợi: X 5, Z 10, Y 2, Tổng cộng 17.
- Thực tế: `X 5 | Z 10 | Tổng cộng 15 | Tổng cộng 7`.
  - Y bị loại vì nguồn vẫn là `A1:B3`.
  - Hàng "Tổng cộng 7" cũ vẫn còn.
- Tái hiện 2 lần: có.

### ANA-03 · Cao · Kịch bản what-if ghi vào sai ô sau khi chèn hàng, và vẫn chạy được khi ô đã bị xoá
- Spec: `analysis/what-if` "A scenario referring to deleted cells is reported… showing it fails
  rather than writing to the wrong cells".
- Tái hiện (`repro\R03.vcs`):
  ```
  cell.set cell=A1 text=1
  cell.set cell=A2 text=2
  whatif.scenarioSave name="Kịch bản" cells=A1:A2 values="10;20"
  row.insert at=1
  whatif.scenarioApply name="Kịch bản"
  file.exportCsv path=R03a.csv
  row.delete at=2 count=2
  whatif.scenarioApply name="Kịch bản"
  ```
- Mong đợi: lần áp dụng thứ nhất ghi vào A2:A3; lần thứ hai thất bại với lý do kịch bản bị hỏng.
- Thực tế:
  - R03a = `10 | 20 | 2`: ghi vào A1:A2, đè lên giá trị gốc đã dời xuống.
  - Lần thứ hai vẫn `done`.
- Tái hiện 2 lần: có.

### ANA-04 · Cao · Hợp nhất theo nhãn cột trái coi hàng đầu là tiêu đề, làm mất dữ liệu
- Spec: `analysis/data-tools` "Consolidation by label aligns different orders".
- Tái hiện (`repro\R26.vcs`):
  - Vùng 1: Hà Nội 100, Huế 50. Vùng 2: Cần Thơ 9, Huế 1.
  - `data.consolidate sources="A1:B2;D1:E2" destination=G1 function=sum byLabels=true leftColumn=true topRow=false`
- Mong đợi: Hà Nội 100, Huế 51, Cần Thơ 9.
- Thực tế:
  ```
  G1:"" | H1:100 | I1:9
  G2:Huế | H2:50 | I2:1
  ```
  - "Hà Nội" và "Cần Thơ" bị mất.
  - Huế không được cộng chung thành 51.
  - Kết quả vẫn báo `done`.
- Tái hiện 2 lần: có.

### ANA-05 · Cao · Thống kê mô tả ghi đè dữ liệu có sẵn, kể cả vùng đầu vào, mà không cảnh báo
- Spec: `analysis/data-tools` "Every data tool… reports its effect", "never a bare success".
  `data.textToColumns` và `pivot.create` đều từ chối ghi đè; lệnh này thì không.
- Tái hiện (`repro\R08.vcs`):
  ```
  cell.set cell=A1 text=5
  cell.set cell=A2 text=7
  cell.set cell=A3 text=9
  cell.set cell=C2 text="Quan trọng"
  analysis.describe range=A1:A3 destination=C1
  ```
- Thực tế: C2 thành "Số lượng", trạng thái `done` không có cảnh báo.
- Với `destination=A3` trên A1:A8, các ô A3:A8 dữ liệu gốc bị thay bằng bảng thống kê.
- Tái hiện 2 lần: có.

### ANA-06 · Cao · Bảng dữ liệu what-if là giá trị tĩnh, không tính lại, không lưu định nghĩa
- Spec: `analysis/what-if` "Results recompute on change", "Data table definition survives".
- Tái hiện (`repro\R09.vcs`):
  - A1=2, A3=`=A1*10`, D2=`=A3`, C3=1, C4=5.
  - `whatif.dataTable range=C2:D4 columnInput=A1`
  - Sau đó đổi A3 thành `=A1*100`.
- Mong đợi: D3=100, D4=500.
- Thực tế: D3=`10`, D4=`50` (giữ nguyên). Trong XLSX chỉ có `<v>`, không có công thức `TABLE`.
- Bảng 2 biến (`s\dtb.vcs`) cũng vậy: G2 vẫn 51 sau khi công thức đổi.
- Tái hiện 2 lần: có.

### ANA-07 · Cao · Phân cấp (group, subtotal) mất khi lưu XLSX, không có cảnh báo
- Tham chiếu: nhiệm vụ yêu cầu giữ outline khi lưu rồi mở lại; `engine/command-registry`
  "Import loses data… success with warnings" (mất dữ liệu phải có cảnh báo).
- Tái hiện (`repro\R04.vcs`):
  ```
  data.group rows=2:3
  data.hideDetail rows=2:3
  file.saveAs path=R04.xlsx
  ```
- Thực tế:
  - Các hàng chỉ có `hidden="1"`, không có `outlineLevel` hay `<outlinePr>`.
  - `saveAs` trả về `done` không cảnh báo.
  - Mở lại rồi chạy `data.ungroup rows=2:3` báo "Không tìm thấy nhóm phân cấp phù hợp để bỏ nhóm".
  - `data.subtotal` + `showLevels` cũng mất cấp.
- Tái hiện 2 lần: có.

### ANA-08 · Cao · Ảnh chèn vào không được lưu byte vào tệp XLSX
- Spec: `model/visual-objects` "Images are placed… without re-encoding" (Scaling does not
  re-encode: stored bytes byte-identical).
- Tái hiện (`repro\R05.vcs`):
  ```
  object.insertImage path=anh.png anchor=B2 width=80 height=60
  file.saveAs path=R05.xlsx
  ```
- Thực tế:
  - Gói không có `xl/media/*` hay phần nào chứa ảnh.
  - Chỉ có tên ẩn `_vc_objects` chứa `"text":"anh.png"` và `"extra":"bytes:75"`.
  - Mở tệp ở máy khác (không có anh.png bên cạnh) sẽ mất ảnh.
- Tái hiện 2 lần: có.

### ANA-09 · Trung bình · Biểu đồ, pivot, sparkline, đối tượng, chia sẻ chỉ lưu dạng JSON trong tên ẩn; Excel không thấy
- Spec: `model/chart-definition` Purpose ("means the same thing… written to a file").
  `engine/command-registry` "Import loses data" (phải là success with warnings).
- Tái hiện: `s\ch.vcs`, `s\pr.vcs`, `s\sp.vcs`, `s\obj.vcs`, sau đó `file.saveAs`.
- Thực tế:
  - Gói chỉ gồm `[Content_Types].xml, _rels, workbook.xml, sheet1.xml, styles, theme, sharedStrings, docProps`.
  - Không có `xl/charts`, `xl/drawings`, `xl/pivotTables`, `pivotCache` hay `x14:sparklineGroups`.
  - Thay vào đó là `<definedName name="_vc_charts" hidden="1">[{"id":"chart1",…}]`.
  - Tương tự cho `_vc_pivots`, `_vc_sparklines`, `_vc_objects`, `_vc_sharing`, `_vc_locks`.
  - `_sc_scenarios` được lưu dưới dạng chuỗi trong ngoặc kép, là công thức hợp lệ. Còn `_vc_charts`
    và `_vc_pivots` là `[{…}]` trần, không phải công thức hợp lệ cho tên định nghĩa. Excel có thể
    báo tệp lỗi; tôi chưa kiểm chứng vì không có Excel.
  - `saveAs` không cảnh báo gì.
  - Khi mở lại, VietCell đọc được hết; lại cảnh báo nhầm "Chỉ nhập giá trị ô và định dạng cơ bản".
  - `exportCsv` cảnh báo "Không mang theo tên đã định nghĩa: _vc_pivots".
- Tái hiện 2 lần: có.

### ANA-10 · Trung bình · Ảnh nền trang tính không được lưu
- Tái hiện (`repro\R07.vcs`):
  ```
  page.setBackground path=anh.png
  file.saveAs path=R07.xlsx
  ```
- Thực tế: không có media, `<picture>` hay tên ẩn nào. Lệnh trả về `done`, không cảnh báo.
- Tái hiện 2 lần: có.

### ANA-11 · Trung bình · Pivot coi giá trị lỗi là 0 thay vì báo lỗi
- Spec: `analysis/pivot-tables` "An error in the source is reported, not aggregated".
- Tái hiện (`repro\R10.vcs`):
  - X có hai bản ghi: 5 và `=1/0`.
  - Giá trị dùng `average`, đặt `columns="Ghi chú"`.
- Thực tế: trung bình của X là `2,5`, tức lỗi được tính như 0. Tổng của X là `5`, không có `#DIV/0!`.
- Tái hiện 2 lần: có.

### ANA-12 · Trung bình · Pivot hiện 0 cho ô không có bản ghi
- Spec: `analysis/pivot-tables` "Empty-cell text is used". Trung bình của tập rỗng không phải 0.
- Tái hiện: `s\pv.vcs` với `values="Doanh thu:average"`, `columns=Tỉnh`. Ví dụ cặp Đà Nẵng và
  Thịt không có bản ghi nào.
- Thực tế: ô đó là `0`. Trong `repro\R10.vcs`, nhóm Y không có giá trị cũng ra `0`.
- Tái hiện 2 lần: có.

### ANA-13 · Trung bình · Trường văn bản ở vùng giá trị mặc định là Tổng (ra 0), không phải Đếm
- Spec: `analysis/pivot-tables` "Text field defaults to count".
- Tái hiện: `pivot.create … rows=Nhóm values="Ghi chú"` (`repro\R10.vcs`).
- Thực tế: tiêu đề "Tổng (Ghi chú)", mọi giá trị `0`.
- Tái hiện 2 lần: có.

### ANA-14 · Trung bình · Pivot thiếu các hàm tổng hợp bắt buộc
- Spec: `analysis/pivot-tables` "Aggregation functions are declared…". Phải có ít nhất product,
  count numbers, stdev và var (mẫu và tổng thể).
- Tái hiện: `values="Doanh thu:stdev"`. Cũng thử `varp`, `product`, `countnums`, `var`,
  `stdevp` và 6 cách viết khác.
- Thực tế: đều báo `Hàm tổng hợp PivotTable không hợp lệ`. Chỉ có sum, count, average, max, min.
- Tái hiện 2 lần: có.

### ANA-15 · Trung bình · Bộ lọc pivot sai cú pháp hoặc trường không tồn tại bị bỏ qua im lặng
- Tái hiện:
  - `pivot.create … filters="Tỉnh=Huế"`
  - `pivot.create … filters="Không có trường"` (`repro\R10.vcs`)
  - `filters="Tỉnh=Không có"`
- Thực tế:
  - Đều `done`, báo cáo không lọc (tổng 1730).
  - Định nghĩa vẫn lưu `"filters":["Tỉnh=Huế"]`.
  - Cú pháp đúng (`Tỉnh:Huế`) thì lọc được (169, 38, 65), không có tài liệu nào nêu cú pháp này.
  - Trong khi đó `rows="Không có"` thì bị từ chối.
- Tái hiện 2 lần: có.

### ANA-16 · Trung bình · Tổng phụ trên dữ liệu chưa sắp xếp chậm theo cấp số, gần như treo
- Spec: `analysis/data-tools` "Subtotal…"; yêu cầu không treo.
- Tái hiện (`repro\R16.vcs`):
  ```
  file.importCsv path=b3k.csv delimiter=;
  data.subtotal range=A1:D3001 groupBy=A function=sum columns=C header=true
  ```
- Thực tế:
  - 1 000 dòng: 6 giây. 3 000 dòng: 24,7 / 38,3 / 132 giây qua ba lần chạy.
  - 10 000 dòng: quá thời hạn 60 giây. Chạy lại không giới hạn (`repro\R16b.vcs`) mất **475 giây**
    (gần 8 phút); trong suốt thời gian đó tiến trình không phản hồi.
  - Cùng 10 000 dòng nhưng đã sắp xếp (6 nhóm) chỉ mất 0,77 giây và cho tổng đúng.
- Tái hiện 2 lần: có.

### ANA-17 · Trung bình · `automate.stopAction` được chấp nhận làm dòng kịch bản
- Spec: `automation/scripts-and-recording` "A script cannot stop itself — loading fails naming that
  entry". `commands.md`: "without inserting a stop instruction".
- Tái hiện (`repro\R17.vcs`):
  ```
  cell.set cell=A1 text=x
  automate.stopAction
  ```
- Thực tế: `done-with-warnings` "Đã dừng thao tác; các nhóm hoàn tác đang mở đã được khôi phục", exit 0.
- Tái hiện 2 lần: có.

### ANA-18 · Trung bình · Ghi và phát macro, kịch bản lệnh không chạy được ngoài giao diện
- Spec: `automation/command-line` "A command executable in the graphical interface SHALL be
  executable here". `scripts-and-recording` "Stepping is available headless". Hướng dẫn §11: "Mọi
  thao tác trên giao diện đều có lệnh tương ứng".
- Tái hiện: `macro.record` (tương tự `macro.play`, `automation.script`).
- Thực tế:
  - `failed` với thông báo "Macro chỉ ghi và phát lại được trong giao diện đồ họa".
  - `automation.script` cũng báo câu về macro.
  - Trạng thái là `failed`, không phải `unsupported`.
- Tái hiện 2 lần: có.

### ANA-19 · Trung bình · Slicer và Timeline chưa có, dù hướng dẫn và bảng tính năng nói là có
- Spec: `analysis/pivot-filter-surfaces` (toàn bộ). Hướng dẫn sử dụng §5.11 ghi "thêm slicer".
  (Ký hiệu ✓ trong feature-matrix chỉ nghĩa là "đã đặc tả", nên không dùng làm căn cứ.)
- Tái hiện: `insert.slicer table=T column=X at=A1` (`repro\L4.vcs`).
- Thực tế: `unsupported` "Chưa hỗ trợ: Mô hình trang tính chưa hỗ trợ đối tượng bộ lọc dữ liệu và
  dòng thời gian". Cả 11 lệnh slicer và timeline đều như vậy.
- Tái hiện 2 lần: có.

### ANA-20 · Trung bình · Thiếu 5 loại biểu đồ bắt buộc và báo "failed" thay vì "unsupported"
- Spec: `model/chart-definition` "Supported chart types are declared…" (ít nhất bubble, stock,
  histogram, box-and-whisker, treemap; danh mục liệt kê được). `engine/command-registry` "Unsupported
  feature is requested → refusal". Cột VietCell của `docs/feature-matrix.md` (dòng Charts) ghi
  "17 loại", nhưng tôi chỉ tìm được 10 loại chạy được.
- Tái hiện: `chart.insert range=A1:B1 type=histogram` (`repro\L1.vcs`). Cũng thử bubble, stock,
  boxWhisker, box, treemap và 14 tên khác.
- Thực tế: `failed` "Loại biểu đồ không được hỗ trợ". Không có lệnh nào liệt kê loại biểu đồ.
- Tái hiện 2 lần: có.

### ANA-21 · Trung bình · Lệnh tạo không trả về id; không có lệnh đọc hoặc liệt kê đối tượng
- Spec:
  - `model/chart-definition` "Building a chart headless… reported in the result", "Listing a chart's definition".
  - `model/visual-objects` "Listing objects from automation".
  - `render/sparklines` "Listing reports the group's configuration".
  - `analysis/pivot-tables` "Listing the layout", "Stale state is visible".
- Tái hiện: `chart.insert range=A1:C4 type=column`.
- Thực tế:
  - Chỉ trả về `{"status":"done","text":"Đã hoàn tất","warnings":["Đã dùng mặc định: pivotId = "]}`.
  - Phải đoán id (`chart1`, `img1`, `shape1`, `pivot1`).
  - Không có lệnh list hay get nào cho các đối tượng này.
- Tái hiện 2 lần: có.

### ANA-22 · Trung bình · Hợp nhất không báo ô không phải số, nhãn thiếu; theo vị trí thì cộng cả cột nhãn ra 0
- Spec: `analysis/data-tools` "A label missing from one source is reported", "Non-numeric cells are
  reported, not coerced", "A partial outcome is not reported as success".
- Tái hiện (`repro\R25.vcs`): B2="abc"; `data.consolidate sources="A1:B2;D1:E2" destination=G10 function=sum`.
- Thực tế:
  - G10:G11 = `0 | 0`, tức nhãn chữ bị cộng thành 0.
  - "abc" bị bỏ qua mà không báo.
  - Kết quả là `done` trơn.
  - Theo nhãn (`s\con.vcs`): Cần Thơ chỉ có trong một nguồn, không có cảnh báo về độ phủ.
- Tái hiện 2 lần: có.

### ANA-23 · Thấp · Công cụ dữ liệu chỉ báo "Đã hoàn tất", không nêu tác động
- Spec: `analysis/data-tools` "Rows that do not match are left empty and reported"; "report…
  what it changed, what it skipped".
- Tái hiện (`repro\R24.vcs`): `data.flashFill range=B1:B3` với "Võ" không khớp mẫu.
- Thực tế:
  - `done` "Đã hoàn tất", không nêu dòng nào được điền hay bỏ trống.
  - `data.textToColumns` cũng không báo số cột hay số ô.
  - `data.trimWhitespace` chỉ trả về con số trần "1".
- Tái hiện 2 lần: có.

### ANA-24 · Thấp · Dò tìm mục tiêu không nêu giá trị gần nhất và không giải thích khi ô thay đổi không liên quan
- Spec: `analysis/what-if` "Non-convergence… names the closest value found", "input cell the
  formula does not depend on → fails explaining which".
- Tái hiện:
  - D1=3, D2=`=D1*D1+1`.
  - `whatif.goalSeek targetCell=D2 targetValue=0 changingCell=D1`
  - `whatif.goalSeek targetCell=D2 targetValue=0 changingCell=E1`
- Thực tế:
  - Cả hai đều ra "Goal Seek không tìm được nghiệm", không có giá trị gần nhất.
  - Câu báo lẫn tên tiếng Anh "Goal Seek", trong khi giao diện gọi là "Dò tìm mục tiêu".
- Không kiểm tra được ô đầu vào có được khôi phục hay không (xem phần NOT RUN).
- Tái hiện 2 lần: có.

### ANA-25 · Trung bình · Bộ giải không báo giá trị mục tiêu và biến; mô hình không lưu cùng sổ
- Spec: `analysis/what-if` "Optimizer from automation: the outcome, the objective value and the
  variable values are reported"; "What-if models are saved with the workbook… Optimizer model
  survives a round trip".
- Tái hiện (`s\sols.vcs`): `solver.run objective=B1 goal=max variables=A1:A2 constraints="B2<=14;B3<=18"`, sau đó `file.saveAs`.
- Thực tế:
  - Văn bản kết quả chỉ có "Trạng thái bộ giải: tối ưu (Simplex LP, 4 lần tính)".
  - XLSX không có tên `solver_*`, cũng không có tên ẩn nào cho mô hình.
- Tái hiện 2 lần: có.

### ANA-26 · Thấp · Thông báo lỗi địa chỉ chưa dịch, còn tiếng Anh
- Spec: `engine/command-registry` "Warnings are translated".
- Tái hiện:
  - `repro\L3.vcs`: `data.removeDuplicates range=A1:A2 columns=1`
  - `repro\L2.vcs`: `selection.set cell=A1 range="A1:A2;C1:C2"`
- Thực tế:
  - "Không thực hiện được: `1` cannot appear at position 0 of an address".
  - "`;` cannot appear at position 2 of an address".
  - `columns=Tên` báo "the address ends before its row".
  - Ràng buộc solver `A1=integer` báo "that column is outside the grid; valid values are 1 to 16384".
- Tái hiện 2 lần: có.

### ANA-27 · Thấp · Mã thoát và stderr chưa đúng hợp đồng dòng lệnh
- Spec: `automation/command-line` "Warnings are distinguishable from clean success", "Exit codes…
  unsupported operation, invalid arguments…", "Redirection does not lose them".
  `docs/commands.md` lại ghi DoneWithWarnings = 0, mâu thuẫn với spec.
- Thực tế:
  - `done-with-warnings` cho exit 0, giống thành công sạch.
  - `unsupported` cho exit 1, giống `failed`.
  - Thiếu tham số bắt buộc (`run chart.insert`) cho exit 1, trong khi tham số lạ cho exit 2.
  - Ở chế độ người đọc, cảnh báo `! …` và lỗi in ra stdout; stderr rỗng.
  - Tệp `.xyz` chứa văn bản được mở như CSV, exit 0 (commands.md nói định dạng lạ → 4).
- Tái hiện 2 lần: có.

### ANA-28 · Thấp · Không kiểm tra neo và giá trị liệt kê
- Tái hiện (`repro\L1.vcs`):
  ```
  chart.insert range=A1:B1 type=column anchor="khong phai o"
  object.insertIcon name=khongco anchor=XFE1
  object.insertWordArt text=x style=khongco
  chart.update id=chart1 errorBar=-5
  ```
- Thực tế:
  - Tất cả đều `done`.
  - Tệp lưu `"anchor":"khong phai o"`.
  - Màu biểu tượng `#FF0000` được lưu thành `'#FF0000` (có dấu nháy thừa).
- Tái hiện 2 lần: có.

### ANA-29 · Thấp · Thao tác không làm gì vẫn báo thành công; sparkline không báo vùng rỗng
- Spec: `engine/command-registry` "SHALL NOT silently do nothing". `render/sparklines` "An
  all-empty range draws nothing and says so", "Errors are omitted and reported".
- Tái hiện (`repro\L1.vcs`), tất cả đều `done`:
  - `data.hideDetail rows=5:6` trên hàng chưa nhóm (còn thêm một bước hoàn tác).
  - `sparkline.clear range=H1:H5` khi không có sparkline.
  - `collab.share` không tham số.
  - `sparkline.insert source=Y1:Z1 destination=C1` trên vùng rỗng.
  - `whatif.dataTable` khi ô công thức trống (`s\dtb2.vcs`).
- Tái hiện 2 lần: có.

### ANA-30 · Thấp · Chữ tiếng Việt trong kết quả còn sai sót
- Lỗi chính tả "lối bỏ qua hoa thường nhưng **giự** dấu" (đúng là "giữ") trong `data.removeDuplicates`.
- Dùng dấu chấm thập phân trong văn bản vi-VN:
  - `home.analyzeData` → "TB 9.00".
  - `whatif.goalSeek` → "hội tụ về 0.14452148137703585".
- `data.columnStats` trả `"mean":0.0` khi `numeric:0`; nên là null hoặc lỗi.
- Tái hiện 2 lần: có.

### ANA-31 · Thấp · Trang dự báo mất định dạng ngày ở cột thời gian
- Tái hiện: `s\fc.vcs`, `analysis.forecastSheet values=B2:B7 timeline=A2:A7 periods=3 confidence=0.95 sheet="Dự báo"`.
- Thực tế: cột "Thời gian" ra `46023`, `46054`… thay vì `01/01/2026`. Không có biểu đồ đi kèm.
- Tái hiện 2 lần: có.

### ANA-32 · Thấp · Biểu đồ không nhận vùng nhiều khối
- Tái hiện: `chart.insert range="A1:A4;C1:C4" type=column`. Đã thử cả `,`, `(…)`, dấu cách và tên trang.
- Thực tế: "Định dạng vùng dữ liệu không hợp lệ". `selection.set` vùng nhiều khối cũng lỗi (ANA-26).
- Tái hiện 2 lần: có.

### ANA-33 · Thấp · `list --json` không liệt kê các lựa chọn; lỗi chọn sai không gợi ý
- Spec: `engine/command-registry` "Commands are discoverable and self-describing".
- Thực tế:
  - Tham số `choice` chỉ có `name/kind/required`.
  - `mode=fixed` báo "lựa chọn không hợp lệ: fixed" mà không nêu `fixedWidth`.
  - Mode của `collab.lockRange` chỉ đoán ra được `lock`.
- Tái hiện 2 lần: có.

### ANA-34 · Thấp · Pivot không nhận tên bảng làm nguồn
- Spec: `analysis/pivot-tables` "A pivot table SHALL be built from a cache taken from a range or a table".
- Tái hiện: `insert.table range=A1:D31 name=BanHang`, sau đó `pivot.create source=BanHang destination=G1 rows=Tỉnh values="Doanh thu"`.
- Thực tế: báo "Định dạng vùng dữ liệu không hợp lệ".
- Tái hiện 2 lần: có.

### ANA-35 · Thấp · Thống kê không chạy được trên cả cột
- Tái hiện:
  - `analysis.describe range=A:A` → "Vùng đầu vào vượt quá giới hạn 1000000 ô".
  - `data.columnStats range=A:A` → "tối đa 200000 ô".
- Hai lệnh có hai giới hạn khác nhau. Biểu đồ thì nhận `A:A` và chạy nhanh.
- Tái hiện 2 lần: có.

## 3. GAP và NOT RUN

**GAP: chưa có lệnh hoặc chưa có trong spec ở chế độ không giao diện**
- Thứ tự mục pivot và slicer theo bảng chữ cái tiếng Việt: không có tham số sắp xếp.
- CLI thiếu các lệnh con inspect, convert, eval, print, render và `--help`. Không có tuỳ chọn
  locale/ngôn ngữ, và kết quả không nêu locale đã dùng.
- Biểu đồ chưa có lệnh cho: trendline, trục phụ, chú giải, nhãn dữ liệu, xử lý ô trống.
- Sparkline chưa có lệnh cho: điểm đánh dấu, tỉ lệ nhóm hay riêng.
- Đối tượng chưa có lệnh cho: xoay, thứ tự lớp, nhóm, cắt ảnh, cách neo.
- Pivot chưa có: sắp xếp, layout, hiển thị giá trị theo %, nhóm ngày/số, trường tính, drill,
  bật tắt tổng phụ.
- What-if chưa có: báo cáo tổng hợp kịch bản, báo cáo answer/sensitivity của solver.
- Phát lại kịch bản: không bước từng dòng được; không có tuỳ chọn chạy tiếp khi lỗi; không ghi locale.
- Sandbox: CLI `script` đọc được đường dẫn ngoài thư mục làm việc (`object.insertImage path=../anh_out.png`
  thành công). Spec scripts "Paths in a script are sandboxed" có thể áp dụng, cần quyết định.
- Khoá vùng: `collab.lockRange owner="Bình" mode=lock` rồi `cell.set A1` vẫn thành công. Spec
  `model/range-permissions` không nằm trong đầu vào của tôi.
- Quan hệ dữ liệu (`data.relationship`) không được lưu ra tệp. Bảng tính năng ghi Data Model: Không.
- Mở lại chính tệp XLSX VietCell vừa lưu, sửa, rồi `saveAs` thì bị chặn cho đến khi đặt
  `allowConversion=true`. Cảnh báo lúc mở ("chỉ giá trị và định dạng cơ bản") không đúng, vì biểu
  đồ, pivot và kịch bản vẫn được khôi phục. Phần này thuộc nhóm IO.

**NOT RUN**
- Các kịch bản chỉ có trên giao diện: bàn phím, tương phản, giao diện sáng/tối, trình đọc màn hình,
  bố cục và vẽ biểu đồ, vẽ sparkline. Lý do: không được mở GUI, và CLI không có lệnh render.
- assist.*: không có mạng và không có khoá API.
- Khôi phục ô đầu vào sau khi goal seek hoặc solver thất bại, và rollback khi kịch bản lỗi: CLI dừng
  ngay ở dòng lỗi nên không quan sát được trạng thái sau đó.
- Tệp mã hoá thật (exit 5): chỉ thử với tệp OLE giả, kết quả exit 3 "Tệp bị hỏng".
- Ngắt bằng tín hiệu và tiến độ trên terminal: chưa chạy.
- Mở các tệp VietCell tạo ra bằng Excel hoặc LibreOffice: máy không có Excel.
- Cập nhật khi theme đổi, sinh mã macro: không có lệnh tương ứng.

## Ghi chú hiệu năng (10 000 dòng; thời gian đã gồm nhập CSV khoảng 2,6 giây và lưu)

| Thao tác | Thời gian |
|---|---|
| `chart.insert` C:C / A:D / scatter / pie | 5–9 giây |
| `sparkline.insert` 10 000 ô | 4,4 giây |
| `pivot.create` | 6,6 giây |
| `analysis.describe` | 11 giây |
| `removeDuplicates` | 12 giây |
| `columnStats` | 11 giây |
| `home.analyzeData` | 10 giây |
| `data.subtotal` trên dữ liệu chưa sắp xếp | 475 giây (ANA-16); khi đã sắp xếp: 0,8 giây |

Máy đang chịu tải từ người kiểm thử khác, nên thời gian dao động.

## Ghi chú về cách ly dữ liệu ứng dụng (%LOCALAPPDATA%, %APPDATA%)

- Từ khoảng 12:57 ngày 21/12/2026, mọi lệnh CLI chạy với `LOCALAPPDATA` = `qa-analysis\lad` và
  `APPDATA` = `qa-analysis\ad`. Trước mốc đó (12:07–12:57) tôi chỉ đặt `VIETCELL_RECOVERY_DIR`.
- Trong thời gian đó tôi không gọi `history.versionSave`, `history.versionRestore`, `history.versionList`,
  `file.recovery*`, `assist.*` hay lệnh cài đặt nào.
- Đã thử lại với LOCALAPPDATA/APPDATA cách ly, gồm `cell.set`, `file.saveAs`, `file.open`,
  `file.save`, `chart.insert`, `exportCsv`: thư mục `lad` và `ad` vẫn trống. Vậy các lệnh tôi dùng
  không ghi vào hồ sơ thật.
- Trong `<HOME>\AppData\Local\VietCell\versions` có các thư mục phiên bản tạo lúc 12:08,
  12:18 (3 thư mục) và 12:36 (3 thư mục). Tôi không gọi lệnh phiên bản nên có lẽ chúng không phải
  của tôi, nhưng không chứng minh chắc được. Tôi không xoá gì bên ngoài thư mục của mình.
- Lệnh chạy nền đo `data.subtotal` 10 000 dòng (`repro\R16b.vcs`, 12:52–13:00) chỉ có
  `file.importCsv` và `data.subtotal`. Lệnh này chạy trước khi tôi cách ly LOCALAPPDATA.
