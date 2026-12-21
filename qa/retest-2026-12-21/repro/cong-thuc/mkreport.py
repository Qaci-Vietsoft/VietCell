import json, re, sys
sys.path.insert(0, r"<WORK>\qa-formulas\py")
from report_rows import D
Q = r"<WORK>\qa-formulas"
def esc(s): return str(s).replace("|","\\|").replace("\n"," ")
rows=[]
# breadth
br=json.load(open(Q+r"\breadth_results.json",encoding="utf-8"))
recl={66:"PASS (union 10+20+40)",96:"PASS (text from reference ignored)",247:"PASS",273:"PASS (literal cut to 15 digits → …740990; =9007199254740994-9007199254740990 → 0)"}
mapdef={141:"CALC-01",143:"CALC-01",153:"CALC-12",154:"CALC-12",156:"CALC-12",157:"CALC-12",176:"CALC-10",183:"CALC-25",184:"CALC-10"}
def cat(i):
    if i<=67: return "math"
    if i<=99: return "stat"
    if i<=122: return "logic"
    if i<=161: return "text"
    if i<=185: return "date"
    if i<=214: return "lookup"
    if i<=226: return "fin"
    if i<=238: return "error"
    if i<=253: return "let/array"
    return "VN"
for n,f,exp,got,ok in br:
    if n in recl: v=recl[n]
    elif ok: v="PASS"
    else: v="FAIL "+mapdef.get(n,"?")
    rows.append((f"B-{n:03d}",f,"calc/function-coverage ("+cat(n)+"); Excel semantics" if cat(n)!="VN" else "docs/vietnamese-functions.md",exp,got,v))
b3map={3:"CALC-11",6:"CALC-11",7:"CALC-11",8:"CALC-11",9:"CALC-11",15:"CALC-11",30:"CALC-12",41:"CALC-10",42:"CALC-10"}
for ln in open(Q+r"\b3_out.txt",encoding="utf-8"):
    m=re.match(r"(PASS|FAIL) (\d+) (.*) exp '(.*)' got '(.*)'$",ln.strip())
    v,n,f,e,g=m.groups(); n=int(n)
    rows.append((f"T-{n:02d}",f,"core/value-model; localization/text-services; Excel",e,g,"PASS" if v=="PASS" else "FAIL "+b3map[n]))
for ln in open(Q+r"\nf_out.txt",encoding="utf-8"):
    m=re.match(r"(PASS|FAIL) (\d+) (.*?) (.*) exp '(.*)' got '(.*)'$",ln.strip())
    v,n,val,code,e,g=m.groups(); n=int(n)
    rows.append((f"NF-{n:02d}",f"value {val} code {code}","localization/number-format-codes",e,g,"PASS" if v=="PASS" else "FAIL CALC-23"))
rows+=D
def kind(v):
    if v.startswith("PASS"): return "pass"
    if v.startswith("FAIL"): return "fail"
    if v.startswith("GAP"): return "gap"
    return "note"
gaps=[("G-01","Structured table references in formulas (Table[Cột])","docs/formulas.md says table metadata not integrated","—","not tested","GAP"),
("G-02","Function search ignoring diacritics / by Vietnamese description / categories / recently-used","function-help-and-discovery","—","no headless surface (see CALC-18); GUI owned by another tester","GAP"),
("G-03","Moving a sheet out of a 3-D range is reported","reference-adjustment","—","not run","GAP"),
("G-04","Cut/move of formula cells rewriting references","reference-adjustment: Moving a range","—","docs: cut of formula cells is refused (pending)","GAP")]
rows+=gaps
cnt={"pass":0,"fail":0,"gap":0,"note":0}
for r in rows: cnt[kind(r[5])]+=1
total=len(rows)
out=[]
out.append(f"Scenarios: **{total}** total, **{total-cnt['gap']}** run, **{cnt['pass']}** PASS, **{cnt['fail']}** FAIL, **{cnt['gap']}** GAP, **{cnt['note']}** NOTE.\n")
out.append("| ID | Command / formula | Spec reference | Expected | Actual | Verdict |\n|---|---|---|---|---|---|")
for r in rows: out.append("| "+" | ".join(esc(x) for x in r)+" |")
open(Q+r"\table.md","w",encoding="utf-8").write("\n".join(out)+"\n")
print(cnt,total)
