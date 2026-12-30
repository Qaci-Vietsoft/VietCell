NFD_MA = 'Ma\u0301'      # "Má" decomposed
NFC_MA = 'M\u00e1'       # "Má" precomposed

BASE = ['cell.set cell=A1 text="Má"', 'cell.set cell=A2 text="Mà"', 'cell.set cell=A3 text="Ma"']
EXPORT = 'file.exportCsv path="{CSV}"'

CASES = [
    # 1. EDIT-04 repro exactly as in qa/retest-2026-12-21/repro/chinh-sua/repro-EDIT-04.txt
    ('01-repro-EDIT-04', BASE + ['edit.find query=Ma', 'edit.findAll query=Ma',
                                 'edit.replace query=Ma replacement=Bo', EXPORT]),
    # 2. default find: four successive finds should all land on A3
    ('02-find-default-x4', BASE + ['selection.set cell=A1'] + ['edit.find query=Ma'] * 4),
    # 3. explicit false must equal omitted
    ('03-explicit-false', BASE + ['edit.find query=Ma ignoreAccents=false', 'edit.findAll query=Ma ignoreAccents=false',
                                  'edit.replace query=Ma replacement=Bo ignoreAccents=false', EXPORT]),
    # 4. opt-in finds all three; replace all three; one undo restores all
    ('04-opt-in-true', BASE + ['edit.find query=Ma ignoreAccents=true', 'edit.findAll query=Ma ignoreAccents=true',
                               'edit.replace query=Ma replacement=Bo ignoreAccents=true', 'file.exportCsv path="{CSV}.after.csv"',
                               'history.undo', EXPORT]),
    # 5. default replace with two exact matches, one undo restores both
    ('05-default-replace-undo', BASE + ['cell.set cell=A4 text="Ma"', 'cell.set cell=A5 text="Ma Má"',
                                        'edit.replace query=Ma replacement=Bo', 'file.exportCsv path="{CSV}.after.csv"',
                                        'history.undo', EXPORT]),
    # 6. no match under default
    ('06-default-no-match', ['cell.set cell=A1 text="Má"', 'cell.set cell=A2 text="Mà"',
                             'edit.findAll query=Ma', 'edit.find query=Ma', 'edit.replace query=Ma replacement=Bo', EXPORT]),
    # 7. case differences
    ('07-case', ['cell.set cell=A1 text="Ma"', 'cell.set cell=A2 text="MA"', 'cell.set cell=A3 text="ma"',
                 'cell.set cell=A4 text="Má"', 'cell.set cell=A5 text="MÁ"', 'cell.set cell=A6 text="má"',
                 'edit.findAll query=ma', 'edit.findAll query=MA', 'edit.findAll query=MÁ', 'edit.findAll query=má',
                 'edit.findAll query=ma ignoreAccents=true', 'edit.replace query=MA replacement=Bo', EXPORT]),
    # 8. đ/Đ
    ('08-d-stroke', ['cell.set cell=A1 text="Đỗ"', 'cell.set cell=A2 text="Đo"', 'cell.set cell=A3 text="Do"',
                     'cell.set cell=A4 text="đỗ"', 'cell.set cell=A5 text="ĐỖ"',
                     'edit.findAll query=Do', 'edit.findAll query=đỗ', 'edit.findAll query=Đo',
                     'edit.findAll query=do ignoreAccents=true', 'edit.replace query=Do replacement=X', EXPORT]),
    # 9. NFD cell / NFC query and vice versa
    ('09-nfd-cell', ['cell.set cell=A1 text="' + NFD_MA + '"', 'cell.set cell=A2 text="Ma"', 'file.exportCsv path="{CSV}.set.csv"',
                     'edit.findAll query=Ma', 'edit.findAll query=' + NFC_MA, 'edit.findAll query=' + NFD_MA,
                     'edit.replace query=Ma replacement=Bo', EXPORT]),
    ('10-nfd-query', BASE + ['edit.findAll query=' + NFD_MA, 'edit.find query=' + NFD_MA,
                             'edit.replace query=' + NFD_MA + ' replacement=Bo', EXPORT]),
    # 11. formulas: text result "Má" from a formula; formula text containing Ma
    ('11-formula', ['cell.set cell=A1 text="=\\"Má\\""', 'cell.set cell=A2 text="=CONCAT(\\"M\\",\\"a\\")"',
                    'cell.set cell=A3 text="Ma"',
                    'cell.set cell=B1 text="=MATCH(\\"Ma\\",A1:A3,0)"',
                    'edit.findAll query=Ma', 'edit.findAll query=Ma ignoreAccents=true',
                    'edit.findAll query=Má', 'edit.findAll query=Ma searchFormulas=true',
                    'edit.findAll query=Ma searchFormulas=true ignoreAccents=true',
                    'edit.findAll query=Má searchFormulas=true',
                    'edit.findAll query=CONCAT searchFormulas=true',
                    'edit.replace query=Ma replacement=Bo', EXPORT]),
    # 12. lookups after an opt-in find stay diacritic-sensitive
    ('12-lookup-after-opt-in', BASE + ['cell.set cell=B1 text=10', 'cell.set cell=B2 text=20', 'cell.set cell=B3 text=30',
                                       'edit.findAll query=Ma ignoreAccents=true',
                                       'cell.set cell=C1 text="=MATCH(\\"Ma\\",A1:A3,0)"',
                                       'cell.set cell=C2 text="=VLOOKUP(\\"Ma\\",A1:B3,2,FALSE)"',
                                       'cell.set cell=C3 text="=COUNTIF(A1:A3,\\"Ma\\")"',
                                       'edit.findAll query=Ma', EXPORT]),
    # 13. range parameter
    ('13-range', BASE + ['cell.set cell=A4 text="Ma"',
                         'edit.findAll query=Ma range=A1:A3', 'edit.findAll query=Ma range=A1:A2',
                         'edit.replace query=Ma replacement=Bo range=A2:A3', 'file.exportCsv path="{CSV}.r1.csv"',
                         'history.undo', 'edit.replace query=Ma replacement=Bo range=A1:A2 ignoreAccents=true', EXPORT]),
]
