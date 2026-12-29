NFD_MA = 'Ma\u0301'
NFC_MA = 'M\u00e1'
BASE = ['cell.set cell=A1 text="Má"', 'cell.set cell=A2 text="Mà"', 'cell.set cell=A3 text="Ma"']
EXPORT = 'file.exportCsv path="{CSV}"'
CASES = []
# edit.find landing cell: n finds from A1, then home.clear clears the landed cell; CSV shows which.
for n in (1, 2, 3, 4):
    CASES.append((f'20-find-lands-{n}', BASE + ['selection.set cell=A1'] + ['edit.find query=Ma'] * n + ['home.clear', EXPORT]))
CASES.append(('21-find-lands-opt-in-1', BASE + ['selection.set cell=A3', 'edit.find query=Ma ignoreAccents=true', 'home.clear', EXPORT]))
CASES.append(('21-find-lands-opt-in-2', BASE + ['selection.set cell=A3'] + ['edit.find query=Ma ignoreAccents=true'] * 2 + ['home.clear', EXPORT]))
# no match: each failing command last
CASES.append(('22-nomatch-find', ['cell.set cell=A1 text="Má"', 'cell.set cell=A2 text="Mà"', EXPORT, 'edit.find query=Ma']))
CASES.append(('22-nomatch-replace', ['cell.set cell=A1 text="Má"', 'cell.set cell=A2 text="Mà"', EXPORT, 'edit.replace query=Ma replacement=Bo']))
# NFD cell
CASES.append(('23-nfd-cell-default-replace', ['cell.set cell=A1 text="' + NFD_MA + '"', 'cell.set cell=A2 text="Ma"',
              'edit.findAll query=Ma ignoreAccents=false', 'edit.replace query=Ma replacement=Bo', EXPORT]))
CASES.append(('23-nfd-cell-explicit-false-replace', ['cell.set cell=A1 text="' + NFD_MA + '"', 'cell.set cell=A2 text="Ma"',
              'edit.replace query=Ma replacement=Bo ignoreAccents=false', EXPORT]))
CASES.append(('23-nfd-cell-find', ['cell.set cell=A1 text="' + NFD_MA + '"', 'cell.set cell=A2 text="Ma"',
              'selection.set cell=A2', 'edit.find query=Ma', 'home.clear', EXPORT]))
CASES.append(('23-nfd-cell-exact-len', ['cell.set cell=A1 text="' + NFD_MA + '"', 'cell.set cell=A2 text="' + NFC_MA + '"',
              'cell.set cell=B1 text="=EXACT(A1;A2)"', 'cell.set cell=B2 text="=LEN(A1)"', EXPORT]))
# NFD query vs NFC cells
CASES.append(('24-nfd-query-replace', BASE + [EXPORT, 'edit.replace query=' + NFD_MA + ' replacement=Bo']))
CASES.append(('24-nfd-query-opt-in', BASE + ['edit.findAll query=' + NFD_MA + ' ignoreAccents=true']))
# formulas (vi locale uses ; as separator)
CASES.append(('25-formula', ['cell.set cell=A1 text="=\\"Má\\""', 'cell.set cell=A2 text="=CONCAT(\\"M\\";\\"a\\")"',
              'cell.set cell=A3 text="Ma"', 'cell.set cell=A4 text="=LOWER(\\"MÀ\\")"',
              'edit.findAll query=Ma', 'edit.findAll query=Ma ignoreAccents=true',
              'edit.findAll query=Ma searchFormulas=true', 'edit.findAll query=Ma searchFormulas=true ignoreAccents=true',
              'edit.findAll query=Má searchFormulas=true', 'edit.findAll query=CONCAT searchFormulas=true',
              'edit.replace query=Ma replacement=Bo', EXPORT]))
# lookups after opt-in
CASES.append(('26-lookup-after-opt-in', BASE + ['cell.set cell=B1 text=10', 'cell.set cell=B2 text=20', 'cell.set cell=B3 text=30',
              'edit.findAll query=Ma ignoreAccents=true', 'edit.replace query=Zz replacement=Zz ignoreAccents=true range=D9:D9',
              'cell.set cell=C1 text="=MATCH(\\"Ma\\";A1:A3;0)"', 'cell.set cell=C2 text="=VLOOKUP(\\"Ma\\";A1:B3;2;FALSE)"',
              'cell.set cell=C3 text="=COUNTIF(A1:A3;\\"Ma\\")"', 'cell.set cell=C4 text="=XLOOKUP(\\"Ma\\";A1:A3;B1:B3)"',
              'edit.findAll query=Ma range=A1:A3', EXPORT]))
CASES.append(('26b-lookup-after-opt-in-find', BASE + ['cell.set cell=B1 text=10', 'cell.set cell=B2 text=20', 'cell.set cell=B3 text=30',
              'edit.findAll query=Ma ignoreAccents=true',
              'cell.set cell=C1 text="=MATCH(\\"Ma\\";A1:A3;0)"', 'cell.set cell=C2 text="=VLOOKUP(\\"Ma\\";A1:B3;2;FALSE)"',
              'cell.set cell=C3 text="=COUNTIF(A1:A3;\\"Ma\\")"', 'cell.set cell=C4 text="=XLOOKUP(\\"Ma\\";A1:A3;B1:B3)"',
              'edit.findAll query=Ma range=A1:A3', EXPORT]))
# range
CASES.append(('27-range', BASE + ['cell.set cell=A4 text="Ma"',
              'edit.findAll query=Ma range=A1:A3', 'edit.findAll query=Ma range=A1:A2 ignoreAccents=true',
              'edit.replace query=Ma replacement=Bo range=A2:A3', 'file.exportCsv path="{CSV}.r1.csv"',
              'history.undo', 'file.exportCsv path="{CSV}.r2.csv"',
              'edit.replace query=Ma replacement=Bo range=A1:A2 ignoreAccents=true', EXPORT,
              'edit.findAll query=Ma range=A1:A2']))
# replace that would create an equal-diacritic overlap; replacement containing diacritics
CASES.append(('28-replacement-with-diacritics', BASE + ['edit.replace query=Ma replacement=Mã', EXPORT]))
