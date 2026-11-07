import os, re, sys, collections
d=sys.argv[1]; secs=['Drawbacks','Unresolved questions','Prior art','Future possibilities','Rationale and alternatives']
present=collections.Counter(); empty=collections.Counter(); n=0
for f in os.listdir(d):
    if not (f.endswith('.md') and f[:4].isdigit() and int(f[:4])>=2333): continue
    n+=1
    t=open(os.path.join(d,f),encoding='utf-8',errors='replace').read()
    t=re.sub(r'^\[[^\]]+\]:\s*#\S+\s*$','',t,flags=re.M)
    parts=re.split(r'^(#{1,6})\s+(.+)$', t, flags=re.M); i=1
    while i < len(parts):
        lvl=len(parts[i]); title=parts[i+1].strip(); full=parts[i+2]; j=i+3
        while j < len(parts) and len(parts[j])>lvl: full+=parts[j+1]+parts[j+2]; j+=3
        for s in secs:
            if title.lower().startswith(s.lower()):
                present[s]+=1
                st=re.sub(r'<!--.*?-->','',full,flags=re.S).strip()
                if len(st)<60 or re.match(r'^(none|n/a|no |there are no|we are not aware|none known|nothing)', st, re.I) and len(st)<200: empty[s]+=1
        i+=3
print('n',n,{s:f'present {present[s]}, empty/none {empty[s]}' for s in secs})
