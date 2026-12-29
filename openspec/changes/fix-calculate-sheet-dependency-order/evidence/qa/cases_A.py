# Black-box CLI cases for fix-calculate-sheet-dependency-order (RT-CALC-05).
# Each case = (name, script lines, files to (re)create). CSV = active sheet only.
CHAIN = ['file.new', 'cell.set cell=A1 text=1', 'cell.set cell=B1 text="=A1*10"',
         'cell.set cell=C1 text="=B1+1"']
TWO = ['sheet.add name="Trang 2"', 'sheet.activate sheet="Trang 1"']

CASES = [
    # Delta scenario, exact
    ("A01_delta_chain", CHAIN + ['formula.calculationMode mode=manual', 'cell.set cell=A1 text=3',
     'file.exportCsv path=a01_before.csv', 'formulas.calculateSheet', 'file.exportCsv path=a01.csv'],
     ["a01_before.csv", "a01.csv"]),
    # Control: F9
    ("A02_f9_control", CHAIN + ['formula.calculationMode mode=manual', 'cell.set cell=A1 text=3',
     'formula.recalculate', 'file.exportCsv path=a02.csv'], ["a02.csv"]),
    # Long chain in reverse address order + zigzag
    ("A03_long_reverse_chain", ['file.new', 'cell.set cell=Z9 text=1', 'cell.set cell=F1 text="=Z9+1"',
     'cell.set cell=E1 text="=F1*2"', 'cell.set cell=D5 text="=E1+3"', 'cell.set cell=A9 text="=D5*D5"',
     'cell.set cell=A1 text="=A9-1"', 'formula.calculationMode mode=manual', 'cell.set cell=Z9 text=2',
     'formulas.calculateSheet', 'file.exportCsv path=a03.csv'], ["a03.csv"]),
    # Ranges / aggregates over dependent formulas, whole column
    ("A04_ranges", ['file.new'] + ['cell.set cell=A%d text=%d' % (i, i) for i in range(1, 6)] +
     ['cell.set cell=B%d text="=A%d*2"' % (i, i) for i in range(1, 6)] +
     ['cell.set cell=C1 text="=SUM(B1:B5)"', 'cell.set cell=C2 text="=AVERAGE(B1:B5)+C1"',
      'cell.set cell=C3 text="=SUM(B:B)"', 'cell.set cell=C4 text="=SUMPRODUCT(B1:B5;A1:A5)"',
      'formula.calculationMode mode=manual', 'cell.set cell=A3 text=10',
      'formulas.calculateSheet', 'file.exportCsv path=a04.csv'], ["a04.csv"]),
    # Other sheet keeps values; active sheet reads stored values of other sheet
    ("A05_other_sheet_kept", CHAIN + TWO + ['sheet.activate sheet="Trang 2"',
     'cell.set cell=A1 text="=\'Trang 1\'!C1+1"', 'cell.set cell=B1 text="=A1*2"',
     'sheet.activate sheet="Trang 1"', 'formula.calculationMode mode=manual', 'cell.set cell=A1 text=3',
     'formulas.calculateSheet', 'file.exportCsv path=a05_s1.csv', 'sheet.activate sheet="Trang 2"',
     'file.exportCsv path=a05_s2_kept.csv', 'formulas.calculateSheet', 'file.exportCsv path=a05_s2_calc.csv',
     'sheet.activate sheet="Trang 1"', 'file.exportCsv path=a05_s1_after.csv'],
     ["a05_s1.csv", "a05_s2_kept.csv", "a05_s2_calc.csv", "a05_s1_after.csv"]),
    # Active sheet depends on another sheet's STALE cells (not recalculated)
    ("A06_reads_stale_other", CHAIN + TWO + ['sheet.activate sheet="Trang 2"',
     'cell.set cell=A1 text="=\'Trang 1\'!C1+1"', 'cell.set cell=B1 text="=A1*2"',
     'sheet.activate sheet="Trang 1"', 'formula.calculationMode mode=manual', 'cell.set cell=A1 text=3',
     'sheet.activate sheet="Trang 2"', 'formulas.calculateSheet', 'file.exportCsv path=a06_s2.csv',
     'sheet.activate sheet="Trang 1"', 'file.exportCsv path=a06_s1.csv', 'formula.recalculate',
     'file.exportCsv path=a06_s1_f9.csv', 'sheet.activate sheet="Trang 2"', 'file.exportCsv path=a06_s2_f9.csv'],
     ["a06_s2.csv", "a06_s1.csv", "a06_s1_f9.csv", "a06_s2_f9.csv"]),
    # Chain going to the other sheet and back
    ("A07_cross_and_back", ['file.new', 'cell.set cell=A1 text=1'] + TWO +
     ['sheet.activate sheet="Trang 2"', 'cell.set cell=A1 text="=\'Trang 1\'!A1*10"',
      'sheet.activate sheet="Trang 1"', 'cell.set cell=B1 text="=\'Trang 2\'!A1+1"',
      'cell.set cell=C1 text="=B1*2"', 'formula.calculationMode mode=manual', 'cell.set cell=A1 text=3',
      'formulas.calculateSheet', 'file.exportCsv path=a07_s1.csv', 'sheet.activate sheet="Trang 2"',
      'file.exportCsv path=a07_s2.csv', 'formula.recalculate', 'file.exportCsv path=a07_s2_f9.csv',
      'sheet.activate sheet="Trang 1"', 'file.exportCsv path=a07_s1_f9.csv'],
     ["a07_s1.csv", "a07_s2.csv", "a07_s2_f9.csv", "a07_s1_f9.csv"]),
    # Circular reference, iteration off
    ("A08_circular_iter_off", ['file.new', 'cell.set cell=D1 text=1', 'cell.set cell=A1 text="=B1+D1"',
     'cell.set cell=B1 text="=A1"', 'cell.set cell=C1 text="=D1*5"', 'formula.calculationMode mode=manual',
     'cell.set cell=D1 text=2', 'formulas.calculateSheet', 'file.exportCsv path=a08.csv',
     'formula.recalculate', 'file.exportCsv path=a08_f9.csv'], ["a08.csv", "a08_f9.csv"]),
    # Circular reference, iteration on (CALC-09 known on main)
    ("A09_circular_iter_on", ['file.new', 'formulas.calculationOptions iterative=true maxIterations=100 maxChange=0.001',
     'cell.set cell=A1 text="=1+B1*0,5"', 'cell.set cell=B1 text="=A1"', 'cell.set cell=C1 text=5',
     'cell.set cell=D1 text="=C1*2"', 'formula.calculationMode mode=manual', 'cell.set cell=C1 text=6',
     'formulas.calculateSheet', 'file.exportCsv path=a09.csv', 'formula.recalculate',
     'file.exportCsv path=a09_f9.csv'], ["a09.csv", "a09_f9.csv"]),
    # Volatile: RAND recomputed; NOW consistent with F9
    ("A10_volatile", ['file.new', 'cell.set cell=A1 text="=RAND()"', 'cell.set cell=B1 text="=A1*0+1"',
     'cell.set cell=C1 text="=HOUR(NOW())"', 'cell.set cell=D1 text="=TODAY()"',
     'formula.calculationMode mode=manual', 'file.exportCsv path=a10_0.csv', 'formulas.calculateSheet',
     'file.exportCsv path=a10_1.csv', 'formulas.calculateSheet', 'file.exportCsv path=a10_2.csv',
     'formula.recalculate', 'file.exportCsv path=a10_f9.csv'],
     ["a10_0.csv", "a10_1.csv", "a10_2.csv", "a10_f9.csv"]),
    # Undo after calculateSheet
    ("A11_undo", CHAIN + ['formula.calculationMode mode=manual', 'cell.set cell=A1 text=3',
     'formulas.calculateSheet', 'file.exportCsv path=a11_calc.csv', 'history.undo',
     'file.exportCsv path=a11_undo1.csv', 'formulas.calculateSheet', 'file.exportCsv path=a11_recalc.csv',
     'history.redo', 'file.exportCsv path=a11_redo.csv', 'formulas.calculateSheet',
     'file.exportCsv path=a11_redo_calc.csv'],
     ["a11_calc.csv", "a11_undo1.csv", "a11_recalc.csv", "a11_redo.csv", "a11_redo_calc.csv"]),
    # Undo control with F9
    ("A12_undo_f9", CHAIN + ['formula.calculationMode mode=manual', 'cell.set cell=A1 text=3',
     'formula.recalculate', 'history.undo', 'file.exportCsv path=a12_undo.csv', 'formula.recalculate',
     'file.exportCsv path=a12_recalc.csv'], ["a12_undo.csv", "a12_recalc.csv"]),
    # Auto mode unaffected
    ("A13_auto_mode", CHAIN + ['formulas.calculateSheet', 'file.exportCsv path=a13_0.csv',
     'cell.set cell=A1 text=5', 'file.exportCsv path=a13_1.csv', 'formulas.calculateSheet',
     'file.exportCsv path=a13_2.csv'], ["a13_0.csv", "a13_1.csv", "a13_2.csv"]),
    # Formula entered while manual
    ("A14_formula_entered_in_manual", CHAIN + ['formula.calculationMode mode=manual',
     'cell.set cell=D1 text="=C1*2"', 'cell.set cell=A1 text=3', 'formulas.calculateSheet',
     'file.exportCsv path=a14.csv'], ["a14.csv"]),
    # Names, LAMBDA name, INDIRECT, 3-D ref
    ("A15_names_indirect_3d", CHAIN + TWO + ['sheet.activate sheet="Trang 2"', 'cell.set cell=A1 text=100',
     'sheet.activate sheet="Trang 1"', 'formula.defineName name=HeSo definition="=\'Trang 1\'!$A$1*2"',
     'formula.defineName name=Gap definition="=LAMBDA(x;x*3)"', 'cell.set cell=A2 text="=HeSo+1"',
     'cell.set cell=B2 text="=Gap(B1)"', 'cell.set cell=C2 text="=INDIRECT(\\"C1\\")"',
     'cell.set cell=D2 text="=SUM(\'Trang 1:Trang 2\'!A1)"', 'cell.set cell=E2 text="=LET(v;B1;v+C1)"',
     'formula.calculationMode mode=manual', 'cell.set cell=A1 text=3', 'formulas.calculateSheet',
     'file.exportCsv path=a15.csv', 'formula.recalculate', 'file.exportCsv path=a15_f9.csv'],
     ["a15.csv", "a15_f9.csv"]),
    # Back to auto after a partial calculation refreshes all sheets
    ("A16_back_to_auto", CHAIN + TWO + ['sheet.activate sheet="Trang 2"', 'cell.set cell=A1 text="=\'Trang 1\'!C1+1"',
     'sheet.activate sheet="Trang 1"', 'formula.calculationMode mode=manual', 'cell.set cell=A1 text=3',
     'formulas.calculateSheet', 'formula.calculationMode mode=automatic', 'file.exportCsv path=a16_s1.csv',
     'sheet.activate sheet="Trang 2"', 'file.exportCsv path=a16_s2.csv'], ["a16_s1.csv", "a16_s2.csv"]),
    # Save/reopen after calculateSheet
    ("A17_save_reopen", CHAIN + ['formula.calculationMode mode=manual', 'cell.set cell=A1 text=3',
     'formulas.calculateSheet', 'file.saveAs path=a17.xlsx', 'file.open path=a17.xlsx',
     'file.exportCsv path=a17.csv'], ["a17.xlsx", "a17.csv"]),
    # Errors propagate in order; text/booleans
    ("A18_errors_and_types", ['file.new', 'cell.set cell=A1 text=1', 'cell.set cell=B1 text="=1/(A1-1)"',
     'cell.set cell=C1 text="=IFERROR(B1;-1)"', 'cell.set cell=D1 text="=IF(C1>0;\\"duong\\";\\"am\\")"',
     'formula.calculationMode mode=manual', 'cell.set cell=A1 text=2', 'formulas.calculateSheet',
     'file.exportCsv path=a18.csv'], ["a18.csv"]),
]
