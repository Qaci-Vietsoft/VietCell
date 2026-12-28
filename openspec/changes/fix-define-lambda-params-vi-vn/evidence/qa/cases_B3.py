CASES = [("B33_invalid_names_to_xlsx", ['file.new', 'data.setLocale locale=vi-VN', 'formulas.defineLambda name="Cong Hai" params="a" body="a"',
  'formulas.defineLambda name=A1 params="a" body="a"', 'formulas.defineLambda name=F1 params="p1;p2" body="p1+p2"',
  'cell.set cell=B2 text="=F1(1;2)"', 'file.saveAs path=b33.xlsx'], ["b33.xlsx"]),
 ("B34_reopen_invalid", ['file.open path=b33.xlsx', 'formulas.listNames'], [])]
