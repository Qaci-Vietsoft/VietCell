# Hướng dẫn sử dụng VietCell

VietCell là ứng dụng bảng tính chạy trên máy tính, giao diện tiếng Việt. App mở và lưu được tệp Excel
(XLSX). Hướng dẫn này dành cho người dùng cuối: giáo viên, kế toán, nhân viên văn phòng.
Bạn không cần biết lập trình.

> **Phạm vi:** VietCell đang ở giai đoạn hoàn thiện MVP. Hướng dẫn mô tả bản build từ nhánh
> `main` ngày 17/12/2026 và đã được đối chiếu với đợt kiểm thử lại ngày 21/12/2026. Mọi ảnh
> chụp lấy từ app thật trên Windows. Dữ liệu trong ảnh là tên giả. Tính năng còn lỗi được đánh
> dấu ⚠️ ngay tại chỗ và liệt kê ở mục [Hạn chế đã biết](#12-hạn-chế-đã-biết).
>
> **Quan trọng:** khi lưu XLSX, VietCell **chưa ghi** một số nội dung: ràng buộc dữ liệu, cố định
> khung, nhóm/phân cấp, bộ lọc, hình ảnh. Bảng, biểu đồ, PivotTable, bình luận chỉ VietCell đọc
> lại được; Excel không thấy. Hãy giữ một bản sao tệp gốc (xem [mục 9.1](#91-định-dạng-tệp)).

> 📄 **Bản PDF để gửi người dùng:** [HuongDanSuDung-VietCell.pdf](HuongDanSuDung-VietCell.pdf).
> Tạo lại sau khi sửa hướng dẫn: `python docs/huong-dan-su-dung/xuat-pdf.py`.

## Mục lục

1. [Cài đặt và mở VietCell](#1-cài-đặt-và-mở-vietcell)
2. [Làm quen với giao diện](#2-làm-quen-với-giao-diện)
3. [Bắt đầu nhanh: lập bảng điểm trong 10 bước](#3-bắt-đầu-nhanh-lập-bảng-điểm-trong-10-bước)
4. [Nhập dữ liệu theo kiểu Việt Nam](#4-nhập-dữ-liệu-theo-kiểu-việt-nam)
5. [Các thẻ trên thanh công cụ (ribbon)](#5-các-thẻ-trên-thanh-công-cụ-ribbon)
6. [Công thức và hàm](#6-công-thức-và-hàm)
7. [Hàm riêng cho người Việt](#7-hàm-riêng-cho-người-việt)
8. [Trợ lý AI viết công thức](#8-trợ-lý-ai-viết-công-thức)
9. [Mở, lưu, xuất tệp và khôi phục](#9-mở-lưu-xuất-tệp-và-khôi-phục)
10. [Phím tắt hay dùng](#10-phím-tắt-hay-dùng)
11. [Dùng VietCell bằng dòng lệnh](#11-dùng-vietcell-bằng-dòng-lệnh)
12. [Hạn chế đã biết](#12-hạn-chế-đã-biết)
13. [Hỏi đáp và xử lý sự cố](#13-hỏi-đáp-và-xử-lý-sự-cố)

---

## 1. Cài đặt và mở VietCell

### Dùng bản tải sẵn (Windows)

1. Tải tệp ZIP **VietCell for Windows x64** ở mục *Releases* của repo. Bạn cũng có thể lấy bản
   preview ở mục *Artifacts* của lần chạy CI.
2. Giải nén **toàn bộ** thư mục, không chạy trực tiếp trong tệp ZIP.
3. Mở `vietcell.exe`. App không cần cài đặt.
4. Để thử nhanh, chọn **Tệp → Mở tệp** rồi mở `Demo.xlsx` có sẵn trong thư mục.

Bạn cũng có thể mở một tệp ngay khi khởi động: `vietcell.exe "D:\Tai lieu\BangDiem.xlsx"`.

> Gói hiện chưa có chữ ký số. Windows SmartScreen có thể hỏi lại khi mở lần đầu. Hãy kiểm tra
> mã SHA-256 trong tệp `.sha256` đi kèm nếu bạn tải từ nguồn khác.

### Chạy từ mã nguồn (dành cho nhà phát triển)

```powershell
cargo run -p vietcell                 # mở giao diện
cargo run -p vietcell -- BangDiem.xlsx  # mở kèm một tệp
```

```mermaid
flowchart LR
    A[Tải ZIP từ Releases] --> B[Giải nén toàn bộ]
    B --> C[Mở vietcell.exe]
    C --> D{Có tệp sẵn?}
    D -- Có --> E[Tệp → Mở tệp]
    D -- Chưa --> F[Tệp → Tạo sổ tính / Tạo từ mẫu]
    E --> G[Nhập, tính toán, định dạng]
    F --> G
    G --> H[Ctrl+S lưu XLSX]
```

---

## 2. Làm quen với giao diện

![Màn hình chính của VietCell với bảng điểm và biểu đồ](images/man-hinh-chinh.png)

| Vùng | Vị trí | Dùng để |
|---|---|---|
| **Thanh tiêu đề** | Trên cùng | Tên tệp đang mở. Dấu `*` sau tên nghĩa là có thay đổi chưa lưu. |
| **Nút nhanh** | Góc trên bên phải | Lưu nhanh, Hoàn tác, Làm lại, Đóng tài liệu và các lệnh dùng nhiều. |
| **Các thẻ (tab)** | Hàng thứ hai | Tệp, Trang chủ, Chèn, Vẽ, Bố cục trang, Công thức, Dữ liệu, Kiểm tra, Hiển thị, Tự động hoá, Thiết kế bảng. |
| **Ribbon** | Dưới các thẻ | Các nút lệnh của thẻ đang chọn, xếp theo nhóm. Nút `>` ở mép phải cuộn tới các nhóm bị khuất. Nút `^` hoặc **Ctrl+F1** thu gọn ribbon. |
| **Hộp địa chỉ** | Trái thanh công thức | Địa chỉ ô đang chọn, ví dụ `A1`. |
| **Nút `fx`** | Thanh công thức | Mở hộp thoại **Chèn hàm**. |
| **Nút ✦ (AI)** | Thanh công thức | Mô tả bằng lời để trợ lý AI viết công thức (xem [mục 8](#8-trợ-lý-ai-viết-công-thức)). |
| **Thanh công thức** | Giữa | Xem và sửa nội dung hoặc công thức của ô. |
| **Lưới ô** | Giữa màn hình | Nơi nhập dữ liệu. Hàng và cột của ô đang chọn được tô xanh. |
| **Thao tác trang tính** | Góc dưới bên trái | Thêm, đổi tên, sao chép, di chuyển, ẩn/hiện, xóa và tô màu trang tính. |
| **Thẻ trang tính** | Đáy màn hình | Bấm để chuyển trang, ví dụ `Lớp 10A1`. |
| **Thanh trạng thái** | Dưới cùng | Kết quả lệnh vừa chạy và các cảnh báo, ví dụ khi mở tệp XLSX. |

---

## 3. Bắt đầu nhanh: lập bảng điểm trong 10 bước

Làm theo các bước dưới đây để có đúng bảng như ảnh ở [mục 2](#2-làm-quen-với-giao-diện).

1. **Tệp → Tạo sổ tính** (hoặc **Ctrl+N**).
2. Bấm **Thao tác trang tính → Đổi tên trang tính**, đặt tên `Lớp 10A1`.
3. Nhập tiêu đề vào hàng 1: `STT`, `Họ và tên`, `Toán`, `Ngữ văn`, `Tiếng Anh`, `Điểm TB`, `Xếp loại`.
4. Nhập điểm theo kiểu Việt Nam, dùng **dấu phẩy** cho phần thập phân: `8,5`, `9,25`.
5. Ở ô `F2`, gõ công thức điểm trung bình rồi nhấn **Enter**:
   ```
   =ROUND(AVERAGE(C2:E2);2)
   ```
6. Ở ô `G2`, gõ công thức xếp loại:
   ```
   =IF(F2>=8;"Giỏi";IF(F2>=6,5;"Khá";IF(F2>=5;"Trung bình";"Yếu")))
   ```
7. Chọn vùng `F2:G7` (bấm `F2`, giữ **Shift** rồi bấm `G7`) và nhấn **Ctrl+D** (điền xuống).
   Công thức tự đổi tham chiếu theo từng hàng.
8. Chọn hàng tiêu đề `A1:G1`. Ở thẻ **Trang chủ**, bấm **B** (đậm), chọn **màu nền** xanh,
   **màu chữ** trắng, rồi **căn giữa**.
9. Chọn vùng điểm `C2:F7`. Ở nhóm **Số**, bấm **Tùy chỉnh** và nhập mã `0.00` để hiện hai chữ số
   thập phân (`8,50`).
10. Chọn `B1:E7`, vào **Chèn → Biểu đồ** và chọn biểu đồ cột. Cuối cùng nhấn **Ctrl+S**, chọn nơi
    lưu và đặt tên `BangDiem.xlsx`.

> ⚠️ Biểu đồ được lưu theo cách riêng của VietCell: mở lại bằng VietCell thì vẫn thấy, nhưng mở
> bằng Excel thì không thấy biểu đồ.

> **Mẹo:** Muốn có sẵn khung bảng điểm hoặc danh sách lớp, chọn **Tệp → Tạo từ mẫu** rồi chọn
> **Bảng điểm** hoặc **Danh sách lớp**.

---

## 4. Nhập dữ liệu theo kiểu Việt Nam

Mặc định VietCell dùng quy ước Việt Nam (`vi-VN`).

| Bạn muốn | Gõ | VietCell hiểu là |
|---|---|---|
| Số thập phân | `8,75` | tám phẩy bảy lăm |
| Số có phân cách hàng nghìn | `1.250.000` | một triệu hai trăm năm mươi nghìn |
| Ngày | `21/12/2026` | ngày 21 tháng 12 năm 2026 (dd/mm/yyyy) |
| Ngày hôm nay | **Ctrl+;** | ngày hiện tại (nếu ô hiện `#####`, kéo rộng cột) |
| Phân tách đối số trong công thức | `=SUM(A1:A3;1,5)` | dấu **chấm phẩy** `;` thay cho dấu phẩy |
| Giữ số 0 ở đầu (mã HS, số điện thoại) | Chọn cột, **Trang chủ → Tùy chỉnh**, nhập mã `@` (văn bản), rồi gõ `00123` | văn bản `00123`, không bị mất số 0 |
| Xuống dòng trong một ô | **Alt+Enter** khi đang sửa | hai dòng trong cùng một ô |

> ⚠️ **Hãy giữ kiểu Việt Nam.** **Tệp → Thiết lập sổ tính** có lựa chọn kiểu Mỹ, nhưng ở bản
> hiện tại app vẫn đọc số bạn gõ theo kiểu Việt Nam, nên gõ `8.5` vẫn thành chữ.
>
> Một số chỗ app chưa hiểu kiểu Việt Nam:
> - Hàm `VALUE("8,5")` và ngày dạng chữ `"17/02/2026"` trong công thức báo `#VALUE!`. Hãy gõ số và
>   ngày trực tiếp vào ô thay vì để trong dấu ngoặc kép.
> - Ô chỉ có giờ, ví dụ `12:30`, đang hiển thị trống. Hãy nhập kèm ngày: `21/12/2026 12:30`.
> - Bản sao chép tiếng Việt từ một số nguồn có thể dùng dạng dấu tổ hợp. Hai chữ nhìn giống nhau
>   có thể bị coi là khác nhau khi so sánh, tìm kiếm.

Nhập tiếng Việt có dấu bằng bộ gõ quen thuộc (Unikey, EVKey, bộ gõ của Windows). Font mặc định
**Be Vietnam Pro** hiển thị đầy đủ chữ Việt.

---

## 5. Các thẻ trên thanh công cụ (ribbon)

Nút có màu xám là lệnh chưa dùng được trong tình huống hiện tại, ví dụ khi chưa chọn đúng vùng.

### 5.1. Tệp

![Thẻ Tệp](images/ribbon-tep.png)

| Nút | Việc làm |
|---|---|
| **Tạo sổ tính** | Tạo sổ tính trống (Ctrl+N). |
| **Tạo từ mẫu** | Tạo từ mẫu *Bảng điểm* hoặc *Danh sách lớp*. |
| **Mở tệp** | Mở XLSX, XLS, XLSB, ODS, CSV, TSV (Ctrl+O). |
| **Lưu tệp** / **Lưu sổ tính thành** | Lưu (Ctrl+S) hoặc lưu thành tệp mới (Ctrl+Shift+S). |
| **Thiết lập sổ tính** | Đổi kiểu số và ngày (Việt Nam / Mỹ). ⚠️ Kiểu Mỹ chưa dùng được (xem [mục 4](#4-nhập-dữ-liệu-theo-kiểu-việt-nam)). |
| **Định dạng file được hỗ trợ** | Xem định dạng nào mở được, lưu được và xuất được. |
| **Xem trước bản in** / **Danh sách máy in hệ thống** / **In** | In trang tính. |
| **Xuất PDF**, **Xuất CSV hoặc TSV**, **Xuất trang tính sang ODS** | Xuất ra định dạng khác. |
| **Ghi bản khôi phục** / **Khôi phục công việc chưa lưu** | Lưu và khôi phục bản sao phòng sự cố (xem [mục 9.3](#93-khôi-phục-khi-app-bị-tắt-đột-ngột)). |
| **Cài đặt sổ tính** | Thiết lập chung của sổ tính. |
| **Lưu phiên bản** / **Lịch sử phiên bản** | Lưu một mốc và quay lại mốc cũ trong cùng phiên làm việc (xem [mục 9.4](#94-phiên-bản)). |
| **Chia sẻ**, **Khoá vùng** | Chia sẻ sổ tính và khoá một vùng khi làm chung. |
| **Kết nối trợ lý AI** | Nhập API key để bật trợ lý AI. |

### 5.2. Trang chủ

![Thẻ Trang chủ](images/ribbon-trang-chu.png)

| Nhóm | Lệnh chính |
|---|---|
| **Bộ nhớ tạm** | Dán, Dán đặc biệt (Ctrl+Alt+V), Cắt, Sao chép, Chép định dạng. |
| **Phông chữ** | Font, cỡ chữ, tăng/giảm cỡ, Đậm, Nghiêng, Gạch chân, Gạch ngang, Viền, Màu nền, Màu chữ. |
| **Căn chỉnh** | Căn trên/giữa/dưới, trái/giữa/phải, Xuống dòng, Gộp ô, Xoay chữ, Tăng/Giảm thụt lề, Thu nhỏ vừa ô. |
| **Số** | Định dạng số, Tiền tệ, Phần trăm, Tăng/giảm chữ số thập phân, **Tùy chỉnh** (mã định dạng riêng). |
| **Kiểu định dạng** | Định dạng có điều kiện, Định dạng bảng, Kiểu ô. |
| **Ô và trang tính** | Chèn/Xoá hàng, cột; định dạng chiều cao hàng, độ rộng cột; ẩn/hiện; thêm, sao chép, xóa, đổi tên trang. |
| **Chỉnh sửa** | Tính tổng (Alt+=), Điền xuống, Điền sang phải, Điền chuỗi, Xoá định dạng, Xoá, Sắp xếp, Tìm kiếm, Thay thế, Đi tới. |

> ⚠️ **Thay thế** hiện mặc định **bỏ qua dấu**: thay `Ma` bằng `Bo` sẽ đổi cả `Má`, `Mà`. Hãy bỏ chọn
> **Bỏ qua dấu tiếng Việt** trước khi thay, rồi kiểm tra lại kết quả (có thể **Ctrl+Z**).
>
> ⚠️ **Gộp ô** chỉ giữ nội dung ô trên cùng bên trái và xoá các ô còn lại mà không hỏi.

**Ví dụ định dạng tùy chỉnh:** chọn ô điểm, bấm **Tùy chỉnh**, nhập `0.00" điểm"`. Ô `8,75`
sẽ hiện thành `8,75 điểm`, giá trị vẫn là số để tính toán.

### 5.3. Chèn

![Thẻ Chèn](images/ribbon-chen.png)

| Nhóm | Lệnh chính |
|---|---|
| **Bảng** | Bảng tổng hợp (PivotTable), Đề xuất PivotTable, Bảng dữ liệu (Ctrl+T), Làm mới/Cập nhật/Xoá PivotTable, Biểu đồ Pivot. |
| **Minh họa** | Hình ảnh, Hình vẽ (chữ nhật, oval, mũi tên, ngôi sao...), Biểu tượng, Smart Chip, Cập nhật/Xoá đối tượng. Bấm vào đối tượng để chọn, kéo để di chuyển, kéo góc để đổi cỡ. |
| **Biểu đồ** | Biểu đồ cột, đường, tròn, phân tán, vùng; Sparkline (biểu đồ nhỏ trong ô); Cập nhật/Xoá biểu đồ. ⚠️ Biểu đồ, hình, sparkline chưa tự dời theo khi chèn hoặc xoá hàng, cột. |
| **Điều khiển** | Ô chọn (checkbox; nhấn **Space** để đánh dấu), Danh sách xác thực (danh sách thả xuống). |
| **Văn bản** | Hộp văn bản, WordArt, Đầu trang & chân trang, Phương trình. |
| **Liên kết và ghi chú** | Liên kết (Ctrl+K), Sửa ghi chú, Bình luận, Chèn ký hiệu (², °, ±...). |

### 5.4. Vẽ

![Thẻ Vẽ](images/ribbon-ve.png)

**Bút vẽ** cho phép vẽ tự do lên trang tính. **Hình vẽ** chèn các hình có sẵn.

### 5.5. Bố cục trang

![Thẻ Bố cục trang](images/ribbon-bo-cuc-trang.png)

Chủ đề màu; Lề giấy (Thường, Rộng, Hẹp); Hướng giấy (Dọc, Ngang); Kích thước giấy; Vùng in;
Ngắt trang; Tiêu đề in (lặp lại hàng tiêu đề ở mỗi trang); Thiết lập trang; Ảnh nền; bật/tắt
Đường lưới và Tiêu đề hàng cột.

### 5.6. Công thức

![Thẻ Công thức](images/ribbon-cong-thuc.png)

| Nhóm | Lệnh chính |
|---|---|
| **Hàm** | Chèn hàm (thư viện có tìm kiếm), Tính tổng, **Hàm Việt Nam** (⚠️ danh sách này còn ghi tên cũ như `DOCSO`; hãy gõ tên `VN.` ở [mục 7](#7-hàm-riêng-cho-người-việt)). |
| **Tên vùng** | Quản lý tên, Đặt tên vùng, Xóa tên vùng, Danh sách tên vùng, Định nghĩa LAMBDA, Tính từng bước LET. ⚠️ Nút **Định nghĩa LAMBDA** đang lỗi với hàm có tham số; hãy dùng **Đặt tên vùng** như [mục 6.3](#63-đặt-tên-vùng-và-lambda). |
| **Kiểm tra công thức** | Dò ô tiền lệ / phụ thuộc (vẽ mũi tên trên lưới), Dò lỗi, Xoá mũi tên, Chọn ô tiền lệ / phụ thuộc, Hiện công thức (Ctrl+`), Kiểm tra lỗi, Tính từng bước công thức, Cửa sổ theo dõi. |
| **Tính toán** | Tùy chọn tính toán (Tự động, Thủ công, Lặp), Tính toán trang tính. ⚠️ Chế độ **Lặp** chưa hoạt động: vòng tham chiếu vẫn báo lỗi. |

### 5.7. Dữ liệu

![Thẻ Dữ liệu](images/ribbon-du-lieu.png)

| Nhóm | Lệnh chính |
|---|---|
| **Lấy dữ liệu** | Nhập CSV. Hỗ trợ bảng mã UTF-8, UTF-16, Windows-1258, **TCVN3** và **VNI**, có xem trước. |
| **Sắp xếp & Lọc** | Sắp xếp, Lọc (Ctrl+Shift+L), Xoá, Áp dụng lại, Nâng cao, Lọc theo, Chế độ lọc riêng. |
| **Công cụ dữ liệu** | Tách văn bản thành cột, Điền nhanh, Xoá trùng lặp, Xoá khoảng trắng thừa, Thống kê cột, Ràng buộc dữ liệu, Gợi ý làm sạch dữ liệu, Hợp nhất dữ liệu, Tạo quan hệ. |
| **Dự báo** | Dò tìm mục tiêu, Trang dự báo, Thống kê mô tả. |
| **Phân tích giả định** | Bảng dữ liệu, Lưu / Áp dụng / Xoá kịch bản, Bộ giải. |
| **Phân cấp** | Nhóm, Bỏ nhóm, Tổng phụ, Ẩn/Hiện chi tiết, chọn cấp hiển thị. |

> ⚠️ Lưu ý với các công cụ phân tích ở bản hiện tại:
> - **Thống kê mô tả** ghi đè lên ô đã có dữ liệu mà không hỏi. Hãy chọn vùng kết quả còn trống.
> - **Hợp nhất dữ liệu** theo nhãn cột trái có thể bỏ sót dòng. Hãy đối chiếu tổng sau khi hợp nhất.
> - **Bảng dữ liệu** (what-if) chỉ ghi kết quả một lần, không tự tính lại khi đổi số liệu.
> - **Kịch bản** đã lưu có thể ghi vào sai ô nếu sau đó bạn chèn hoặc xoá hàng.
> - **Tổng phụ** trên danh sách rất dài (hàng chục nghìn dòng) có thể chạy nhiều phút.
> - **Ràng buộc dữ liệu** không chặn được giá trị sai khi dán hoặc điền (Ctrl+D).

### 5.8. Kiểm tra

![Thẻ Kiểm tra](images/ribbon-kiem-tra.png)

| Nhóm | Lệnh chính |
|---|---|
| **Kiểm tra** | Chính tả, Thêm vào từ điển, Sửa chính tả, Thống kê sổ tính. ⚠️ Từ điển còn thiếu: Chính tả có thể báo sai cả từ đúng như `nay`, `trời`, `đẹp` hoặc tên `Minh`; dùng **Thêm vào từ điển** cho các từ này. |
| **Hỗ trợ tiếp cận** | Kiểm tra khả năng tiếp cận. |
| **Ngôn ngữ** | Dịch. ⚠️ Chưa có dịch vụ dịch: lệnh trả lại nguyên văn. |
| **Ghi chú / Bình luận** | Bình luận, Sửa ghi chú, Bình luận trước/tiếp theo, Trả lời, Đánh dấu đã xử lý, Xoá, Hiện bình luận, Chuyển ghi chú thành bình luận. |
| **Bảo vệ** | Bảo vệ trang, Bỏ bảo vệ trang tính, Bảo vệ sổ tính, Cho phép sửa vùng, Khoá ô. |

> Trang được bảo vệ từ chối mọi thao tác sửa ô bị khoá: gõ, dán, thay thế, điền, xoá, cắt, sắp
> xếp, gộp ô, định dạng, liên kết, ghi chú, ràng buộc dữ liệu, định dạng có điều kiện, tạo bảng.
> Lệnh nào chạm vào ô khoá thì không làm gì cả. Riêng **Dán** vẫn ghi vào các ô không khoá và báo
> ô khoá nào bị bỏ qua. Bảo vệ sổ tính có mật khẩu chỉ tắt được khi nhập đúng mật khẩu.
>
> ⚠️ Bảo vệ chỉ để tránh sửa nhầm, **không phải tính năng bảo mật**. Bảo vệ sổ tính chưa được ghi
> vào tệp: mở lại tệp phải bật lại.

### 5.9. Hiển thị

![Thẻ Hiển thị](images/ribbon-hien-thi.png)

Chế độ xem (Bình thường, Xem trước ngắt trang, Bố cục trang); bật/tắt Đường lưới và Tiêu đề hàng
cột; Thu phóng và 100%; **Cố định vùng**, Cố định hàng đầu, Cố định cột đầu, Bỏ cố định khung,
Chia khung; Chế độ xem trang tính và Chế độ xem tùy chỉnh; Sắp thứ tự trang, Ẩn hoặc hiện trang,
Màu thẻ trang.

> **Mẹo:** Với danh sách dài, chọn **Cố định hàng đầu** để hàng tiêu đề luôn hiện khi cuộn.
> ⚠️ Cố định khung, chia khung và mức thu phóng chưa được lưu vào XLSX; mở lại tệp phải đặt lại.

### 5.10. Tự động hoá

![Thẻ Tự động hoá](images/ribbon-tu-dong-hoa.png)

- **Ghi thao tác** và **Phát lại**: ghi lại một chuỗi thao tác rồi lặp lại trên vùng khác.
- **Kịch bản lệnh**: mở cửa sổ soạn kịch bản gồm các lệnh VietCell, mỗi lệnh một dòng, rồi chạy (xem [mục 11](#11-dùng-vietcell-bằng-dòng-lệnh)).

### 5.11. Thiết kế bảng

Dùng khi ô đang chọn nằm trong một bảng (tạo bằng **Ctrl+T** hoặc **Chèn → Bảng dữ liệu**). Thẻ
này cho phép đổi tên bảng, đổi kiểu bảng, bật hàng tiêu đề, hàng tổng, hàng hoặc cột xen màu
và chuyển bảng về vùng thường. Slicer và Timeline **chưa hỗ trợ**.

> ⚠️ Gõ vào hàng ngay dưới bảng chưa tự mở rộng bảng; hãy dùng **Đổi kích thước bảng**.
> Xoá hết các hàng dữ liệu của bảng làm công thức tham chiếu tới bảng báo `#REF!`.

---

## 6. Công thức và hàm

### 6.1. Nhập công thức

- Công thức bắt đầu bằng dấu `=`, ví dụ `=SUM(C2:C7)`.
- Với kiểu Việt Nam: dùng `;` để phân tách đối số và `,` cho số thập phân: `=ROUND(F2;1)`,
  `=SUM(A1:A2;1,5)`.
- Khi đang sửa công thức, nhấn **F4** để đổi kiểu tham chiếu tại con trỏ: `A1` → `$A$1` →
  `A$1` → `$A1`.
- Khi sao chép hoặc điền công thức, tham chiếu tương đối tự điều chỉnh. Tham chiếu có `$` giữ nguyên.
- Bấm **fx** trên thanh công thức hoặc **Công thức → Chèn hàm** để tìm hàm theo tên. Thư viện
  có hơn 500 tên hàm như SUM, IF, IFERROR, VLOOKUP, XLOOKUP, LET, LAMBDA, PMT, SEQUENCE.

### 6.2. Mảng động

Một số hàm trả về nhiều giá trị, ví dụ `=SEQUENCE(3)` trả về 1, 2, 3 vào ba ô bên dưới. Nếu các ô
đó đã có dữ liệu, ô công thức báo lỗi tràn (spill) thay vì ghi đè lên dữ liệu của bạn.

### 6.3. Đặt tên vùng và LAMBDA

1. Chọn vùng, ví dụ `D2:E2`.
2. **Công thức → Đặt tên vùng**, đặt tên `DiemToan`.
3. Dùng tên trong công thức: `=SUM(DiemToan;1,5)`.

Bạn cũng tự tạo được hàm riêng: đặt tên `NhanDoi` với định nghĩa `=LAMBDA(x;x*2)`, rồi dùng
`=NhanDoi(G2)`.

> ⚠️ Tên vùng **chưa tự cập nhật** khi chèn hoặc xoá hàng, cột: ví dụ `DiemToan` vẫn trỏ vào
> vùng cũ, nên tổng có thể sai. Sau khi chèn/xoá hàng, hãy kiểm tra lại ở **Quản lý tên**. Tên
> vùng tạo trên một trang cũng nên dùng kèm tên trang (`'Lớp 10A1'!DiemToan`) khi gọi từ trang khác.

### 6.4. Tính tự động và thủ công

- Mặc định, kết quả tự cập nhật khi bạn sửa dữ liệu.
- Với sổ tính lớn, chọn **Công thức → Tùy chọn tính toán → Thủ công**. Khi đó kết quả cũ được
  giữ và app báo kết quả chưa cập nhật. Nhấn **F9** để tính lại toàn bộ sổ.
  ⚠️ Ở chế độ này, công thức mới gõ hiện ô trống đến khi nhấn F9, và nút **Tính toán trang
  tính** có thể bỏ sót ô phụ thuộc gián tiếp. Hãy dùng **F9**.
- Khi mở tệp XLSX từ ứng dụng khác, công thức hiện kết quả đã lưu trong tệp. Nhấn **F9** để tính
  lại bằng VietCell.
- ⚠️ `NOW()` và `TODAY()` hiện tính theo giờ quốc tế (UTC), chậm 7 giờ so với giờ Việt Nam. Từ
  0 giờ đến 7 giờ sáng, `TODAY()` còn cho ngày hôm qua. Dùng **Ctrl+;** để nhập ngày hôm nay
  dưới dạng giá trị cố định.

---

## 7. Hàm riêng cho người Việt

Các hàm có tiền tố `VN.` chỉ có trong VietCell. Gõ trực tiếp vào ô, ví dụ `=VN.WORDS(A1)`.

> ⚠️ Danh sách **Công thức → Hàm Việt Nam** hiện còn ghi tên cũ (`DOCSO`, `TACHTEN`…). Các tên đó
> báo `#NAME?`. Hãy dùng tên `VN.` trong bảng dưới.

| Hàm | Ví dụ | Kết quả |
|---|---|---|
| `VN.WORDS` — đọc số thành chữ (dòng "Bằng chữ" trên hóa đơn) | `=VN.WORDS(1250000)` | `Một triệu hai trăm năm mươi nghìn` |
| `VN.NAME` — tách họ, đệm, tên | `=VN.NAME("Nguyễn Văn An")` | `An` (tên). `=VN.NAME("Nguyễn Văn An";"họ")` cho `Nguyễn`; dùng `"đệm"` để lấy tên đệm. |
| `VN.LUNAR` — đổi dương lịch sang âm lịch | `=VN.LUNAR(DATE(2026;2;17))` | `1/1/2026` (mùng 1 Tết) |
| `VN.SOLAR` — đổi âm lịch sang dương lịch | `=VN.SOLAR(1;1;2026)` | ngày 17/02/2026 (nếu ô hiện số `46070`, hãy định dạng ô kiểu ngày `dd/mm/yyyy`) |

Đầy đủ cú pháp: `VN.WORDS(số; [tiền tệ]; [câu kết]; [chữ thường])`, `VN.NAME(họ_tên; [phần])`,
`VN.LUNAR(ngày; [phần])`, `VN.SOLAR(ngày; tháng; năm; [nhuận])`. Âm lịch tính theo giờ Việt Nam
(UTC+7) và hợp lệ cho các năm 1900–2199. Chi tiết quy tắc đọc số xem
[docs/vietnamese-functions.md](../vietnamese-functions.md).

> **Lưu ý:** Mở tệp trong Excel hoặc ứng dụng khác thì các ô dùng hàm `VN.` chỉ hiện kết quả
> VietCell đã tính lần cuối. Các ô đó không tự tính lại.

---

## 8. Trợ lý AI viết công thức

Trợ lý AI viết công thức từ mô tả bằng lời, ví dụ *"tính điểm trung bình của Toán, Văn, Anh"*.

**Kết nối lần đầu**

1. Chọn **Tệp → Kết nối trợ lý AI**, hoặc bấm nút **✦** trên thanh công thức.
2. Chọn nhà cung cấp, bấm **Lấy API key** nếu chưa có khóa, rồi dán khóa vào ô **Dán API key của bạn**.
3. Bấm **Kết nối**. App kiểm tra khóa trước. Khi hợp lệ, bạn thấy thông báo *"Đã kết nối. Trợ lý AI hiện đã được bật."*

**Dùng trợ lý**

- Bấm **✦**, gõ mô tả rồi gửi. Bạn cũng có thể gõ `=` kèm mô tả trong ô rồi nhấn **Tab**.
  Khi bạn ngừng gõ, trợ lý có thể tự gợi ý.
- Trước khi gửi, app hỏi *"Gửi tới trợ lý AI?"* và nói rõ nội dung sẽ gửi đi: mô tả của bạn,
  tiêu đề cột lân cận, tên hàm, tên vùng và tên bảng. **Không giá trị ô nào được gửi**, và không
  có gì được gửi cho đến khi bạn xác nhận.
- Công thức AI viết là **bản nháp**. Hãy kiểm tra rồi chọn chấp nhận hoặc **Từ chối**.

> Trợ lý cần Internet và API key của riêng bạn. Không dùng trợ lý với dữ liệu mà đơn vị bạn
> cấm gửi ra ngoài.

---

## 9. Mở, lưu, xuất tệp và khôi phục

### 9.1. Định dạng tệp

| Định dạng | Mở | Lưu | Ghi chú |
|---|:-:|:-:|---|
| **XLSX** (Excel) | ✔ | ✔ | Định dạng lưu chính. Lưu tệp không sửa gì thì giữ nguyên tệp gốc. ⚠️ Xem phần "Nội dung chưa lưu được" bên dưới. |
| XLS, XLSB (Excel cũ / nhị phân) | ✔ | — | Mở được, lưu lại thành XLSX. App báo phần nội dung không chuyển được. |
| ODS (LibreOffice) | ✔ | Xuất | Xuất trang đang mở, chỉ giữ giá trị (không giữ công thức, định dạng). |
| CSV, TSV | ✔ | Xuất | Có xem trước, chọn bảng mã, dấu phân cột, cột văn bản. |
| PDF | — | Xuất | **Tệp → Xuất PDF**. |

Khi mở tệp từ ứng dụng khác, thanh trạng thái có thể báo **"Đã hoàn tất, có cảnh báo"** và
liệt kê phần chưa nhập được. Hãy giữ lại tệp gốc nếu cần bảo toàn toàn bộ nội dung. Khi lưu
một tệp đã chỉnh sửa có nguồn gốc từ định dạng khác, app hỏi bạn xác nhận chuyển đổi. Ở bản
hiện tại, cảnh báo và câu hỏi này xuất hiện cả với tệp XLSX do chính VietCell lưu.

**⚠️ Nội dung chưa lưu được vào XLSX ở bản hiện tại**

| Nội dung | Khi lưu XLSX rồi mở lại |
|---|---|
| Bộ lọc tự động | Mất, không cảnh báo |
| Hình ảnh, ảnh nền trang | Mất |
| Bảo vệ sổ tính, kiểu ô tự đặt | Mất |
| Bảng, biểu đồ, PivotTable, sparkline, bình luận | VietCell mở lại được; **Excel không thấy** |

Ràng buộc dữ liệu, cố định/chia khung, thu phóng, ẩn/hiện đường lưới và tiêu đề hàng cột,
nhóm phân cấp (kể cả trạng thái thu gọn) **được lưu** vào XLSX. Một số trường hợp định dạng XLSX
không chứa được thì app **báo khi lưu**, kèm tên trang và vùng: mục danh sách có dấu phẩy hoặc
danh sách dài hơn 255 ký tự (ràng buộc đó không được lưu), tiêu đề thông báo dài hơn 32 ký tự
hoặc nội dung dài hơn 255 ký tự (bị cắt ngắn), các nhóm liền kề hoặc chồng một phần lên nhau (bị
gộp), các nhóm lồng nhau dùng chung một hàng tổng (chỉ giữ một trạng thái thu gọn), nhóm lồng sâu
hơn 7 cấp (lưu ở cấp 7). Khung chia được lưu như khung cố định.

Ngoài ra, sổ tính có dữ liệu ở rất xa nhau (ví dụ ô `A1` và một ô ở hàng 100 000 trở đi) hiện
**không lưu được**: app báo lỗi và không ghi tệp. Hãy dồn dữ liệu lại gần nhau.

### 9.2. Sao chép và dán

- Ctrl+C / Ctrl+X / Ctrl+V với một vùng chữ nhật, giữa các trang và các sổ tính.
- Dán từ Excel hoặc trang web (dạng bảng tab) giữ được dòng trống và số 0 đầu.
- **Dán đặc biệt** (Ctrl+Alt+V) chọn dán Tất cả, Giá trị, Công thức, Định dạng, Định dạng số,
  Độ rộng cột hoặc Dán liên kết; có thể kèm phép tính Cộng, Trừ, Nhân, Chia vào ô đích.
- ⚠️ **Cắt rồi dán** (Ctrl+X, Ctrl+V) chưa cập nhật các công thức đang trỏ tới ô bị chuyển đi.
  Kiểm tra lại các công thức liên quan sau khi di chuyển dữ liệu.
- ⚠️ Sao chép, dán chưa mang theo ghi chú và bình luận.
- Mỗi lần dán là một bước hoàn tác. **Ctrl+Z** khôi phục lại như cũ.

### 9.3. Khôi phục khi app bị tắt đột ngột

VietCell tự ghi bản sao các thay đổi chưa lưu **mỗi 60 giây**, khi bạn chuyển sang cửa sổ khác
và khi thoát. Lần mở sau, app hiện hộp thoại **Khôi phục công việc chưa lưu**:

- **Khôi phục ...**: mở bản sao thành một tài liệu mới chưa lưu. Tệp gốc giữ nguyên.
- **Giữ tất cả cho lần sau**: giữ các bản sao thêm bảy ngày.

Lưu tệp bình thường sẽ xóa bản sao tương ứng.

### 9.4. Phiên bản

**Tệp → Lưu phiên bản** tạo một mốc. **Tệp → Lịch sử phiên bản** xem và khôi phục mốc cũ.
Chỉ khôi phục được mốc lưu trong phiên làm việc hiện tại. Mốc của phiên trước chỉ còn tên
(*Chỉ còn tên*).

### 9.5. In

**Bố cục trang** để chọn khổ giấy, lề, hướng giấy, vùng in và tiêu đề in. Sau đó vào
**Tệp → Xem trước bản in**, rồi **In**.

---

## 10. Phím tắt hay dùng

| Phím | Việc làm | | Phím | Việc làm |
|---|---|---|---|---|
| Ctrl+N | Sổ tính mới | | Ctrl+B / I / U | Đậm / nghiêng / gạch chân |
| Ctrl+O | Mở tệp | | Ctrl+Shift+4 | Định dạng tiền tệ |
| Ctrl+S | Lưu | | Ctrl+Shift+5 | Định dạng phần trăm |
| Ctrl+Z / Ctrl+Y | Hoàn tác / làm lại | | Alt+= | Tính tổng |
| F2 | Sửa ô | | Ctrl+D / Ctrl+R | Điền xuống / sang phải |
| Alt+Enter | Xuống dòng trong ô | | Ctrl+T | Tạo bảng |
| F4 | Đổi kiểu tham chiếu `$` | | Ctrl+F / Ctrl+H | Tìm / thay thế |
| F9 | Tính lại | | Ctrl+G | Đi tới ô |
| Ctrl+; | Ngày hôm nay | | Ctrl+Shift+L | Bật/tắt bộ lọc |
| Ctrl+mũi tên | Nhảy tới mép dữ liệu | | Ctrl+PageDown/Up | Sang trang tính kế / trước |
| Ctrl+A | Chọn vùng dữ liệu | | Ctrl+F1 | Thu/mở ribbon |

Bảng đầy đủ: [docs/keyboard-shortcuts.md](../keyboard-shortcuts.md). Trên macOS, `Ctrl` là `Cmd`.

---

## 11. Dùng VietCell bằng dòng lệnh

Mọi thao tác trên giao diện đều có lệnh tương ứng. Bạn có thể tự động hóa bằng `vietcell-cli.exe`
có trong gói tải về.

```powershell
# Chạy trong thư mục đã giải nén
.\vietcell-cli.exe list --json                           # liệt kê mọi lệnh và tham số
cmd /c ".\vietcell-cli.exe script --json < bangdiem.vcs"  # chạy tệp kịch bản (UTF-8)
```

Ví dụ tệp kịch bản `bangdiem.vcs` (mỗi dòng một lệnh, dòng bắt đầu bằng `#` là ghi chú):

```text
# Tạo bảng điểm nhỏ và lưu thành XLSX
file.fromTemplate template=gradebook
cell.set cell=C2 text="Học sinh mẫu"
cell.set cell=D2 text=9,25
cell.set cell=G2 text="=SUM(D2:E2)"
file.saveAs path=BangDiem.xlsx
```

Có thể dán nội dung kịch bản đó vào cửa sổ **Tự động hoá → Kịch bản lệnh** trong app để chạy.

> Nếu một dòng có tham số sai (ví dụ ô `A0`), `script --json` dừng cả kịch bản và in thông báo
> dạng chữ thường thay vì JSON. Hãy kiểm tra từng dòng khi kịch bản không chạy.

---

## 12. Hạn chế đã biết

- VietCell đang trong giai đoạn hoàn thiện MVP. Chưa phải mọi tính năng của Excel đều có, và
  chưa phải mọi hàm trong thư viện đều cho kết quả giống Excel hoàn toàn.
- Mở XLSX/XLS/XLSB/ODS chỉ nhập phần nội dung VietCell hỗ trợ. App luôn báo phần bị bỏ qua. Hãy
  giữ tệp gốc.
- Không lưu được ra XLS/XLSB. Hãy lưu thành XLSX.
- Xuất ODS và CSV chỉ ghi giá trị, không ghi công thức.
- Ô dùng hàm `VN.` không tự tính lại trong ứng dụng khác.
- Trợ lý AI cần Internet và API key của bạn.
- Gói Windows chưa có chữ ký số, trình cài đặt và tự cập nhật.
- Một số nội dung chưa được lưu vào XLSX (xem [mục 9.1](#91-định-dạng-tệp)).
- Kiểu Mỹ (dấu chấm thập phân) chưa dùng được; `VALUE("8,5")`, ngày dạng chữ trong công thức và
  ô chỉ có giờ chưa xử lý đúng (xem [mục 4](#4-nhập-dữ-liệu-theo-kiểu-việt-nam)).
- `NOW()`, `TODAY()` tính theo giờ UTC (xem [mục 6.4](#64-tính-tự-động-và-thủ-công)).
- Tên vùng, biểu đồ, hình, PivotTable chưa tự cập nhật khi chèn/xoá hàng, cột. PivotTable nên
  được tạo lại thay vì **Làm mới** sau khi đổi cấu trúc dữ liệu nguồn.
- Bảo vệ sổ tính chưa được ghi vào tệp (xem [mục 5.8](#58-kiểm-tra)).
- **Thay thế** mặc định bỏ qua dấu (xem [mục 5.2](#52-trang-chủ)).
- Chèn hàng/cột khi hàng/cột cuối cùng của lưới có dữ liệu làm mất dữ liệu đó mà không báo.
- Một số thông báo lỗi còn tiếng Anh.

Danh sách lỗi đầy đủ của đợt kiểm thử 21/12/2026 nằm trong
[qa/retest-2026-12-21](../../qa/retest-2026-12-21/README.md) và sổ lỗi
[docs/process/defects.csv](../process/defects.csv) (mã `RT-*`).

Tiến độ chi tiết: [docs/demo-progress.md](../demo-progress.md) và
[docs/feature-matrix.md](../feature-matrix.md).

---

## 13. Hỏi đáp và xử lý sự cố

**Gõ `8.5` bị hiểu thành chữ, không tính được?**
Kiểu Việt Nam dùng dấu phẩy: gõ `8,5`. Ở bản hiện tại, đổi sang kiểu Mỹ chưa giúp app hiểu dấu
chấm, nên hãy dùng dấu phẩy. Với nhiều ô đã gõ sai, dùng **Thay thế** đổi `.` thành `,`.

**Công thức báo lỗi khi dùng dấu phẩy giữa các đối số?**
Kiểu Việt Nam dùng `;`: `=IF(A1>5;"Đạt";"Chưa đạt")`.

**Mất số 0 ở đầu mã học sinh hoặc số điện thoại?**
Định dạng cột là văn bản (**Tùy chỉnh** → mã `@`) trước khi nhập. Dữ liệu dán từ ngoài vào dạng bảng tab giữ được số 0 đầu.

**Mở tệp CSV bị lỗi font tiếng Việt?**
Dùng **Dữ liệu → Nhập CSV** và chọn đúng bảng mã (TCVN3, VNI, Windows-1258 hoặc UTF-8) ở phần
xem trước.

**Kết quả công thức không đổi khi sửa số liệu?**
Có thể sổ tính đang ở chế độ **Thủ công**. Nhấn **F9** hoặc chọn **Công thức → Tùy chọn tính toán → Tự động**.

**Không thấy nút cần dùng?**
Nút có thể bị khuất ở bên phải ribbon. Bấm `>` ở mép phải, hoặc phóng to cửa sổ. Nếu ribbon
bị thu gọn, nhấn **Ctrl+F1**.

**Không sửa được ô?**
Trang tính có thể đang được bảo vệ. Vào **Kiểm tra → Bỏ bảo vệ trang tính**, nếu bạn có quyền.

**Ô chỉ có giờ (`12:30`) hiển thị trống?**
Lỗi đã biết. Nhập kèm ngày (`21/12/2026 12:30`) hoặc định dạng ô bằng mã `hh:mm` sau khi nhập
cả ngày và giờ.

**Lưu XLSX báo "dense import rectangle" hoặc không lưu được?**
Sổ tính có dữ liệu ở quá xa nhau. Xoá các ô lạc ở hàng, cột rất xa (dùng Ctrl+mũi tên để nhảy tới mép dữ liệu) rồi lưu lại.

**App bị tắt đột ngột?**
Mở lại VietCell và chọn **Khôi phục** trong hộp thoại khôi phục (xem [mục 9.3](#93-khôi-phục-khi-app-bị-tắt-đột-ngột)).

**Báo lỗi hoặc góp ý**
Tạo *Issue* trên GitHub của dự án. Ghi rõ phiên bản (trong `BUILD-INFO.json`), các bước để tái
hiện lỗi và ảnh chụp màn hình nếu có. Không đính kèm dữ liệu thật hoặc thông tin cá nhân.
