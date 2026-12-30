"""h.py <exe> <workdir> <cases.py> [filter]: run each case in a fresh CLI session, print a compact log."""
import subprocess, os, json, csv, sys, importlib.util
sys.stdout.reconfigure(encoding="utf-8", newline="\n")
EXE, W, CASES = sys.argv[1], os.path.abspath(sys.argv[2]), sys.argv[3]
FILT = sys.argv[4] if len(sys.argv) > 4 else ""
os.makedirs(W, exist_ok=True)
env = dict(os.environ, VIETCELL_RECOVERY_DIR=os.path.join(W, "rec"))
spec = importlib.util.spec_from_file_location("cases", CASES)
mod = importlib.util.module_from_spec(spec); spec.loader.exec_module(mod)
for name, lines in mod.CASES:
    if FILT and FILT not in name:
        continue
    for f in os.listdir(W):
        if f.endswith(".csv"):
            os.remove(os.path.join(W, f))
    src = "\n".join(lines) + "\n"
    p = subprocess.run([EXE, "script", "--json"], input=src.encode("utf-8"), capture_output=True, env=env, timeout=300, cwd=W)
    print(f"### {name}  rc={p.returncode}")
    cmds = [l for l in lines if l.strip() and not l.startswith("#")]
    outs = p.stdout.decode("utf-8", "replace").splitlines()
    for i, ln in enumerate(outs):
        try:
            r = json.loads(ln)
        except Exception:
            print("  RAW", ln); continue
        c = cmds[i] if i < len(cmds) else "?"
        verb = c.split()[0]
        ws = [w for w in r.get("warnings", []) if not w.startswith("Đã dùng mặc định")]
        if verb in ("cell.set", "selection.set", "sheet.add", "sheet.activate", "file.exportCsv", "home.bold") and r.get("status") == "done" and not ws:
            continue
        if verb == "file.exportCsv" and r.get("success"):
            continue
        print(f"  > {c}")
        if verb in ("data.consolidate", "analysis.describe"):
            ws = r.get("warnings", [])
        print(f"    {r.get('status')} success={r.get('success')} | {r.get('text')}" + (f" | W={ws}" if ws else ""))
    err = p.stderr.decode("utf-8", "replace").strip()
    if err:
        print("  STDERR", err[:400])
    for f in sorted(os.listdir(W)):
        if f.endswith(".csv"):
            with open(os.path.join(W, f), encoding="utf-8-sig", newline="") as fh:
                rows = [r for r in csv.reader(fh, delimiter=";")]
            print(f"  [{f}]")
            for r in rows:
                print("   ", " | ".join(r))
