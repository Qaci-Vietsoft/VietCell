## ADDED Requirements

### Requirement: Thiết lập tính lặp là thiết lập của sổ và được áp dụng khi tính

Bật, tắt tính lặp, số lần lặp tối đa và sai số tối đa SHALL là thiết lập của sổ. Mỗi lần tính lại SHALL
dùng đúng thiết lập này. Thiết lập SHALL được lưu vào XLSX, đọc lại khi mở và hoàn tác được. Lệnh
đặt thiết lập SHALL NOT báo một giá trị mà nó không áp dụng.

#### Scenario: Bật tính lặp thì vòng tham chiếu hội tụ có giá trị

- **WHEN** trên một sổ mới, `formulas.calculationOptions iterative=true maxIterations=100
  maxChange=0.001` chạy, rồi A1 được nhập `=1+B1*0,5` và B1 được nhập `=A1`
- **THEN** A1 và B1 là số, không phải giá trị lỗi; |A1 − 2| < 0,01; kết quả các lệnh nhập không có
  cảnh báo tham chiếu vòng

#### Scenario: Vòng không hội tụ vẫn có giá trị số khi bật tính lặp

- **WHEN** tính lặp đang bật với tối đa 100 lần và C1 được nhập `=C1+1`
- **THEN** C1 là một số dương, không phải giá trị lỗi

#### Scenario: Tắt tính lặp thì vòng tham chiếu vẫn là lỗi

- **WHEN** tính lặp đã bật, rồi `formulas.calculationOptions iterative=false` chạy trên sổ có A1
  `=1+B1*0,5`, B1 `=A1`
- **THEN** A1 và B1 trở thành giá trị lỗi và có cảnh báo tham chiếu vòng nêu A1 hoặc B1

#### Scenario: Thiết lập tính lặp được lưu vào XLSX và đọc lại

- **WHEN** sổ đang bật tính lặp với tối đa 50 lần, sai số 0.01 và có vòng A1, B1 như trên được lưu
  thành XLSX rồi mở lại
- **THEN** phần tử `calcPr` trong `xl/workbook.xml` có `iterate="1"`, `iterateCount="50"` và
  `iterateDelta` bằng 0.01; sau khi mở lại, `formulas.calculationOptions` báo tính lặp đang bật, tối
  đa 50 lần, sai số 0.01, và A1 là số

#### Scenario: Mở XLSX có bật tính lặp từ ứng dụng khác

- **WHEN** một tệp XLSX có `<calcPr iterate="1" iterateCount="20" iterateDelta="0.0001"/>` và vòng
  A1 `=1+B1*0.5`, B1 `=A1` được mở
- **THEN** tính lặp đang bật với tối đa 20 lần, sai số 0.0001, và A1 là số

#### Scenario: Sổ tắt tính lặp không ghi iterate

- **WHEN** một sổ mới chưa bật tính lặp được lưu thành XLSX
- **THEN** `calcPr` không có `iterate="1"`

#### Scenario: Hoàn tác việc bật tính lặp

- **WHEN** tính lặp được bật trên sổ có vòng A1, B1 như trên, rồi hoàn tác một lần
- **THEN** tính lặp trở về tắt và A1, B1 lại là giá trị lỗi

#### Scenario: Giá trị thiết lập không hợp lệ bị từ chối

- **WHEN** `formulas.calculationOptions iterative=true maxIterations=0` hoặc `maxChange=-1` hoặc
  `iterative=maybe` chạy
- **THEN** lệnh thất bại và nêu tham số sai; thiết lập tính lặp của sổ không đổi; lệnh không báo
  "Bật"

#### Scenario: Gọi lệnh không tham số chỉ báo thiết lập, không đổi gì

- **WHEN** sổ đang tính thủ công và bật tính lặp với tối đa 50 lần, sai số 0.01, rồi
  `formulas.calculationOptions` chạy không kèm tham số nào
- **THEN** kết quả báo chế độ thủ công, tính lặp bật, tối đa 50 lần, sai số 0.01; thiết lập của sổ không
  đổi và lịch sử hoàn tác không thêm bước nào
