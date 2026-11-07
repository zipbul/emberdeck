import os, re, sys, random
d=sys.argv[1]; out=[]
for f in sorted(os.listdir(d)):
    if not (f.endswith('.md') and f[:4].isdigit() and int(f[:4])>=2333): continue
    t=open(os.path.join(d,f),encoding='utf-8',errors='replace').read()
    t=re.sub(r'^\[[^\]]+\]:\s*#\S+\s*$','',t,flags=re.M)
    m=re.search(r'^(#{1,3})\s+Unresolved questions.*?$(.*?)(?=^#{1,%d}\s|\Z)', t, re.M|re.S|re.I)
    if not m: continue
    lvl=len(m.group(1))
    m=re.search(r'^#{1,3}\s+Unresolved questions.*?$(.*?)(?=^#{1,%d}\s(?!#)|\Z)'%lvl, t, re.M|re.S|re.I)
    body=re.sub(r'<!--.*?-->','',m.group(1),flags=re.S).strip()
    if len(body)<60 or (re.match(r'^(none|n/a|no |there are no|we are not aware|none known|nothing)', body, re.I) and len(body)<200): out.append((f, body[:90].replace('\n',' ')))
print(len(out))
for x in out[:12]: print(x)
