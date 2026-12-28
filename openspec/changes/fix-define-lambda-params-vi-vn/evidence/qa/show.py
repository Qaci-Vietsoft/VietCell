import json,sys
import sys; sys.stdout.reconfigure(encoding="utf-8")
for fn in sys.argv[1:]:
  print('#####',fn)
  for l in open(fn,encoding='utf-8'):
    try: d=json.loads(l)
    except: print('RAW',l[:300]); continue
    print('==',d['case'],'rc',d['rc'],d['n_res'],'/',d['n_cmd'], d['stderr'][:120])
    for b in d['not_done']:
      if 'res' in b: print('  FAIL',b['line'][:70],json.dumps(b['res'],ensure_ascii=False)[:250])
      else:
        w=[x for x in b['w'] if 'Nhấn F9' not in x]
        print('  ',b['line'][:45],'|',b['st'],'|',b['text'][:80].replace('\n',' / '),'|',w, '| F9warn' if len(w)<len(b['w']) else '')
    for f,r in d['csv'].items(): print('  CSV',f,r)
