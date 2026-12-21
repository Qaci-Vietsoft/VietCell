"""Run every registered VietCell command once, in its own CLI process, against a populated workbook.

Flags panics, timeouts, crashes and non-JSON output. Parameter-validation failures are recorded but
are not defects by themselves.
"""
import json, os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
# VC_CLI: path to vietcell-cli.exe; VC_CMDS: output of `vietcell-cli list --json`; VC_WORK: scratch folder.
CLI = os.environ.get('VC_CLI', os.path.join(HERE, '..', 'bin', 'vietcell-cli.exe'))
CMDS = json.load(open(os.environ.get('VC_CMDS', os.path.join(HERE, '..', 'cmds.json')), encoding='utf-8'))
WORK = os.environ.get('VC_WORK', os.path.join(HERE, 'work'))
os.makedirs(WORK, exist_ok=True)
PNG = os.path.join(WORK, 'img.png')
if not os.path.exists(PNG):
    from PIL import Image
    Image.new('RGB', (8, 8), (8, 119, 77)).save(PNG)

SETUP = [
    'file.new',
    'cell.set cell=A1 text="Họ tên"', 'cell.set cell=B1 text="Điểm"', 'cell.set cell=C1 text="Lớp"', 'cell.set cell=D1 text="Ngày"',
]
for r, (n, s, c) in enumerate([("Nguyễn An", "8,5", "10A"), ("Trần Bình", "7", "10B"), ("Lê Cường", "9,25", "10A"),
                               ("Phạm Dũng", "6", "10B"), ("Võ Hà", "5,5", "10A"), ("Đặng Khánh", "9", "10C")], start=2):
    SETUP += [f'cell.set cell=A{r} text="{n}"', f'cell.set cell=B{r} text={s}', f'cell.set cell=C{r} text={c}',
              f'cell.set cell=D{r} text={r}/12/2026']
SETUP += ['cell.set cell=E2 text="=B2*2"', 'cell.set cell=F1 text=5', 'selection.set cell=A1 range=A1:D7']

# Values for required parameters (by name, then by kind).
BY_NAME = {
    'range': 'A1:D7', 'cell': 'B2', 'sheet': 'Trang 1', 'name': 'TenThu', 'id': '1', 'text': 'abc',
    'at': 'H2', 'source': 'A1:D7', 'query': 'An', 'kind': 'greaterThan', 'colour': '08774D', 'values': '1;2;3',
    'column': 'B', 'from': 'A1', 'to': 'B1', 'formula': '=B2>7', 'description': 'tổng cột B', 'sources': 'A1:B7',
    'locale': 'vi-VN', 'keys': 'B', 'reference': 'B2', 'replacement': 'Bình', 'template': 'gradebook',
    'mode': 'automatic', 'body': 'Ghi chú thử', 'font': 'Be Vietnam Pro', 'size': '12', 'code': '0.00',
    'angle': '45', 'url': 'https://example.com', 'symbol': '²', 'label': 'Nhãn', 'destination': 'H10',
    'printer': 'Không có', 'word': 'Nguyễn', 'position': '1', 'state': 'hidden', 'value': '1',
    'objective': 'E2', 'variables': 'B2', 'style': 'TableStyleMedium2', 'zoom': '120', 'targetCell': 'E2',
    'targetValue': '18', 'changingCell': 'B2', 'cells': 'B2', 'provider': 'none', 'apiKey': 'x',
}
SKIP = {'assist.connect': 'needs network/API key', 'assist.formula.draft': 'needs AI provider',
        'print.submit': 'would print on a real printer', 'collab.share': 'may contact network'}


def path_for(cmd):
    ext = {'file.exportPdf': 'pdf', 'file.exportCsv': 'csv', 'file.exportOds': 'ods', 'file.importCsv': 'csv',
           'page.setBackground': 'png', 'object.insertImage': 'png'}.get(cmd, 'xlsx')
    if cmd in ('page.setBackground', 'object.insertImage'):
        return PNG
    if cmd in ('file.open', 'file.importCsv'):
        return os.path.join(WORK, 'seed.' + ('csv' if cmd == 'file.importCsv' else 'xlsx'))
    return os.path.join(WORK, f'out-{cmd}.{ext}')


def q(v):
    return '"' + str(v).replace('"', '\\"') + '"'


def line_for(c):
    parts = [c['id']]
    for p in c['params']:
        if not p['required']:
            continue
        v = path_for(c['id']) if p['name'] == 'path' else BY_NAME.get(p['name'], 'A1' if p['kind'] in ('cell', 'range') else '1')
        parts.append(f"{p['name']}={q(v)}")
    return ' '.join(parts)


def run(script, timeout=60):
    env = dict(os.environ, VIETCELL_RECOVERY_DIR=os.path.join(WORK, 'recovery'),
               LOCALAPPDATA=os.path.join(WORK, 'localappdata'), APPDATA=os.path.join(WORK, 'appdata'))
    for k in ('VIETCELL_RECOVERY_DIR', 'LOCALAPPDATA', 'APPDATA'):
        os.makedirs(env[k], exist_ok=True)
    t = time.time()
    try:
        p = subprocess.run([CLI, 'script', '--json'], input=script.encode('utf-8'), capture_output=True,
                           timeout=timeout, env=env, cwd=WORK)
        return p.returncode, p.stdout.decode('utf-8', 'replace'), p.stderr.decode('utf-8', 'replace'), time.time() - t
    except subprocess.TimeoutExpired:
        return None, '', 'TIMEOUT', time.time() - t


# Seed files for open/import.
run('\n'.join(SETUP + [f'file.saveAs path={q(os.path.join(WORK, "seed.xlsx"))}',
                       f'file.exportCsv path={q(os.path.join(WORK, "seed.csv"))}']) + '\n')

only = set(sys.argv[1:])
results = []
for c in CMDS:
    if only and c['id'] not in only:
        continue
    if c['id'] in SKIP:
        results.append({'id': c['id'], 'verdict': 'NOT RUN', 'detail': SKIP[c['id']]})
        continue
    line = line_for(c)
    code, out, err, secs = run('\n'.join(SETUP + [line, 'history.undo']) + '\n')
    lines = [l for l in out.splitlines() if l.strip()]
    parsed = []
    bad_json = False
    for l in lines:
        try:
            parsed.append(json.loads(l))
        except ValueError:
            bad_json = True
    setup_n = len(SETUP)
    target = parsed[setup_n] if len(parsed) > setup_n else None
    undo = parsed[setup_n + 1] if len(parsed) > setup_n + 1 else None
    text = json.dumps(target, ensure_ascii=False) if target else ''
    if code is None:
        verdict = 'TIMEOUT'
    elif target is None:
        verdict = 'CRASH' if code not in (0, 1) or not parsed else 'NO-RESULT'
    elif 'ngoài dự kiến' in text or 'panicked' in err:
        verdict = 'PANIC'
    elif bad_json:
        verdict = 'BAD-JSON'
    elif target.get('success'):
        verdict = 'OK'
    else:
        verdict = 'REJECTED'
    results.append({'id': c['id'], 'verdict': verdict, 'secs': round(secs, 1), 'exit': code, 'line': line,
                    'result': target, 'undo': undo, 'stderr': err[-400:]})
    print(f"{verdict:9} {secs:5.1f}s {c['id']}", flush=True)

json.dump(results, open(os.path.join(WORK, 'sweep-results.json' if not only else 'sweep-partial.json'), 'w',
                        encoding='utf-8'), ensure_ascii=False, indent=1)
