# Design

- `vi_syllable_ok(word_nfc) -> bool`: chữ thường; tách dấu thanh bằng `split_tone` sẵn có (tối đa một
  thanh); khớp phụ âm đầu dài nhất trong {ngh, ng, nh, ch, gh, gi, kh, ph, qu, th, tr, b, c, d, đ, g, h,
  k, l, m, n, p, r, s, t, v, x, ""}; phần còn lại phải nằm trong bảng vần (khoảng 160 vần, có âm đệm o/u);
  `gi` + vần rỗng hoặc vần bắt đầu bằng `i` thử thêm cách tách `g` + `i…`; `qu` đi với vần không có âm
  đệm u.
- Quy tắc: `k`, `gh`, `ngh` chỉ trước i/e/ê/y; `c`, `g`, `ng` không trước e/ê/i (trừ `gi`); vần tắc chỉ với
  thanh sắc/nặng.
- `known_word`: với `Vietnamese`/`Both`, `vi_syllable_ok` thay cho quy tắc "tên có chữ không ASCII"; giữ
  danh sách cũ như phần bổ sung; English giữ nguyên.
- `suggestions`: với tiếng Việt, ứng viên `edits1` lọc qua `vi_syllable_ok`, thêm ứng viên đổi dấu thanh.
