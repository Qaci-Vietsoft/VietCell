VI = ['file.new', 'data.setLocale locale=vi-VN']
EN = ['file.new', 'data.setLocale locale=en-US']
def dl(name, params, body, extra=""):
    return 'formulas.defineLambda name=%s params="%s" body="%s"%s' % (name, params, body, extra)
CASES = [
 ("B26b_define_vi_use_en", VI + [dl("Cong", "a;b", "a+b*2"), 'cell.set cell=A1 text="=Cong(1;2)"', 'data.setLocale locale=en-US',
   'cell.set cell=B1 text="=Cong(3,4)"', 'formulas.evaluateFormula cell=A1', 'file.exportCsv path=b26.csv delimiter=semicolon',
   'data.setLocale locale=vi-VN', 'formulas.evaluateFormula cell=B1'], ["b26.csv"]),
 ("B32_define_en_use_vi", EN + [dl("Cong", "a,b", "a+b*2"), 'data.setLocale locale=vi-VN', 'cell.set cell=A1 text="=Cong(1;2)"',
   'file.exportCsv path=b32.csv'], ["b32.csv"]),
 ("N05b_name_space", VI + ['formulas.defineLambda name="Cong Hai" params="a" body="a"', 'formulas.listNames'], []),
 ("N17_name_too_long", VI + [dl("X" * 300, "a", "a"), 'formulas.listNames'], []),
 ("N18_param_space_inside_name_unicode", VI + [dl("Gia", "giá trị", "giá*2"), 'cell.set cell=A1 text="=Gia(3;0)"', 'formulas.listNames', 'file.exportCsv path=n18.csv'], ["n18.csv"]),
]
for loc, pre in (("en", EN), ("vi", VI)):
    sep = "," if loc == "en" else ";"
    for tag, name, params, body in [("1abc", "1abc", "a", "a"), ("A1", "A1", "a", "a"), ("SUMn", "SUM", "a", "a*2"),
                                    ("pA1", "F1", "A1", "A1*2"), ("pdup", "F3", "a%sa" % sep, "a+a"), ("pTRUE", "F10", "TRUE", "1")]:
        CASES.append(("V_%s_dl_%s" % (loc, tag), pre + [dl(name, params, body), 'formulas.listNames'], []))
        CASES.append(("V_%s_gen_%s" % (loc, tag), pre + ['formula.defineName name=%s definition="=LAMBDA(%s%s%s)"' % (name, params, sep, body), 'formulas.listNames'], []))
