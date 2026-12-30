S=/c/Users/VUHUY/AppData/Local/Temp/claude/s/079701148534/scratchpad/qa-calc
d=$2; [ -z "$d" ] && d=B
cd $S/$d && VIETCELL_RECOVERY_DIR=$(cygpath -w $S/$d/rec) ./vietcell-cli.exe script --json < $1 > ${1%.txt}_out.json; echo "rc=$? $1"; PYTHONIOENCODING=utf-8 python -c "
import json,sys
for line in open(sys.argv[1],encoding='utf-8'):
  line=line.strip()
  if not line: continue
  try: o=json.loads(line)
  except Exception: print('RAW',line[:400]); continue
  w=[x for x in o.get('warnings',[]) if not x.startswith('Đã dùng mặc định')]
  print(json.dumps({k:o.get(k) for k in ('status','text','success','error','message') if k in o}|({'warnings':w} if w else {}),ensure_ascii=False)[:900])
" ${1%.txt}_out.json
