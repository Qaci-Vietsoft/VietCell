## MODIFIED Requirements

### Requirement: Results report warnings and unsupported outcomes

A command result SHALL distinguish success, success with warnings, partial completion, refusal
because the operation is unsupported, and failure. Partial or unsupported outcomes SHALL be
reported in the interface and in command-line and automation results alike, and SHALL NOT be
presented as success.

#### Scenario: Import loses data

- **WHEN** a command completes but could not preserve part of its input
- **THEN** the result is success with warnings, each warning naming what was affected, and the
  interface shows them

#### Scenario: Unsupported feature is requested

- **WHEN** a command is asked for behaviour VietCell does not implement yet
- **THEN** the result is a refusal saying so, identically through the interface, the command line
  and the agent interface

#### Scenario: Warnings are translated

- **WHEN** a warning is displayed with the interface language set to Vietnamese
- **THEN** the warning text is Vietnamese while any cell reference or identifier it quotes is
  unchanged


#### Scenario: Gộp ô có dữ liệu báo các ô bị xoá giá trị

- **WHEN** A1 = `a`, B1 = `b`, A2 = `c`, vùng A1:B2 được chọn và lệnh gộp ô (`home.mergeCells`) chạy qua
  giao diện, dòng lệnh hoặc giao diện tác tử
- **THEN** A1:B2 thành một vùng gộp giữ `a` ở A1, kết quả là thành công kèm cảnh báo (không phải thành
  công trơn) mà nội dung cảnh báo nêu B1 và A2 và không nêu A1 hay B2
- **AND** một lần hoàn tác trả B1 = `b`, A2 = `c` và bỏ vùng gộp

#### Scenario: Gộp theo hàng và gộp căn giữa cũng báo ô bị xoá giá trị

- **WHEN** A1 = `x`, B1 = `y` rồi chạy gộp theo hàng (`home.mergeAcross`) cho A1:B1; và ở một sổ tính khác
  với cùng dữ liệu chạy gộp và căn giữa (`home.mergeCenter`) cho A1:B1
- **THEN** mỗi lệnh thành công kèm cảnh báo nêu B1

#### Scenario: Gộp ô không mất dữ liệu thì không cảnh báo mất dữ liệu

- **WHEN** chỉ A1 có giá trị (B1 chỉ được tô màu nền) và vùng A1:B1 được gộp
- **THEN** kết quả là thành công không có cảnh báo nào về ô bị xoá giá trị
