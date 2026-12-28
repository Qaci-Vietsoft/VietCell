CASES = [
 ("B35_ten_params", ['file.new', 'data.setLocale locale=vi-VN', 'formulas.defineLambda name=Muoi params="mot;hai;ba;bon;nam;sau;bay;tam;chin;muoi" body="mot+hai*2+ba*3+bon*4+nam*5+sau*6+bay*7+tam*8+chin*9+muoi*10"',
   'cell.set cell=A1 text="=Muoi(1;1;1;1;1;1;1;1;1;1)"', 'cell.set cell=B1 text="=Muoi(0;0;0;0;0;0;0;0;0;1)"', 'formulas.listNames', 'file.exportCsv path=b35.csv'], ["b35.csv"]),
 ("B30b_reopen_vi_recalc", ['data.setLocale locale=vi-VN', 'file.open path=b29.xlsx', 'formula.recalculate', 'cell.set cell=D1 text="=Nhan(5)+Hai()"', 'file.exportCsv path=b30b.csv'], ["b30b.csv"]),
 ("B31b_reopen_en_recalc", ['data.setLocale locale=en-US', 'file.open path=b29.xlsx', 'formula.recalculate', 'cell.set cell=D1 text="=Nhan(5)+Hai()"', 'file.exportCsv path=b31b.csv delimiter=semicolon'], ["b31b.csv"]),
 ("B36_reopen_change_args", ['data.setLocale locale=vi-VN', 'file.open path=b29.xlsx', 'cell.set cell=A1 text="=Cong(10;20)"', 'cell.set cell=B1 text="=Nhan(7)"', 'file.exportCsv path=b36.csv'], ["b36.csv"]),
]
