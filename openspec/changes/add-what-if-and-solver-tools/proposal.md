# Proposal

## Why

Người dùng cần phân tích "nếu thì" (Goal Seek, Scenario Manager, Data Table), tối ưu bằng Solver, hợp nhất nhiều vùng và thống kê mô tả để ra quyết định ngay trong bảng tính. Thay đổi này hoàn thiện nhóm Data và tái sử dụng thiết kế/mã nguồn MIT từ GridCraft nhằm đẩy nhanh tiến độ.

App: VietCell. CEL-07.6 (WBS 2.8 Data: What-If — Goal Seek, Scenario Manager, Data Table; Solver; Data Analysis), CEL-07.5 (WBS 2.8 Data: Consolidate, Relationships). PIC: HuyNV99. Nhánh đề nghị: `add-what-if-and-solver-tools`.

> Lưu ý ánh xạ WBS: trong `docs/process/wbs.csv`, CEL-07.5 là "Consolidate, Relationships (Data Model)" và CEL-07.6 mới là What-If/Solver/Data Analysis. Thay đổi này theo đúng WBS.

## What Changes

- Bổ sung lệnh `whatif.goalSeek`, `whatif.dataTable`, `whatif.scenarioSave`, `whatif.scenarioApply`, `whatif.scenarioDelete` và `solver.run`, mỗi lệnh hoàn tác một bước và có bộ lỗi tiếng Việt.
- Bổ sung lệnh `analysis.describe` tạo bảng thống kê mô tả (số lượng, trung bình, độ lệch chuẩn, nhỏ nhất, lớn nhất) cho vùng số (Data Analysis).
- Bổ sung lệnh `data.consolidate` theo vị trí hoặc nhãn kèm tuỳ chọn tạo công thức liên kết (CEL-07.5), và lệnh `data.relationship` khai báo quan hệ khoá giữa hai Table để tra cứu (Relationships, mức cơ bản).
- Bổ sung hộp thoại trên giao diện với nhãn tiếng Việt; ghi nhận nguồn GridCraft vào `third_party/gridcraft/sources.json` và `ATTRIBUTION.md`.

## Capabilities

### New Capabilities

Không có.

### Modified Capabilities

- `analysis/what-if`: bổ sung lệnh người dùng cho Goal Seek, Scenario, Data Table, Solver và lỗi tiếng Việt.
- `analysis/data-tools`: bổ sung thống kê mô tả, consolidate có liên kết và quan hệ khoá giữa Table.

## Impact

`crates/model/`, `crates/engine/src/cmd/`, `crates/ui/`, `crates/i18n/locales/vi-VN.toml`, `ATTRIBUTION.md`, `third_party/gridcraft/sources.json`. Không thay đổi engine công thức lõi; Goal Seek/Solver dùng `vietcell-calc` để tính lại.

## Out of scope

- Data Model đầy đủ (Power Pivot, DAX, quan hệ nhiều-nhiều) và truy vấn đa bảng.
- Solver phi tuyến toàn cục, số nguyên hỗn hợp nâng cao ngoài phương pháp đã khai báo trong `analysis/what-if`.
- Forecast Sheet và các công cụ phân tích hồi quy/ANOVA khác ngoài thống kê mô tả.
- Không copy nhận diện thương hiệu hay dịch vụ cập nhật của GridCraft.
