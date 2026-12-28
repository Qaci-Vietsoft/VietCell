# Proposal

## Why

Đợt kiểm thử lại ngày 21/12/2026 thấy **Kiểm tra chính tả báo sai từ và tên tiếng Việt đúng**
(RT-EDIT-27, mức Cao; ảnh hưởng TC_REV_01). Với "Nguyễn Thị Minh Khai" và "Hôm nay trời đẹp",
`review.spelling` báo 4 lỗi: `Minh (Mind, Sinh)`, `nay (any, day…)`, `trời (thời)`, `đẹp`. Hướng dẫn sử dụng
§5.8 phải ghi cảnh báo "Từ điển còn thiếu".

Nguyên nhân: `cmd/spelling_a11y.rs` tra từ trong một danh sách tiếng Việt viết cứng chỉ vài trăm từ; mọi
âm tiết ngoài danh sách đều bị báo, kể cả tên viết hoa chỉ có chữ ASCII như "Minh", "Lan". Chưa có spec
nào cho kiểm tra chính tả; delta thêm requirement vào `localization/text-services`.

App: VietCell. Mã lỗi: RT-EDIT-27. PIC: HuyNV99. Nhánh: `fix-vietnamese-spelling-syllables`.

## What Changes

- Với tiếng Việt (và mặc định "cả hai"), một từ được coi là đúng khi nó là **âm tiết tiếng Việt hợp lệ**:
  phụ âm đầu hợp lệ, vần hợp lệ, nhiều nhất một dấu thanh, và vần tắc (`-c`, `-ch`, `-p`, `-t`) chỉ đi với
  dấu sắc hoặc nặng; quy tắc chính tả `c/k`, `g/gh`, `ng/ngh` được kiểm.
- Tên viết hoa là âm tiết hợp lệ (Minh, Khai, Nguyễn) không bị báo.
- Âm tiết sai (`trơif`, `nguyênx`, `bàng̀`, `kao`, `ngé`) vẫn bị báo; gợi ý ưu tiên âm tiết hợp lệ gần nhất.
- Từ tiếng Anh vẫn tra từ điển tiếng Anh như cũ; từ điển người dùng vẫn được dùng.
- Bỏ cảnh báo "Từ điển còn thiếu" ở hướng dẫn sử dụng §5.8.

Không **BREAKING**.

## Agent đã chọn, PIC cần xác nhận

- Kiểm theo cấu trúc âm tiết, không theo từ điển từ ghép: âm tiết hợp lệ nhưng ghép sai nghĩa
  (ví dụ "ghế bàn" thay cho "bàn ghế") không bị báo.
- Ở chế độ "cả hai", từ tiếng Anh gõ sai mà trùng âm tiết tiếng Việt hợp lệ (ví dụ "ban", "tin") không bị báo.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `localization/text-services`: thêm requirement kiểm tra chính tả tiếng Việt theo âm tiết.

## Impact

- `crates/engine/src/cmd/spelling_a11y.rs`; `docs/huong-dan-su-dung/README.md` §5.8.
