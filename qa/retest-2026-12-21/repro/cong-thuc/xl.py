import zipfile,re,sys
def cells(path, sheet="sheet1"):
    z=zipfile.ZipFile(path)
    ss=[]
    if "xl/sharedStrings.xml" in z.namelist():
        x=z.read("xl/sharedStrings.xml").decode()
        for si in re.findall(r"<si>(.*?)</si>",x,re.S):
            ss.append("".join(re.findall(r"<t[^>]*>(.*?)</t>",si,re.S)))
    s=z.read(f"xl/worksheets/{sheet}.xml").decode()
    out={}
    for m in re.finditer(r'<c r="([A-Z]+\d+)"([^>]*?)(?:/>|>(.*?)</c>)',s,re.S):
        r,attrs,body=m.groups(); body=body or ""
        f=re.search(r"<f([^>]*)>(.*?)</f>|<f([^>]*)/>",body,re.S)
        v=re.search(r"<v>(.*?)</v>",body,re.S)
        t=re.search(r't="(\w+)"',attrs)
        val=v.group(1) if v else None
        if t and t.group(1)=="s" and val is not None: val=ss[int(val)]
        isv=re.search(r"<is>.*?<t[^>]*>(.*?)</t>",body,re.S)
        if isv: val=isv.group(1)
        out[r]=(f.group(2) if f and f.group(2) is not None else (f.group(0) if f else None), val, t.group(1) if t else None, (f.group(1) or f.group(3)) if f else None)
    return out
if __name__=="__main__":
    c=cells(sys.argv[1], sys.argv[2] if len(sys.argv)>2 else "sheet1")
    for k,v in c.items(): print(k,v)
