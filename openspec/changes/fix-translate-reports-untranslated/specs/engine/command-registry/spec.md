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

#### Scenario: Dịch sang ngôn ngữ chưa hỗ trợ bị từ chối

- **WHEN** lệnh `review.translate text="Doanh thu" from=vi to=xx destination=B1` chạy trên sổ đang mở
- **THEN** kết quả có trạng thái `unsupported`, không phải `done` hay `done-with-text`; B1 không đổi
  và lịch sử hoàn tác không thêm bước nào

#### Scenario: Văn bản không dịch được không được báo là thành công

- **WHEN** lệnh `review.translate text="Xin chào" from=vi to=en destination=B1` chạy, và VietCell không
  có bản dịch cho "Xin chào"
- **THEN** kết quả có trạng thái `unsupported` và nói văn bản chưa dịch được; kết quả không trả lại
  nguyên văn như bản dịch; B1 không đổi và lịch sử hoàn tác không thêm bước nào

#### Scenario: Vùng chỉ dịch được một phần báo phần còn lại

- **WHEN** A1 là `Doanh thu`, A2 là `Xin chào`, và lệnh
  `review.translate range=A1:A2 from=vi to=en destination=C1` chạy
- **THEN** kết quả có trạng thái `partial` và nêu A2 là ô chưa dịch được; C1 là `Revenue`; C2 vẫn trống,
  không bị chép nguyên văn `Xin chào`; một lần hoàn tác đưa C1 về trống

#### Scenario: Văn bản dịch được vẫn trả bản dịch

- **WHEN** lệnh `review.translate text="Doanh thu" from=vi to=en` chạy
- **THEN** kết quả có trạng thái `done-with-text` với văn bản `Revenue`
