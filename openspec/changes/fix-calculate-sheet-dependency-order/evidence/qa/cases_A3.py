CHAIN = ['file.new', 'cell.set cell=A1 text=1', 'cell.set cell=B1 text="=A1*10"', 'cell.set cell=C1 text="=B1+1"']
CASES = [
 ("A22_stale_report", CHAIN + ['sheet.add name="Trang 2"', 'sheet.activate sheet="Trang 2"', 'cell.set cell=A1 text="=\'Trang 1\'!C1+1"',
  'sheet.activate sheet="Trang 1"', 'formula.calculationMode mode=manual', 'cell.set cell=A1 text=3', 'formulas.calculateSheet',
  'formulas.watchWindow action=add sheet="Trang 2" cell=A1', 'formulas.watchWindow action=add sheet="Trang 1" cell=C1',
  'formulas.watchWindow', 'cell.set cell=H9 text=x', 'formulas.calculationOptions'], []),
 ("A25_undo_redo_f9_parity", CHAIN + ['formula.calculationMode mode=manual', 'cell.set cell=A1 text=3', 'formula.recalculate',
  'history.undo', 'history.undo', 'formula.recalculate', 'file.exportCsv path=w3.csv', 'history.redo', 'file.exportCsv path=w4.csv'], ["w3.csv", "w4.csv"]),
 ("A26_calc_noop_keeps_redo", CHAIN + ['formula.calculationMode mode=manual', 'cell.set cell=A1 text=3', 'history.undo',
  'formulas.calculateSheet', 'history.redo', 'file.exportCsv path=x1.csv'], ["x1.csv"]),
]
