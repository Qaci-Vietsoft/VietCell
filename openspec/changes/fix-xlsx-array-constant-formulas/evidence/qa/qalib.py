"""Black-box QA helpers: drive vietcell-cli script --json, inspect saved XLSX."""
import json, os, re, subprocess, sys, zipfile, warnings
from pathlib import Path
warnings.filterwarnings("ignore")
import openpyxl

HERE = Path(__file__).resolve().parent
OUT = HERE / "out" / os.environ.get("QA_OUT", "misc"); OUT.mkdir(parents=True, exist_ok=True)
for _f in OUT.glob("*"):
    if _f.suffix in (".xlsx", ".csv"): _f.unlink()
ENV = dict(os.environ, LOCALAPPDATA=str(HERE / "lad"))
CLI = None; LOG = None; COUNTS = {"PASS": 0, "FAIL": 0, "NOTE": 0}

def setup(cli, logname):
    global CLI, LOG
    CLI = str(HERE / cli); LOG = OUT / logname
    LOG.write_text("", encoding="utf-8")

def P(name): return (OUT / name).as_posix()

def run(label, lines):
    script = "\n".join(lines) + "\n"
    proc = subprocess.run([CLI, "script", "--json"], input=script.encode("utf-8"),
                          capture_output=True, env=ENV, timeout=600)
    text = proc.stdout.decode("utf-8", "replace")
    res = []
    for ln in text.splitlines():
        ln = ln.strip()
        if ln.startswith("{"):
            try: res.append(json.loads(ln))
            except json.JSONDecodeError: res.append({"raw": ln})
    with LOG.open("a", encoding="utf-8", newline="\n") as f:
        f.write(f"\n### {label}\n")
        for i, l in enumerate(lines):
            f.write(f"> {l}\n")
            if i < len(res): f.write(f"  < {json.dumps(res[i], ensure_ascii=False)}\n")
        for r in res[len(lines):]: f.write(f"  < (extra) {json.dumps(r, ensure_ascii=False)}\n")
        if proc.stderr: f.write("  stderr: " + proc.stderr.decode("utf-8", "replace")[:3000] + "\n")
    return res

def ok(r): return bool(r) and bool(r.get("success"))

def check(label, cond, detail=""):
    tag = "PASS" if cond else "FAIL"; COUNTS[tag] += 1
    msg = f"[{tag}] {label}" + (f" -- {detail}" if detail else "")
    print(msg)
    with LOG.open("a", encoding="utf-8", newline="\n") as f: f.write(msg + "\n")
    return cond

def note(label, detail=""):
    COUNTS["NOTE"] += 1
    msg = f"[NOTE] {label}" + (f" -- {detail}" if detail else "")
    print(msg)
    with LOG.open("a", encoding="utf-8", newline="\n") as f: f.write(msg + "\n")

def norm(f):
    if f is None: return None
    s = str(f)
    if hasattr(f, "text"): s = f.text
    return s.lstrip("=").replace("$", "").replace("'", "").replace(" ", "").upper().replace("_XLFN.", "")

class Snap:
    def __init__(self, path):
        self.path = path
        self.missing = not Path(path).exists()
        if self.missing:
            note("snapshot missing (script stopped earlier)", path)
            return
        self.wf = openpyxl.load_workbook(path, data_only=False)
        self.wv = openpyxl.load_workbook(path, data_only=True)
        self.z = zipfile.ZipFile(path)
    def __getattribute__(self, name):
        if name not in ("missing", "path", "__dict__", "__class__") and object.__getattribute__(self, "__dict__").get("missing"):
            if name in ("names", "threaded"): return lambda *a, **k: {}
            if name in ("files",): return lambda *a, **k: []
            if not name.startswith("_"): return lambda *a, **k: "<missing>"
        return object.__getattribute__(self, name)
    def ws(self, sheet=None, v=False):
        wb = self.wv if v else self.wf
        return wb[sheet] if sheet else wb.worksheets[0]
    def f(self, ref, sheet=None):
        x = self.ws(sheet)[ref].value
        if hasattr(x, "text"): x = x.text
        return x
    def v(self, ref, sheet=None): return self.ws(sheet, True)[ref].value
    def note(self, ref, sheet=None):
        c = self.ws(sheet)[ref].comment
        return c.text if c else None
    def link(self, ref, sheet=None):
        h = self.ws(sheet)[ref].hyperlink
        return (h.target or h.location) if h else None
    def bold(self, ref, sheet=None): return bool(self.ws(sheet)[ref].font.b)
    def names(self):
        return {n: str(d.attr_text) for n, d in self.wf.defined_names.items()}
    def files(self): return self.z.namelist()
    def raw(self, name): return self.z.read(name).decode("utf-8")
    def threaded(self):
        out = {}
        nm = self.names().get("_vc_threads")
        if nm:
            try:
                for t in json.loads(nm):
                    out.setdefault(t.get("sheet"), []).append(t.get("cell"))
            except Exception as e:
                out["_err"] = [str(e)]
        for n in self.files():
            if "threadedComment" in n and n.endswith(".xml") and "person" not in n.lower():
                out[n] = re.findall(r'ref="([A-Z]+\d+)"', self.raw(n))
        return out

def summary():
    print(f"TOTAL PASS={COUNTS['PASS']} FAIL={COUNTS['FAIL']} NOTE={COUNTS['NOTE']}")
    with LOG.open("a", encoding="utf-8", newline="\n") as f:
        f.write(f"\nTOTAL PASS={COUNTS['PASS']} FAIL={COUNTS['FAIL']} NOTE={COUNTS['NOTE']}\n")

def q(v):
    return '"' + str(v).replace('"', '\\"') + '"'

def cs(cell, text):
    return f"cell.set cell={cell} text={q(text)}"

def R(res, i):
    return res[i] if i < len(res) else {}
