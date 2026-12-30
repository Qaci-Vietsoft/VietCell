def s(c, t): return f'cell.set cell={c} text="{t}"'
CASES = [("B28_text_inside_input_obs", [s("A1","5"), s("A2","abc"), s("A3","9"), 'analysis.describe range=A1:A3 destination=C1', 'file.exportCsv path=out.csv'])]
