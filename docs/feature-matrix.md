# VietCell ↔ Excel / Google Sheets — truy vết sang OpenSpec

Bảng tính năng theo tab ribbon, mỗi dòng trỏ về capability đặc tả nó trong `openspec/`.

> **File sinh một phần.** Cột *Tab*, *Tính năng*, *VietCell*, *Mã*, *Đợt*, *PIC* do người viết.
> Cột *Spec* và *Trạng thái* phải khớp với `openspec/` — `python tools/check-feature-matrix.py`
> kiểm mọi capability path trong file này có thật, và `--check` dùng được trong CI.

**Mã**: `C` = parity với Excel · `M` = mới của VietCell · `V` = đặc thù tiếng Việt
**Trạng thái**: `✓` đã đặc tả · `◐` đặc tả một phần · `✗` chưa đặc tả · `—` cố ý ngoài phạm vi

---

## File

| Tính năng ở Microsoft / Google | VietCell | Mã | Đợt | PIC | Spec | TT |
|---|---|---|---|---|---|---|
| New (mẫu), Open, Save (xlsx, xls, csv, ods, pdf); Google: Import, Download | xlsx mặc định, xls, ods; xlsb chỉ nhập; mẫu bảng điểm, danh sách lớp | C + M | MVP | HuyNV99 | `io/spreadsheet-package` · `io/foreign-format-import` · `io/delimited-text` · `io/pdf-export` | ◐ |
| Import CSV chọn bảng mã | UTF-8, UTF-16, Windows-1258, TCVN3, VNI; tự đề xuất bảng mã | M | MVP | HuyNV99 | `io/delimited-text` | ✓ |
| Print, Print Area, Xuất PDF | Có, kèm page break preview | C | MVP | HuyNV99 | `io/print-layout` · `io/pdf-export` · `ui/view-modes` | ✓ |
| Version history; Spreadsheet settings (Locale, Time zone, Calculation) | Lịch sử như §0. Locale vi-VN: 1.234,5, dd/mm/yyyy, dấu `;` | M; V | MVP | HuyNV99 | `io/version-history` · `localization/locale-data` · `calc/dependency-recalculation` | ◐ |

**◐ còn thiếu**: Version history (lịch sử phiên bản) chưa cài đặt. xls/xlsb/ods đã nêu tên trong
requirement và time zone đã đặc tả (change `small-fr-table-corrections`, đã merge); mẫu/template
đã có requirement (change `close-feature-matrix-quick-wins`, chờ review) — cập nhật TT sau khi
merge.

## Home

| Tính năng | VietCell | Mã | Đợt | PIC | Spec | TT |
|---|---|---|---|---|---|---|
| Clipboard, Format Painter | Có | C | MVP | HuyNV99 | `engine/editing-operations` · `model/styles-and-formatting` | ✓ |
| Font, Alignment (wrap, merge, xoay chữ), Borders | Có | C | MVP | HuyNV99 | `model/styles-and-formatting` · `model/merged-cells` | ✓ |
| Number format (tiền tệ, %, ngày, tùy biến) | Bộ thông dịch mã định dạng; mặc định ₫, ngày Việt | C + V | MVP | HuyNV99 | `localization/number-format-codes` | ✓ |
| Conditional Formatting, Format as Table, Cell Styles | Có; sửa ⚠ neo vùng khi chèn/xóa hàng | C + V | MVP | HuyNV99 | `model/conditional-formatting-and-validation` · `model/defined-names-and-tables` · `model/styles-and-formatting` | ✓ |
| Cells: Insert, Delete, Format (độ rộng, ẩn, đổi tên trang tính) | Có | C | MVP | HuyNV99 | `model/workbook-structure` · `engine/editing-operations` | ✓ |
| Editing: AutoSum, Fill, Clear, Sort & Filter, Find & Select | Có; tìm không dấu | C + V | MVP | HuyNV99 | `engine/editing-operations` · `localization/text-services` | ◐ |
| Analyze Data / Copilot; Gemini, Explore | Plug-in AI: tạo công thức từ câu tiếng Việt, giải thích công thức | M | MVP | HuyNV99 | `assist/formula-assistance` · `assist/provider-and-consent` | ◐ |

**◐ còn thiếu**: AutoSum nay đã là requirement riêng (change `small-fr-table-corrections`, đã
merge) — cập nhật TT sau. "Analyze Data" theo nghĩa đề xuất phân tích/biểu đồ chưa đặc tả —
`assist/` hiện chỉ có nháp công thức, giải thích, dọn dữ liệu, dịch.

## Insert

| Tính năng | VietCell | Mã | Đợt | PIC | Spec | TT |
|---|---|---|---|---|---|---|
| PivotTable, Recommended PivotTables | Có (4 vùng, nhóm ngày, show values as); giải thích calculated field | C + V | MVP | HuyNV99 | `analysis/pivot-tables` | ◐ |
| Table | Có | C | MVP | HuyNV99 | `model/defined-names-and-tables` | ✓ |
| Pictures, Shapes, Text box, WordArt, Icons | Có (trừ Icons, kho ảnh) | C | MVP | HuyNV99 | `model/visual-objects` · `model/rich-cell-content` | ✓ |
| Charts (cột, đường, tròn, kết hợp, phân tán…), PivotChart | 17 loại; trục thủ công, error bar: Beta; PivotChart: GA | C; M | MVP; Beta/GA | HuyNV99 | `model/chart-definition` · `render/chart-layout` · `render/drawing-primitives` | ◐ |
| Maps (bản đồ), 3D Map | Không: cần dữ liệu bản đồ | Không | — | HuyNV99 | `model/chart-definition` nêu là loại không hỗ trợ | — |
| Sparklines | Có | C | MVP | HuyNV99 | `render/sparklines` | ✓ |
| Slicer, Timeline | ~~Chưa có~~ **đã đặc tả** | M | ~~GA~~ **MVP/Beta** | HuyNV99 | `analysis/pivot-filter-surfaces` | ✓ |
| Link, Comment, Note | Có; @mention: Beta | C; M | MVP; Beta | HuyNV99 | `model/rich-cell-content` · `model/annotations` · `io/file-sharing` | ✓ |
| Header & Footer, Symbol, Equation | Có | C? | MVP | HuyNV99 | `io/print-layout` · `model/rich-cell-content` · `render/equation-layout` | ✓ |
| Checkbox, Dropdown | Có; dropdown tìm không dấu | C | MVP | HuyNV99 | `model/cell-controls` · `model/conditional-formatting-and-validation` | ✓ |
| Smart chips, Function | Function: có. Smart chips: GA | C; M | MVP; GA | HuyNV99 | `calc/function-help-and-discovery` | ◐ |

**◐ còn thiếu**: PivotChart nay đã có requirement riêng gắn pivot (change
`close-feature-matrix-quick-wins`, chờ review); Recommended PivotTables và Smart chips nay cũng đã
có requirement (change `close-feature-matrix-quick-wins-2`, chờ review) — cập nhật TT sau khi
merge. **Cập nhật matrix**: Slicer và Timeline đã có đủ 7 requirement — đổi "Chưa có / GA".

## Draw

| Tính năng | VietCell | Mã | Đợt | PIC | Spec | TT |
|---|---|---|---|---|---|---|
| Bút, ink | Không ưu tiên | — | GA | HuyNV99 | — | — |

## Page Layout

| Tính năng | VietCell | Mã | Đợt | PIC | Spec | TT |
|---|---|---|---|---|---|---|
| Themes, Margins, Orientation, Size, Print Area, Breaks, Background, Print Titles, Scale to Fit, Gridlines | Có | C | MVP | HuyNV99 | `io/print-layout` · `model/styles-and-formatting` · `ui/view-modes` | ◐ |

**◐ còn thiếu**: Background (ảnh nền trang tính) nay đã có requirement riêng (change
`close-feature-matrix-quick-wins-2`, chờ review) — cập nhật TT sau khi merge.

## Formulas

| Tính năng | VietCell | Mã | Đợt | PIC | Spec | TT |
|---|---|---|---|---|---|---|
| Insert Function, Function Library (505+), mảng động, LAMBDA, LET | Có; mô tả hàm tiếng Việt; sửa ⚠ lồng sâu làm sập app | C + V | MVP | HuyNV99 | `calc/function-registry` · `calc/function-coverage` · `calc/function-help-and-discovery` · `calc/dynamic-arrays` · `calc/evaluation` · `calc/formula-syntax` | ✓ |
| Hàm Việt Nam (Microsoft không có) | `VN.WORDS` đọc số thành chữ; `VN.NAME` tách họ, tên đệm, tên; `VN.LUNAR`/`VN.SOLAR` đổi dương lịch ↔ âm lịch. Tiền tố `VN.` đánh dấu hàm riêng của VietCell | M | MVP (`VN.WORDS`), Beta | HuyNV99 | `calc/vietnamese-functions` | ✓ |
| Name Manager, Define Name | Có | C | MVP | HuyNV99 | `model/defined-names-and-tables` | ✓ |
| Trace Precedents/Dependents, Show Formulas, Error Checking, Evaluate Formula, Watch Window | Có trong upstream | C | Beta | HuyNV99 | `ui/formula-auditing` | ✓ |
| Calculation Options (Auto/Manual, iterative) | Có | C | MVP | HuyNV99 | `calc/dependency-recalculation` | ✓ |

## Data

| Tính năng | VietCell | Mã | Đợt | PIC | Spec | TT |
|---|---|---|---|---|---|---|
| Get Data / Power Query, Queries & Connections, Refresh All | Không ở MVP: khối lượng rất lớn | Không | GA? | HuyNV99 | `analysis/pivot-tables` từ chối nguồn ngoài có báo | — |
| From Text/CSV | Như File › Import CSV | M | MVP | HuyNV99 | `io/delimited-text` | ✓ |
| Data Types (Stocks, Geography) | Không: cần dịch vụ dữ liệu | Không | — | HuyNV99 | `calc/function-coverage` nêu là cố ý vắng | — |
| Sort (nhiều cấp, theo màu, danh sách tùy chỉnh), Filter, Advanced Filter | Có; thứ tự chữ cái tiếng Việt; sắp theo tên người Việt | C + V | MVP | HuyNV99 | `engine/editing-operations` · `localization/text-services` · `calc/vietnamese-functions` | ◐ |
| Text to Columns, Flash Fill, Remove Duplicates | Có | C | MVP | HuyNV99 | `analysis/data-tools` | ✓ |
| Data cleanup: Trim whitespace, Cleanup suggestions, Column stats | Trim: có. Gợi ý làm sạch: AI ở Beta | C; M | MVP; Beta | HuyNV99 | `analysis/data-tools` · `assist/data-assistance` | ◐ |
| Data Validation | Có (số, ngày, độ dài, công thức, danh sách, 3 mức cảnh báo) | C | MVP | HuyNV99 | `model/conditional-formatting-and-validation` | ◐ |
| Consolidate, Relationships (Data Model) | Consolidate: theo danh mục. Data Model: Không | C?; Không | Beta; — | HuyNV99 | `analysis/data-tools` | ✓ / — |
| What-If: Goal Seek, Scenario Manager, Data Table; Solver; Data Analysis | Có trong upstream | C | Beta | HuyNV99 | `analysis/what-if` | ◐ |
| Forecast Sheet | Chưa có | M | GA | HuyNV99 | — | ✗ |
| Group / Ungroup / Subtotal (outline) | Có | C | MVP | HuyNV99 | `model/workbook-structure` · `analysis/data-tools` | ✓ |
| Protect sheets and ranges, Named ranges, Filter views, Named functions | Protect: có. Filter views: cần cộng tác | C; M | MVP; GA | HuyNV99 | `model/workbook-structure` · `model/range-permissions` · `model/defined-names-and-tables` · `ui/view-modes` | ◐ |

**◐ còn thiếu**: Data Analysis / Analysis ToolPak (cần quyết định thiết kế trước, xem bảng dưới).
Advanced Filter, Column stats, mức cảnh báo validation thứ ba và Named functions dạng Google nay
đều đã có requirement (change `small-fr-table-corrections` đã merge; `close-feature-matrix-quick-wins`
chờ review) — cập nhật TT sau khi merge. Forecast Sheet nay cũng đã có requirement (change
`close-feature-matrix-quick-wins-2`, chờ review) — không còn **✗**, cập nhật TT sau khi merge.
*Filter views đã có* ở `ui/view-modes` dưới dạng bộ lọc cá nhân lưu cục bộ — không cần cộng tác.

## Review

| Tính năng | VietCell | Mã | Đợt | PIC | Spec | TT |
|---|---|---|---|---|---|---|
| Spelling | Chính tả tiếng Việt trong ô | M | Beta | HuyNV99 | `localization/spell-check` | ✓ |
| Workbook Statistics, Accessibility | Theo danh mục | C? | GA | HuyNV99 | `ui/workbook-inspection` · `ui/accessibility` | ✓ |
| Translate | Plug-in AI | M | Beta | HuyNV99 | `assist/data-assistance` | ✓ |
| Comments, Notes | Có | C | MVP | HuyNV99 | `model/annotations` | ✓ |
| Protect Sheet, Protect Workbook, Allow Edit Ranges | Có | C? | MVP | HuyNV99 | `model/workbook-structure` · `model/range-permissions` | ✓ |

## View

| Tính năng | VietCell | Mã | Đợt | PIC | Spec | TT |
|---|---|---|---|---|---|---|
| Normal, Page Break Preview, Page Layout, Custom Views, Sheet View | Có | C | MVP | HuyNV99 | `ui/view-modes` | ✓ |
| Freeze Panes, Split, Zoom, Gridlines, Headings, Formula Bar, New Window | Có | C | MVP | HuyNV99 | `ui/grid-view` · `ui/view-modes` · `ui/application-shell` | ✓ |

## View / Developer · Automate

| Tính năng | VietCell | Mã | Đợt | PIC | Spec | TT |
|---|---|---|---|---|---|---|
| Macros, VBA | Macro ghi chuỗi lệnh, chạy lại, **không điều kiện/lặp**, một lần chạy = một undo, hỏi trước khi chạy từ nguồn ngoài. VBA giữ nguyên không chạy | M | Beta | HuyNV99 | `automation/scripts-and-recording` · `io/spreadsheet-package` | ✓ |
| Office Scripts, Power Automate | Macro chuỗi lệnh + cổng MCP + `--script` dòng lệnh | M | Beta | HuyNV99 | `automation/scripts-and-recording` · `automation/agent-interface` · `automation/command-line` | ✓ |
| Apps Script, AppSheet, Forms | Không ở MVP. Forms: không | Không | — | HuyNV99 | — | — |

**Đã quyết (2026-12-08)**: macro là **dữ liệu**, không có điều kiện và vòng lặp — `automation/scripts-and-recording`
cấm tường minh và có test chứng minh không có đường thoát ra thực thi code. Dòng matrix đã sửa theo.

## Khác · Góc phải

| Tính năng | VietCell | Mã | Đợt | PIC | Spec | TT |
|---|---|---|---|---|---|---|
| Python in Excel | Chế độ Python, tắt mặc định, sandbox không mạng | M | Beta | HuyNV99 | `calc/python-cells` · `platform/python-sandbox` | ✓ |
| Share, cùng sửa, khóa vùng | S0/S1: MVP; khóa trang tính và vùng (L2): Beta; cùng sửa (L3): GA | M | MVP–GA | HuyNV99 | `io/file-sharing` · `model/range-permissions` · `io/version-history` | ◐ |

**◐**: S0/S1 và L2 đã đặc tả. **L3 (cùng sửa thời gian thực) cố ý ngoài phạm vi** — `io/file-sharing`
nêu rõ "cùng sửa đồng thời không hỗ trợ" và từ chối gộp hai bản thay vì thử.

---

## Còn thiếu, theo mức công việc

**Cộng thêm được ngay — đã đóng**: AutoSum · time zone · nêu tên xls/xlsb/ods trong requirement
của `io/foreign-format-import` · Named functions dạng Google (change `small-fr-table-corrections`);
Advanced Filter · Column stats · PivotChart · mẫu/template · mức cảnh báo validation thứ 3 (change
`close-feature-matrix-quick-wins`, chờ review); Forecast Sheet · Ảnh nền trang tính
(`page.setBackground`) · Recommended PivotTables · Smart chips — cả bốn đều đã có code, UI (ribbon)
và (sau khi bổ sung 2 test còn thiếu cho Forecast Sheet và Smart chips) test, chỉ còn thiếu
requirement trong `openspec/` (change `close-feature-matrix-quick-wins-2`, chờ review).

**Cần quyết định thiết kế trước khi đặc tả**:

| Mục | Vướng |
|---|---|
| Analyze Data (đề xuất phân tích/biểu đồ, không phải Recommended PivotTables — mục đó nay đã đặc tả) | Heuristic xác định hay AI? Nếu AI thì vào `assist/` và phải hedge |
| Data Analysis (Analysis ToolPak) | ~19 công cụ, mỗi cái cần reference data riêng — cỡ gần một change |

---

## 18 capability không có dòng nào trên ribbon

`python tools/check-feature-matrix.py` báo 16 capability không được dòng nào trong bảng trỏ tới.
Đó **không phải thiếu sót**: ribbon chỉ liệt kê tính năng người dùng bấm được, còn đây là nền
đỡ bên dưới — không có nút nào tương ứng, nhưng mọi dòng ở trên đều đứng trên chúng.

| Capability | Vì sao không có trên ribbon |
|---|---|
| `platform/layering-and-build-constraints` | Ràng buộc build và phân lớp, kiểm bằng CI |
| `core/cell-addressing` | A1/R1C1, biên lưới — mọi tham chiếu đều dùng |
| `core/value-model` | Kiểu giá trị, tập lỗi, serial ngày — từ vựng chung |
| `model/cell-storage` | Kho ô COW thưa, snapshot cho undo |
| `engine/command-registry` | Mọi nút trên ribbon *là* một command trong registry này |
| `engine/session-and-history` | Undo, group, never-crash guard |
| `localization/translation-system` | Đường đi của mọi chuỗi hiển thị |
| `calc/reference-adjustment` | Sửa tham chiếu khi copy/chèn/xoá — không ai bấm, ai cũng dựa vào |
| `calc/formula-printing` | In công thức ra text theo dialect; formula bar và file writer cùng dùng |
| `io/file-detection-and-recovery` | Nhận diện định dạng, lưu nguyên tử, phục hồi sau sập |
| `ui/formula-entry` | Thanh công thức và editor trong ô |
| `ui/dialogs-and-panes` | Giao thức hộp thoại: command yêu cầu, giao diện thu input |
| `ui/theming` | Token màu, kiểm contrast |
| `ui/browser-build` | Bản WebAssembly và giới hạn được báo trung thực |
| `automation/filesystem-sandbox` | Chặn đường ra khỏi thư mục cho phép |
| `automation/control-channel` | Điều khiển app đang chạy, dùng để test và chụp ảnh |
| `platform/interface-toolkit` | Toolkit giao diện, font phủ tiếng Việt, giới hạn tầng |
| `platform/feature-reachability` | Luật: mọi command phải có đường đi từ giao diện, hoặc ghi rõ lý do không có |

Nói cách khác: 53 trong 71 capability phục vụ trực tiếp một dòng ribbon; 18 còn lại là lí do
53 dòng kia làm được việc.

Hai dòng cuối bảng là mới, thuộc change `runnable-shell-and-feature-reachability`. Dòng thứ hai
đáng chú ý vì nó là **luật về chính bảng này**: từ change đó trở đi, một command không có đường
đi từ giao diện thì chưa xong, và `cargo xtask reachability` chặn lại — nên bảng này không thể
tụt lại sau code một cách im lặng.
