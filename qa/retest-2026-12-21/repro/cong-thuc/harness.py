import subprocess, os, json, csv, sys, io
Q = r"<WORK>\qa-formulas"
EXE = r"<WORK>\bin\vietcell-cli.exe"
env = dict(os.environ, VIETCELL_RECOVERY_DIR=os.path.join(Q, "rec"))

def q(s):
    return '"' + s.replace('\\', '\\\\').replace('"', '\\"') + '"'

def run(lines, timeout=60):
    src = "\n".join(lines) + "\n"
    try:
        p = subprocess.run([EXE, "script", "--json"], input=src.encode("utf-8"), capture_output=True, env=env, timeout=timeout, cwd=Q)
    except subprocess.TimeoutExpired:
        return None, "TIMEOUT"
    out = p.stdout.decode("utf-8", "replace")
    res = []
    for ln in out.splitlines():
        try: res.append(json.loads(ln))
        except Exception: res.append({"RAW": ln})
    return res, p.stderr.decode("utf-8", "replace") + f" rc={p.returncode}"

def read_csv(path, delim=";"):
    with open(os.path.join(Q, path), encoding="utf-8-sig", newline="") as f:
        return list(csv.reader(f, delimiter=delim))

def runv(lines, timeout=60):
    """run and print non-'done' results with their line"""
    res, err = run(lines, timeout)
    if res is None:
        print("TIMEOUT"); return res
    for i, r in enumerate(res):
        if r.get("status") != "done":
            print("  L%d %s -> %s" % (i, lines[i][:90], json.dumps(r, ensure_ascii=False)[:400]))
    if len(res) < len([l for l in lines if l.strip() and not l.startswith('#')]):
        print("  (stopped after %d results) %s" % (len(res), err))
    return res
