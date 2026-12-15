## ADDED Requirements

### Requirement: Checkbox cells store and toggle boolean state through registered commands

Hệ thống SHALL hỗ trợ định dạng ô kiểu checkbox qua lệnh đã đăng ký (`insert.checkbox`) và chuyển đổi trạng thái đúng/sai qua lệnh đã đăng ký (`cell.toggleCheckbox`). Ô trống khi chuyển thành checkbox SHALL nhận giá trị `FALSE`; ô đang có công thức SHALL giữ nguyên công thức và chỉ đổi hiển thị checkbox. Mọi thao tác MUST hoàn tác được một bước và hoạt động đồng nhất qua GUI, CLI và MCP.

#### Scenario: Insert checkbox on empty and populated cells
- GIVEN một trang tính đang mở với ô B2 trống và ô B3 có giá trị `TRUE`
- WHEN người dùng thực hiện `insert.checkbox` cho vùng B2:B3
- THEN ô B2 có định dạng checkbox với giá trị `FALSE` và ô B3 giữ giá trị `TRUE`
- AND Ctrl+Z một lần khôi phục trạng thái trước khi chèn

#### Scenario: Toggle checkbox updates value and recalculates formulas
- GIVEN ô B2 là checkbox đang có giá trị `FALSE` và ô C2 có công thức `=IF(B2,"Đạt","Chưa đạt")`
- WHEN người dùng thực hiện `cell.toggleCheckbox` (hoặc nhấn `Space` / click vào ô checkbox B2)
- THEN giá trị B2 đổi thành `TRUE`, ô C2 tính lại ra `"Đạt"`
- AND Ctrl+Z một lần đưa B2 về `FALSE` và C2 về `"Chưa đạt"`

#### Scenario: Checkbox on formula cell refuses direct toggle overwrite
- GIVEN ô B2 là checkbox nhưng đang chứa công thức `=A2>0`
- WHEN người dùng gọi `cell.toggleCheckbox` tại B2
- THEN công thức tại B2 không bị ghi đè và lệnh báo không thể chuyển đổi ô công thức bằng tiếng Việt
