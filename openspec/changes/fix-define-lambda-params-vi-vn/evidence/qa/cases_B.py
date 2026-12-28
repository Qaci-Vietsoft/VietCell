# Black-box CLI cases for fix-define-lambda-params-vi-vn (RT-CALC-03).
VI = ['file.new', 'data.setLocale locale=vi-VN']
EN = ['file.new', 'data.setLocale locale=en-US']


def dl(name, params, body, extra=""):
    p = '' if params is None else ' params="%s"' % params
    return 'formulas.defineLambda name=%s%s body="%s"%s' % (name, p, body, extra)


def case(tag, pre, define, calls, more=()):
    lines = list(pre) + [define] + list(more) + ['cell.set cell=%s text="%s"' % (c, f) for c, f in calls] + \
        ['formulas.listNames', 'file.exportCsv path=%s.csv' % tag]
    return (tag, lines, [tag + ".csv"])


CASES = [
    case("B01_delta_semicolon", VI, dl("Cong", "a;b", "a+b*2"), [("A1", "=Cong(1;2)")]),
    case("B02_comma", VI, dl("Cong", "a,b", "a+b*2"), [("A1", "=Cong(1;2)")]),
    case("B03_space", VI, dl("Cong", "a b", "a+b*2"), [("A1", "=Cong(1;2)")]),
    case("B04_semicolon_space", VI, dl("Cong", "a; b", "a+b*2"), [("A1", "=Cong(1;2)")]),
    case("B05_three_order", VI, dl("Tru3", "a;b;c", "a-b-c*10"), [("A1", "=Tru3(100;20;3)")]),
    case("B06_one_param", VI, dl("Nhan", "x", "x*2"), [("A1", "=Nhan(21)")]),
    case("B07_zero_omitted", VI, dl("Hai", None, "1+1"), [("A1", "=Hai()")]),
    case("B08_zero_empty", VI, dl("Hai", "", "1+1"), [("A1", "=Hai()")]),
    case("B09_empty_pieces", VI, dl("Ghep", ";a;;b;", "a*10+b"), [("A1", "=Ghep(1;2)")]),
    case("B10_mixed_seps", VI, dl("Ba", "a, b; c", "a*100+b*10+c"), [("A1", "=Ba(1;2;3)")]),
    case("B11_padded_spaces", VI, dl("Ba", "  a   b\tc  ", "a*100+b*10+c"), [("A1", "=Ba(1;2;3)")]),
    case("B12_many_params", VI, dl("Tong8", "p1;p2;p3;p4;p5;p6;p7;p8", "p1+p2*2+p3*3+p4*4+p5*5+p6*6+p7*7+p8*8"),
         [("A1", "=Tong8(1;1;1;1;1;1;1;1)")]),
    case("B13_string_with_semicolon", VI, dl("Them", "s", 's&\\";x,y\\"'), [("A1", '=Them(\\"q\\")')]),
    case("B14_if_and_decimal", VI, dl("Duong", "a", "IF(a>0;a*1,5;0)"), [("A1", "=Duong(2)"), ("B1", "=Duong(-3)")]),
    case("B15_cells_args_recalc", VI + ['cell.set cell=A1 text=1', 'cell.set cell=A2 text=2'], dl("Cong", "a;b", "a+b*2"),
         [("C1", "=Cong(A1;A2)"), ("A1", "10"), ("D1", "=SUM(Cong(1;1);Cong(A1;0))")]),
    case("B16_wrong_arg_count", VI, dl("Cong", "a;b", "a+b*2"), [("A1", "=Cong(1)"), ("B1", "=Cong(1;2;3)"), ("C1", "=Cong()")]),
    case("B17_undeclared_in_body", VI, dl("Sai", "a", "a+zz"), [("A1", "=Sai(1)")]),
    case("B18_unicode_names", VI, dl("TổngHai", "đơn_giá;số_lượng", "đơn_giá*số_lượng"), [("A1", "=TổngHai(3;4)")]),
    case("B19_comment", VI, dl("Cong", "a;b", "a+b*2", ' comment="Hàm cộng"'), [("A1", "=Cong(1;2)")]),
    case("B20_ref_generic_defineName", VI, 'formula.defineName name=Cong2 definition="=LAMBDA(a;b;a+b*2)"', [("A1", "=Cong2(1;2)")]),
    # en-US
    case("B21_en_comma", EN, dl("Cong", "a,b", "a+b*2"), [("A1", "=Cong(1,2)")]),
    case("B22_en_space", EN, dl("Cong", "a b", "a+b*2"), [("A1", "=Cong(1,2)")]),
    case("B23_en_semicolon_obs", EN, dl("Cong", "a;b", "a+b*2"), [("A1", "=Cong(1,2)")]),
    case("B24_en_if_decimal", EN, dl("Duong", "a", "IF(a>0,a*1.5,0)"), [("A1", "=Duong(2)")]),
    case("B25_en_same_body_vi_form_rejected", EN, dl("Duong", "a", "IF(a>0;a*1,5;0)"), [("A1", "=Duong(2)")]),
    # cross-locale use
    case("B26_define_vi_use_en", VI, dl("Cong", "a;b", "a+b*2"), [("A1", "=Cong(1;2)")],
         more=['cell.set cell=B1 text="=Cong(2;3)"', 'data.setLocale locale=en-US', 'cell.set cell=C1 text="=Cong(3,4)"',
               'formulas.showFormulas enabled=true', 'formulas.evaluateFormula cell=B1', 'formulas.showFormulas enabled=false']),
    # replace
    case("B27_replace_true", VI, dl("Cong", "a;b", "a+b*2"), [("A1", "=Cong(1;2)")],
         more=[dl("Cong", "a;b", "a*b", " replace=true")]),
    ("B28_replace_missing", VI + [dl("Cong", "a;b", "a+b*2"), dl("Cong", "a;b", "a*b"), 'formulas.listNames'], []),
    # save / reopen
    ("B29_save_xlsx", VI + [dl("Cong", "a;b", "a+b*2"), dl("Nhan", "x", "x*2"), dl("Hai", None, "1+1"),
                            'cell.set cell=A1 text="=Cong(1;2)"', 'cell.set cell=B1 text="=Nhan(21)"', 'cell.set cell=C1 text="=Hai()"',
                            'file.saveAs path=b29.xlsx'], ["b29.xlsx"]),
    ("B30_reopen_vi", ['data.setLocale locale=vi-VN', 'file.open path=b29.xlsx', 'cell.set cell=D1 text="=Cong(2;3)"',
                       'formulas.listNames', 'file.exportCsv path=b30.csv'], ["b30.csv"]),
    ("B31_reopen_en", ['data.setLocale locale=en-US', 'file.open path=b29.xlsx', 'cell.set cell=D1 text="=Cong(2,3)"',
                       'formulas.listNames', 'file.exportCsv path=b31.csv'], ["b31.csv"]),
]

# Rejections: each in its own script so that a failure cannot hide later commands.
BAD = [
    ("N01_name_digit", "1abc", "a", "a"), ("N02_name_cellref", "A1", "a", "a"), ("N03_name_cellref2", "AB12", "a", "a"),
    ("N04_name_function", "SUM", "a", "a*2"), ("N05_name_space", '\\"Cong Hai\\"', "a", "a"), ("N06_name_rc", "R1C1", "a", "a"),
    ("N07_param_cellref", "F1", "A1", "A1*2"), ("N08_param_function", "F2", "SUM", "SUM*2"),
    ("N09_param_dup", "F3", "a;a", "a+a"), ("N10_param_digit", "F4", "1x", "1"), ("N11_param_dot_ok", "F5", "a.b", "a.b*2"),
    ("N12_empty_body", "F6", "a", ""), ("N13_body_syntax", "F7", "a", "a+*2"), ("N14_param_paren", "F8", "a(b", "1"),
    ("N15_param_quote", "F9", 'a\\"b', "1"), ("N16_param_true", "F10", "TRUE", "1"),
]
for tag, name, params, body in BAD:
    CASES.append((tag, VI + [dl(name, params, body)], []))
    CASES.append((tag + "_after", VI + ['formulas.listNames'], []))
for tag, name, params, body in BAD:
    CASES.append((tag + "_call", VI + [dl(name, params, body), 'cell.set cell=A1 text="=%s(4)"' % name.replace('\\"', ''),
                                       'formulas.listNames', 'file.exportCsv path=%s.csv' % tag], [tag + ".csv"]))
