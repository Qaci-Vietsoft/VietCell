"""In dòng kết quả JSON của các lệnh không phải cell.set/probe, và vùng CSV khác rỗng (bỏ hàng trống)."""
import sys; sys.stdout.reconfigure(encoding="utf-8")
import os, sys, glob, json
scripts, out = sys.argv[1], sys.argv[2]
names = sys.argv[3:]
for name in names:
    lines = [l.rstrip("\n") for l in open(os.path.join(scripts, name + ".vcs"), encoding="utf-8") if l.strip()]
    res = open(os.path.join(out, name, name + ".jsonl"), encoding="utf-8").read().splitlines()
    print("#####", name, f"({len(lines)} lệnh, {len(res)} kết quả)")
    for i, (l, r) in enumerate(zip(lines, res)):
        if l.startswith("cell.set") or l.startswith("formula.recalc") or l.startswith("file.exportCsv"):
            if '"failed"' not in r and '"unsupported"' not in r: continue
        print(f"  [{i+1}] {l}\n      -> {r}")
    for c in sorted(glob.glob(os.path.join(out, name, "*.csv"))):
        print("  --", os.path.basename(c))
        for ln in open(c, encoding="utf-8-sig"):
            if ln.replace('"', '').replace(';', '').strip():
                print("    ", ln.rstrip())
