# Harness QA hộp đen cho RT-X-03: chạy vietcell-cli script --json và đọc CSV xuất.
# Chạy: python -I harness.py <exe> <workdir>   (được import bởi probe.py)
import subprocess, os, json, csv


class Cli:
    def __init__(self, exe, work):
        self.exe = exe
        self.work = work
        os.makedirs(work, exist_ok=True)
        self.env = dict(os.environ, VIETCELL_RECOVERY_DIR=os.path.join(work, "rec"))

    def run(self, lines, timeout=120):
        src = "\n".join(lines) + "\n"
        p = subprocess.run([self.exe, "script", "--json"], input=src.encode("utf-8"),
                           capture_output=True, env=self.env, timeout=timeout, cwd=self.work)
        out = p.stdout.decode("utf-8", "replace")
        res = []
        for ln in out.splitlines():
            try:
                res.append(json.loads(ln))
            except Exception:
                res.append({"RAW": ln})
        return res, p.stderr.decode("utf-8", "replace"), p.returncode

    def csv(self, name, delim=";"):
        with open(os.path.join(self.work, name), encoding="utf-8-sig", newline="") as f:
            return list(csv.reader(f, delimiter=delim))


def q(s):
    return '"' + s.replace('\\', '\\\\').replace('"', '\\"') + '"'
