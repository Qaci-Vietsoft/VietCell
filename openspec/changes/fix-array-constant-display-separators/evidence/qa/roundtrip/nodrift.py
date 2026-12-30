import json,sys; sys.stdout.reconfigure(encoding='utf-8')
def to_interchange(s):
    out=[];i=0;depth=0;br=0
    while i<len(s):
        ch=s[i]
        if ch in '"\'' and br==0:
            j=i+1
            while j<len(s):
                if s[j]==ch:
                    if j+1<len(s) and s[j+1]==ch: j+=2; continue
                    break
                j+=1
            out.append(s[i:j+1]); i=j+1; continue
        if ch=='[': br+=1
        elif ch==']': br-=1
        elif br==0:
            if ch=='{': depth+=1
            elif ch=='}': depth-=1
            elif ch=='\\' and depth>0: ch=','
            elif ch==';' and depth==0: ch=','
            elif ch==',': ch='.'
        out.append(ch); i+=1
    return ''.join(out)
r=json.load(open(sys.argv[1],encoding='utf-8'))
ok=bad=0
for e in r:
    if e['locale']!='vi-VN' or not e.get('shown'): continue
    t=to_interchange(e['shown'])
    if t=='='+e['stored1']: ok+=1
    else: bad+=1; print('DIFF',e['id'],e['shown'],'->',t,'vs =',e['stored1'])
print('only-separator-difference:',ok,'other:',bad)
