"""Chạy từng kịch bản .vcs qua vietcell-cli script --json; lưu JSONL + CSV trong out/<tên>/."""
import os, subprocess, sys, time, glob
exe, scripts, out = sys.argv[1], sys.argv[2], sys.argv[3]
only = sys.argv[4:] 
for path in sorted(glob.glob(os.path.join(scripts, "*.vcs"))):
    name = os.path.splitext(os.path.basename(path))[0]
    if only and name not in only:
        continue
    d = os.path.join(out, name)
    os.makedirs(d, exist_ok=True)
    with open(path, "rb") as f:
        data = f.read()
    t0 = time.perf_counter()
    p = subprocess.run([exe, "script", "--json"], input=data, cwd=d, capture_output=True, timeout=900)
    dt = time.perf_counter() - t0
    with open(os.path.join(d, name + ".jsonl"), "wb") as f:
        f.write(p.stdout)
    if p.stderr:
        with open(os.path.join(d, name + ".stderr.txt"), "wb") as f:
            f.write(p.stderr)
    with open(os.path.join(d, "exit.txt"), "w") as f:
        f.write(f"exit={p.returncode} seconds={dt:.2f}\n")
    sys.stdout.buffer.write(f"{name}: exit={p.returncode} {dt:.2f}s\n".encode("utf-8"))
