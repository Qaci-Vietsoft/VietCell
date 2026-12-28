"""Black-box CLI checks for RT-EDIT-04. Usage: python -I run_cases.py <cli.exe> <outdir> <cases.py>

Each case is a fresh `vietcell-cli script --json` process (UTF-8 bytes on stdin, isolated
recovery/LOCALAPPDATA/APPDATA). Final cell contents are read back through file.exportCsv.
Non-ASCII text is followed by its code points and whether it is NFC, so NFC/NFD is visible.
"""
import importlib.util, json, os, subprocess, sys, unicodedata

CLI, OUT, CASES = sys.argv[1], sys.argv[2], sys.argv[3]
WORK = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'work')
os.makedirs(OUT, exist_ok=True)
os.makedirs(WORK, exist_ok=True)
spec = importlib.util.spec_from_file_location('cases', CASES)
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)


def env():
    e = dict(os.environ, VIETCELL_RECOVERY_DIR=os.path.join(WORK, 'recovery'),
             LOCALAPPDATA=os.path.join(WORK, 'localappdata'), APPDATA=os.path.join(WORK, 'appdata'))
    for k in ('VIETCELL_RECOVERY_DIR', 'LOCALAPPDATA', 'APPDATA'):
        os.makedirs(e[k], exist_ok=True)
    return e


def show(s, cps=True):
    if not cps or all(ord(c) < 128 for c in s):
        return s
    return s + '  [' + ' '.join('U+%04X' % ord(c) for c in s if ord(c) >= 128) + \
        ('  NFC' if unicodedata.is_normalized('NFC', s) else '  NOT-NFC') + ']'


log = []
for name, lines in mod.CASES:
    for fn in os.listdir(WORK):
        if fn.startswith(name + '.csv'):
            os.remove(os.path.join(WORK, fn))
    csv = os.path.join(WORK, name + '.csv').replace('\\', '/')
    script = '\n'.join(['file.new'] + [l.replace('{CSV}', csv) for l in lines]) + '\n'
    p = subprocess.run([CLI, 'script', '--json'], input=script.encode('utf-8'), capture_output=True,
                       timeout=120, env=env(), cwd=WORK)
    log.append('=' * 78)
    log.append(f'CASE {name}   exit={p.returncode}')
    log.append('--- script / outcome (one JSON outcome per script line; script stops at the first failed line)')
    outs = [l for l in p.stdout.decode('utf-8', 'replace').splitlines() if l.strip()]
    for i, l in enumerate(script.splitlines()):
        log.append('> ' + show(l.replace(WORK.replace('\\', '/'), '<work>')))
        if i < len(outs):
            try:
                o = json.loads(outs[i])
                log.append('  < ' + json.dumps(o, ensure_ascii=False))
            except ValueError:
                log.append('  < RAW ' + outs[i])
        else:
            log.append('  < (no outcome: not run)')
    for extra in outs[len(script.splitlines()):]:
        log.append('  < EXTRA ' + extra)
    err = p.stderr.decode('utf-8', 'replace').strip()
    if err:
        log.append('--- stderr')
        log += err.splitlines()
    for fn in sorted(os.listdir(WORK)):
        if not fn.startswith(name + '.csv'):
            continue
        log.append(f'--- exported {fn}')
        txt = open(os.path.join(WORK, fn), 'rb').read().decode('utf-8-sig', 'replace')
        log += ['    ' + show(l) for l in txt.splitlines()]
log.append('')
out = os.path.join(OUT, os.path.splitext(os.path.basename(CASES))[0] + '.log')
with open(out, 'w', encoding='utf-8', newline='\n') as f:
    f.write('\n'.join(log))
print(out)
