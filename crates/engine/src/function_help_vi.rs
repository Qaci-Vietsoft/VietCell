//! Vietnamese help for the function library: parameter names and separators as a Vietnamese
//! user writes a formula (`SUM(số1; [số2]; ...)`), and a one-line description of what each
//! common function does. Function names themselves stay as Excel spells them, since that is
//! what VietCell parses.

static VIETNAMESE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Whether the interface shows function help in Vietnamese (set from the interface language).
pub fn set_vietnamese(on: bool) {
    VIETNAMESE.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Whether function help is shown in Vietnamese.
pub fn vietnamese() -> bool {
    VIETNAMESE.load(std::sync::atomic::Ordering::Relaxed)
}

/// A signature such as `SUMIF(range, criteria, [sum_range])` with its parameters named in
/// Vietnamese and separated by semicolons.
pub fn signature(english: &str) -> String {
    let (Some(open), true) = (english.find('('), english.ends_with(')')) else {
        return english.to_owned();
    };
    let name = &english[..open];
    let inner = &english[open + 1..english.len() - 1];
    if inner.trim().is_empty() {
        return format!("{name}()");
    }
    let params: Vec<String> = inner
        .split(',')
        .map(|raw| {
            let raw = raw.trim();
            let optional = raw.starts_with('[') && raw.ends_with(']');
            let bare = raw.trim_start_matches('[').trim_end_matches(']').trim();
            let stem = bare.trim_end_matches(|c: char| c.is_ascii_digit());
            let digits = &bare[stem.len()..];
            let word = param(stem).map_or_else(|| stem.to_owned(), str::to_owned);
            let shown = format!("{word}{digits}");
            if optional {
                format!("[{shown}]")
            } else {
                shown
            }
        })
        .collect();
    format!("{name}({})", params.join("; "))
}

fn param(english: &str) -> Option<&'static str> {
    Some(match english {
        "number" | "num" => "số",
        "array" => "mảng",
        "x" => "x",
        "value" => "giá_trị",
        "values" => "các_giá_trị",
        "text" => "văn_bản",
        "range" => "vùng",
        "criteria" => "điều_kiện",
        "criteria_range" => "vùng_điều_kiện",
        "sum_range" => "vùng_tính_tổng",
        "average_range" => "vùng_tính_trung_bình",
        "logical" => "biểu_thức_logic",
        "logical_test" => "điều_kiện",
        "value_if_true" => "giá_trị_nếu_đúng",
        "value_if_false" => "giá_trị_nếu_sai",
        "value_if_error" => "giá_trị_nếu_lỗi",
        "value_if_na" => "giá_trị_nếu_NA",
        "lookup_value" => "giá_trị_tìm",
        "lookup_array" => "mảng_tìm",
        "lookup_vector" => "vectơ_tìm",
        "return_array" => "mảng_trả_về",
        "result_vector" => "vectơ_kết_quả",
        "table_array" => "bảng_dò",
        "col_index_num" => "cột_trả_về",
        "row_index_num" => "hàng_trả_về",
        "range_lookup" => "dò_gần_đúng",
        "match_type" => "kiểu_khớp",
        "match_mode" => "chế_độ_khớp",
        "search_mode" => "chế_độ_tìm",
        "if_not_found" => "nếu_không_thấy",
        "if_empty" => "nếu_rỗng",
        "row_num" => "số_hàng",
        "col_num" | "column_num" => "số_cột",
        "rows" => "số_hàng",
        "columns" => "số_cột",
        "reference" | "ref" => "tham_chiếu",
        "num_digits" => "số_chữ_số",
        "decimals" => "số_thập_phân",
        "significance" => "bội_số",
        "multiple" => "bội_số",
        "divisor" => "số_chia",
        "power" => "số_mũ",
        "base" => "cơ_số",
        "num_chars" => "số_ký_tự",
        "start_num" => "vị_trí_bắt_đầu",
        "find_text" => "chuỗi_tìm",
        "within_text" => "trong_chuỗi",
        "old_text" => "chuỗi_cũ",
        "new_text" => "chuỗi_mới",
        "instance_num" => "lần_xuất_hiện",
        "delimiter" => "dấu_phân_cách",
        "ignore_empty" => "bỏ_qua_ô_trống",
        "format" | "format_text" => "định_dạng",
        "year" => "năm",
        "month" => "tháng",
        "months" => "số_tháng",
        "day" => "ngày",
        "days" => "số_ngày",
        "hour" => "giờ",
        "minute" => "phút",
        "second" => "giây",
        "date" => "ngày",
        "serial_number" => "ngày_giờ",
        "start_date" => "ngày_bắt_đầu",
        "end_date" => "ngày_kết_thúc",
        "date_text" => "chuỗi_ngày",
        "time_text" => "chuỗi_giờ",
        "unit" => "đơn_vị",
        "holidays" => "ngày_nghỉ",
        "weekend" => "cuối_tuần",
        "return_type" => "kiểu_trả_về",
        "basis" => "cơ_sở_tính",
        "method" => "phương_pháp",
        "rate" => "lãi_suất",
        "nper" => "số_kỳ",
        "pmt" => "khoản_trả",
        "pv" => "giá_trị_hiện_tại",
        "fv" => "giá_trị_tương_lai",
        "type" => "kiểu",
        "guess" => "ước_đoán",
        "per" | "period" => "kỳ",
        "cost" => "nguyên_giá",
        "salvage" => "giá_trị_còn_lại",
        "life" => "số_năm_sử_dụng",
        "k" => "k",
        "n" => "n",
        "order" => "thứ_tự",
        "sort_order" => "thứ_tự_sắp_xếp",
        "sort_index" => "cột_sắp_xếp",
        "by_col" => "theo_cột",
        "by_array" => "mảng_sắp_theo",
        "include" => "điều_kiện_lọc",
        "exactly_once" => "chỉ_một_lần",
        "start" => "bắt_đầu",
        "step" => "bước",
        "min" => "nhỏ_nhất",
        "max" => "lớn_nhất",
        "bottom" => "cận_dưới",
        "top" => "cận_trên",
        "probability" => "xác_suất",
        "mean" => "trung_bình",
        "standard_dev" => "độ_lệch_chuẩn",
        "cumulative" => "tích_luỹ",
        "alpha" => "alpha",
        "known_ys" => "các_y_đã_biết",
        "known_xs" => "các_x_đã_biết",
        "new_xs" => "các_x_mới",
        "const" => "hằng_số",
        "stats" => "thống_kê",
        "quart" => "tứ_phân_vị",
        "name" => "tên",
        "name_value" => "giá_trị",
        "calculation" => "phép_tính",
        "function" | "function_num" => "mã_hàm",
        "options" => "tuỳ_chọn",
        "field" => "trường",
        "database" => "cơ_sở_dữ_liệu",
        "index_num" => "chỉ_số",
        "error_val" => "giá_trị_lỗi",
        "expression" => "biểu_thức",
        "pad_with" => "giá_trị_đệm",
        "wrap_count" => "số_phần_tử_mỗi_dòng",
        "vector" => "vectơ",
        "ignore" => "bỏ_qua",
        "scan_by_column" => "quét_theo_cột",
        "lambda" => "lambda",
        "numerator" => "tử_số",
        "denominator" => "mẫu_số",
        "angle" => "góc",
        "text_value" => "văn_bản",
        "sheet_text" => "tên_trang",
        "url" => "địa_chỉ",
        "link_location" => "địa_chỉ_liên_kết",
        "friendly_name" => "tên_hiển_thị",
        "replacement" => "chuỗi_thay",
        "pattern" => "mẫu",
        "occurrence" => "lần_xuất_hiện",
        "case_sensitivity" => "phân_biệt_hoa_thường",
        "currency" => "đơn_vị_tiền",
        "closing" => "từ_kết_thúc",
        "lowercase" => "chữ_thường",
        "full_name" => "họ_tên",
        "part" => "phần",
        "ref_text" => "địa_chỉ_dạng_chữ",
        "a1" => "kiểu_A1",
        "height" => "chiều_cao",
        "width" => "chiều_rộng",
        "parameter" => "tham_số",
        "default_or_value" => "mặc_định_hoặc_giá_trị",
        "result" => "kết_quả",
        _ => return None,
    })
}

/// Signatures for the functions the evaluator handles itself, which carry none of their own.
pub fn special_signature(name: &str) -> Option<&'static str> {
    Some(match name {
        "IF" => "IF(logical_test, [value_if_true], [value_if_false])",
        "IFS" => "IFS(logical_test1, value_if_true1, ...)",
        "IFERROR" => "IFERROR(value, value_if_error)",
        "IFNA" => "IFNA(value, value_if_na)",
        "CHOOSE" => "CHOOSE(index_num, value1, [value2], ...)",
        "SWITCH" => "SWITCH(expression, value1, result1, [default_or_value2], ...)",
        "ROW" => "ROW([reference])",
        "COLUMN" => "COLUMN([reference])",
        "ROWS" => "ROWS(array)",
        "COLUMNS" => "COLUMNS(array)",
        "OFFSET" => "OFFSET(reference, rows, columns, [height], [width])",
        "INDIRECT" => "INDIRECT(ref_text, [a1])",
        "INDEX" => "INDEX(array, row_num, [column_num])",
        "AND" => "AND(logical1, [logical2], ...)",
        "OR" => "OR(logical1, [logical2], ...)",
        "LET" => "LET(name1, name_value1, calculation)",
        "LAMBDA" => "LAMBDA([parameter1], ..., calculation)",
        "SUBTOTAL" => "SUBTOTAL(function_num, ref1, [ref2], ...)",
        _ => return None,
    })
}

/// What a common function does, in one Vietnamese line.
pub fn description(name: &str) -> Option<&'static str> {
    Some(match name {
        "SUM" => "Cộng các số trong các ô hoặc vùng.",
        "SUMIF" => "Cộng các ô thoả một điều kiện.",
        "SUMIFS" => "Cộng các ô thoả nhiều điều kiện.",
        "SUMPRODUCT" => "Nhân các mảng tương ứng rồi cộng các tích.",
        "AVERAGE" => "Tính trung bình cộng các số.",
        "AVERAGEIF" => "Trung bình các ô thoả một điều kiện.",
        "AVERAGEIFS" => "Trung bình các ô thoả nhiều điều kiện.",
        "COUNT" => "Đếm số ô chứa số.",
        "COUNTA" => "Đếm số ô không trống.",
        "COUNTBLANK" => "Đếm số ô trống trong vùng.",
        "COUNTIF" => "Đếm số ô thoả một điều kiện.",
        "COUNTIFS" => "Đếm số ô thoả nhiều điều kiện.",
        "MAX" => "Giá trị lớn nhất trong các số.",
        "MIN" => "Giá trị nhỏ nhất trong các số.",
        "MAXIFS" => "Giá trị lớn nhất trong các ô thoả điều kiện.",
        "MINIFS" => "Giá trị nhỏ nhất trong các ô thoả điều kiện.",
        "LARGE" => "Giá trị lớn thứ k trong tập số.",
        "SMALL" => "Giá trị nhỏ thứ k trong tập số.",
        "RANK" | "RANK.EQ" => "Thứ hạng của một số trong danh sách.",
        "RANK.AVG" => "Thứ hạng của một số; trùng hạng thì lấy hạng trung bình.",
        "MEDIAN" => "Số trung vị của tập số.",
        "MODE" | "MODE.SNGL" => "Giá trị xuất hiện nhiều nhất.",
        "STDEV" | "STDEV.S" => "Độ lệch chuẩn của mẫu.",
        "STDEV.P" | "STDEVP" => "Độ lệch chuẩn của tổng thể.",
        "VAR" | "VAR.S" => "Phương sai của mẫu.",
        "VAR.P" | "VARP" => "Phương sai của tổng thể.",
        "ROUND" => "Làm tròn một số đến số chữ số chỉ định.",
        "ROUNDUP" => "Làm tròn lên (ra xa số 0).",
        "ROUNDDOWN" => "Làm tròn xuống (về phía số 0).",
        "MROUND" => "Làm tròn đến bội số gần nhất.",
        "CEILING" | "CEILING.MATH" => "Làm tròn lên đến bội số gần nhất.",
        "FLOOR" | "FLOOR.MATH" => "Làm tròn xuống đến bội số gần nhất.",
        "INT" => "Làm tròn xuống đến số nguyên gần nhất.",
        "TRUNC" => "Cắt bỏ phần thập phân của số.",
        "ABS" => "Giá trị tuyệt đối của số.",
        "MOD" => "Số dư của phép chia.",
        "QUOTIENT" => "Phần nguyên của phép chia.",
        "POWER" => "Luỹ thừa của một số.",
        "SQRT" => "Căn bậc hai của số.",
        "PRODUCT" => "Nhân các số với nhau.",
        "RAND" => "Số ngẫu nhiên từ 0 đến 1.",
        "RANDBETWEEN" => "Số nguyên ngẫu nhiên trong khoảng chỉ định.",
        "PI" => "Số pi (3,14159…).",
        "SUBTOTAL" => "Tổng phụ theo mã hàm, bỏ qua các tổng phụ lồng nhau.",
        "AGGREGATE" => "Tính tổng hợp theo mã hàm, có thể bỏ qua hàng ẩn và lỗi.",
        "IF" => "Trả về một giá trị nếu điều kiện đúng, giá trị khác nếu sai.",
        "IFS" => "Kiểm tra lần lượt nhiều điều kiện, trả về giá trị của điều kiện đúng đầu tiên.",
        "IFERROR" => "Trả về giá trị thay thế nếu biểu thức bị lỗi.",
        "IFNA" => "Trả về giá trị thay thế nếu biểu thức ra #N/A.",
        "AND" => "TRUE nếu mọi điều kiện đều đúng.",
        "OR" => "TRUE nếu có ít nhất một điều kiện đúng.",
        "NOT" => "Đảo giá trị logic.",
        "XOR" => "TRUE nếu số điều kiện đúng là lẻ.",
        "SWITCH" => "So sánh một giá trị với danh sách và trả về kết quả tương ứng.",
        "TRUE" => "Giá trị logic TRUE.",
        "FALSE" => "Giá trị logic FALSE.",
        "VLOOKUP" => "Dò tìm theo cột đầu của bảng, trả về giá trị ở cột chỉ định.",
        "HLOOKUP" => "Dò tìm theo hàng đầu của bảng, trả về giá trị ở hàng chỉ định.",
        "XLOOKUP" => "Tìm một giá trị trong mảng và trả về phần tử tương ứng ở mảng khác.",
        "LOOKUP" => "Tìm giá trị trong một vectơ và trả về giá trị tương ứng.",
        "INDEX" => "Giá trị tại hàng và cột chỉ định trong vùng.",
        "MATCH" => "Vị trí của một giá trị trong vùng.",
        "XMATCH" => "Vị trí của một giá trị trong mảng, có tìm ngược và khớp gần đúng.",
        "CHOOSE" => "Chọn một giá trị trong danh sách theo chỉ số.",
        "OFFSET" => "Tham chiếu lệch một số hàng, cột so với ô gốc.",
        "INDIRECT" => "Tham chiếu theo địa chỉ viết dạng văn bản.",
        "ROW" => "Số thứ tự hàng của tham chiếu.",
        "ROWS" => "Số hàng trong vùng.",
        "COLUMN" => "Số thứ tự cột của tham chiếu.",
        "COLUMNS" => "Số cột trong vùng.",
        "TRANSPOSE" => "Đổi hàng thành cột và ngược lại.",
        "FILTER" => "Lọc các hàng của mảng thoả điều kiện.",
        "SORT" => "Sắp xếp nội dung một mảng.",
        "SORTBY" => "Sắp xếp mảng theo giá trị của mảng khác.",
        "UNIQUE" => "Danh sách các giá trị không trùng.",
        "SEQUENCE" => "Tạo dãy số liên tiếp.",
        "HYPERLINK" => "Tạo liên kết mở trang web hoặc tệp.",
        "LEN" => "Số ký tự của chuỗi.",
        "LEFT" => "Lấy các ký tự bên trái chuỗi.",
        "RIGHT" => "Lấy các ký tự bên phải chuỗi.",
        "MID" => "Lấy các ký tự ở giữa chuỗi, từ vị trí chỉ định.",
        "FIND" => "Vị trí của chuỗi con (phân biệt hoa thường).",
        "SEARCH" => "Vị trí của chuỗi con (không phân biệt hoa thường).",
        "REPLACE" => "Thay một phần chuỗi theo vị trí.",
        "SUBSTITUTE" => "Thay chuỗi cũ bằng chuỗi mới.",
        "CONCAT" | "CONCATENATE" => "Nối các chuỗi lại với nhau.",
        "TEXTJOIN" => "Nối các chuỗi với dấu phân cách, có thể bỏ qua ô trống.",
        "TEXTSPLIT" => "Tách chuỗi thành các ô theo dấu phân cách.",
        "TEXTBEFORE" => "Phần chuỗi đứng trước dấu phân cách.",
        "TEXTAFTER" => "Phần chuỗi đứng sau dấu phân cách.",
        "TRIM" => "Bỏ khoảng trắng thừa trong chuỗi.",
        "CLEAN" => "Bỏ các ký tự không in được.",
        "UPPER" => "Đổi chuỗi thành chữ hoa.",
        "LOWER" => "Đổi chuỗi thành chữ thường.",
        "PROPER" => "Viết hoa chữ cái đầu mỗi từ.",
        "TEXT" => "Định dạng số thành chuỗi theo mẫu.",
        "VALUE" => "Chuyển chuỗi thành số.",
        "REPT" => "Lặp lại chuỗi một số lần.",
        "EXACT" => "So sánh hai chuỗi giống hệt nhau.",
        "CHAR" => "Ký tự theo mã số.",
        "CODE" => "Mã số của ký tự đầu tiên.",
        "TODAY" => "Ngày hôm nay.",
        "NOW" => "Ngày và giờ hiện tại.",
        "DATE" => "Tạo ngày từ năm, tháng, ngày.",
        "TIME" => "Tạo giờ từ giờ, phút, giây.",
        "YEAR" => "Năm của một ngày.",
        "MONTH" => "Tháng của một ngày.",
        "DAY" => "Ngày trong tháng của một ngày.",
        "HOUR" => "Giờ của một thời điểm.",
        "MINUTE" => "Phút của một thời điểm.",
        "SECOND" => "Giây của một thời điểm.",
        "WEEKDAY" => "Thứ trong tuần của một ngày.",
        "WEEKNUM" => "Số thứ tự tuần trong năm.",
        "EDATE" => "Ngày cách ngày bắt đầu một số tháng.",
        "EOMONTH" => "Ngày cuối tháng, cách ngày bắt đầu một số tháng.",
        "DATEDIF" => "Khoảng cách giữa hai ngày theo năm, tháng hoặc ngày.",
        "DAYS" => "Số ngày giữa hai ngày.",
        "NETWORKDAYS" => "Số ngày làm việc giữa hai ngày.",
        "WORKDAY" => "Ngày làm việc cách ngày bắt đầu một số ngày.",
        "DATEVALUE" => "Chuyển chuỗi ngày thành ngày.",
        "YEARFRAC" => "Phần năm giữa hai ngày.",
        "PMT" => "Khoản trả mỗi kỳ của khoản vay.",
        "PV" => "Giá trị hiện tại của khoản đầu tư.",
        "FV" => "Giá trị tương lai của khoản đầu tư.",
        "NPV" => "Giá trị hiện tại ròng của dòng tiền.",
        "IRR" => "Tỷ suất hoàn vốn nội bộ.",
        "RATE" => "Lãi suất mỗi kỳ của khoản vay hoặc đầu tư.",
        "NPER" => "Số kỳ của khoản vay hoặc đầu tư.",
        "IPMT" => "Phần lãi trong khoản trả của một kỳ.",
        "PPMT" => "Phần gốc trong khoản trả của một kỳ.",
        "SLN" => "Khấu hao đường thẳng mỗi kỳ.",
        "DB" => "Khấu hao theo số dư giảm dần cố định.",
        "DDB" => "Khấu hao theo số dư giảm dần kép.",
        "ISBLANK" => "TRUE nếu ô trống.",
        "ISNUMBER" => "TRUE nếu giá trị là số.",
        "ISTEXT" => "TRUE nếu giá trị là văn bản.",
        "ISERROR" => "TRUE nếu giá trị là lỗi bất kỳ.",
        "ISNA" => "TRUE nếu giá trị là lỗi #N/A.",
        "N" => "Chuyển giá trị thành số.",
        "NA" => "Trả về lỗi #N/A.",
        "LET" => "Đặt tên cho kết quả trung gian để dùng lại trong công thức.",
        "LAMBDA" => "Tạo hàm tuỳ chỉnh có tham số.",
        "MAP" => "Áp một LAMBDA lên từng phần tử của mảng.",
        "REDUCE" => "Gộp mảng thành một giá trị bằng LAMBDA.",
        "BYROW" => "Áp LAMBDA lên từng hàng.",
        "BYCOL" => "Áp LAMBDA lên từng cột.",
        "VN.WORDS" => "Đọc số thành chữ tiếng Việt (ví dụ số tiền).",
        "VN.NAME" => "Tách họ, tên đệm, tên của tên người Việt.",
        "VN.LUNAR" => "Đổi ngày dương lịch sang âm lịch.",
        _ => return None,
    })
}

/// The Vietnamese name of a function category, for functions without their own description.
pub fn category(english: &str) -> &'static str {
    match english {
        "Financial" => "Hàm tài chính.",
        "Logical" => "Hàm logic.",
        "Text" => "Hàm văn bản.",
        "DateTime" => "Hàm ngày và giờ.",
        "Lookup" => "Hàm tra cứu và tham chiếu.",
        "MathTrig" => "Hàm toán học và lượng giác.",
        "Statistical" => "Hàm thống kê.",
        "Engineering" => "Hàm kỹ thuật.",
        "Information" => "Hàm thông tin.",
        "Database" => "Hàm cơ sở dữ liệu.",
        "Compatibility" => "Hàm tương thích (phiên bản cũ).",
        "Web" => "Hàm web.",
        "Cube" => "Hàm khối dữ liệu (Cube).",
        "AddIn" => "Hàm bổ trợ.",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signatures_read_in_vietnamese() {
        assert_eq!(
            signature("SUM(number1, [number2], ...)"),
            "SUM(số1; [số2]; ...)"
        );
        assert_eq!(
            signature("IF(logical_test, [value_if_true], [value_if_false])"),
            "IF(điều_kiện; [giá_trị_nếu_đúng]; [giá_trị_nếu_sai])"
        );
        assert_eq!(signature("TODAY()"), "TODAY()");
        assert_eq!(signature("FOO(odd_name)"), "FOO(odd_name)");
    }
}
