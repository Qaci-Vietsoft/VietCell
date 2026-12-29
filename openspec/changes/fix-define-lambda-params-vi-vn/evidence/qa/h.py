"""Tiny black-box harness: h.py <exe> <workdir> <cases.py>  -> prints JSON lines per case."""
import subprocess, os, json, csv, sys, importlib.util
sys.stdout.reconfigure(encoding="utf-8")

EXE, W, CASES = sys.argv[1], sys.argv[2], sys.argv[3]
os.makedirs(W, exist_ok=True)
env = dict(os.environ, VIETCELL_RECOVERY_DIR=os.path.join(W, "rec"))


def run(lines, timeout=120):
    src = "\n".join(lines) + "\n"
    p = subprocess.run([EXE, "script", "--json"], input=src.encode("utf-8"),
                       capture_output=True, env=env, timeout=timeout, cwd=W)
    out = []
    for ln in p.stdout.decode("utf-8", "replace").splitlines():
        try:
            out.append(json.loads(ln))
        except Exception:
            out.append({"RAW": ln})
    return out, p.stderr.decode("utf-8", "replace").strip(), p.returncode


def csvrows(name, delim=";"):
    path = os.path.join(W, name)
    if not os.path.exists(path):
        return None
    with open(path, encoding="utf-8-sig", newline="") as f:
        return [r for r in csv.reader(f, delimiter=delim)]


spec = importlib.util.spec_from_file_location("cases", CASES)
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)
for name, lines, files in mod.CASES:
    for f in files:
        try:
            os.remove(os.path.join(W, f))
        except FileNotFoundError:
            pass
    res, err, rc = run(lines)
    bad = []
    cmdlines = [l for l in lines if l.strip() and not l.startswith("#")]
    for i, r in enumerate(res):
        ln = cmdlines[i] if i < len(cmdlines) else "?"
        st = r.get("status", "RAW")
        ws = [w for w in r.get("warnings", []) if not w.startswith("Đã dùng mặc định")]
        if not st.startswith("done"):
            bad.append({"line": ln, "res": r})
        elif ln.split()[0] in ("formulas.calculateSheet", "file.exportCsv", "history.undo", "history.redo",
                               "formulas.defineLambda", "formula.defineName", "formulas.listNames", "file.open", "formulas.watchWindow", "cell.set", "formulas.calculationOptions") or st == "done-with-text" and "listNames" in ln:
            bad.append({"line": ln[:60], "st": st, "text": r.get("text", "")[:300], "w": [w[:160] for w in ws]})
    print(json.dumps({"case": name, "rc": rc, "n_res": len(res), "n_cmd": len(cmdlines),
                      "not_done": bad, "csv": {f: csvrows(f) for f in files if f.endswith(".csv")},
                      "stderr": err[:300]}, ensure_ascii=False))
