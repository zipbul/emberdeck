import os, re, sys, collections
root=sys.argv[1]; secs=['Drawbacks','Alternatives','Non-Goals','Test Plan','Graduation Criteria']
present=collections.Counter(); empty=collections.Counter(); n=0
for dp, dn, fn in os.walk(root):
    if 'NNNN-kep-template' in dp or 'kep.yaml' not in fn or 'README.md' not in fn: continue
    n+=1
    t=open(os.path.join(dp,'README.md'),encoding='utf-8',errors='replace').read()
    parts=re.split(r'^(#{1,6})\s+(.+)$', t, flags=re.M)
    # parts: [pre, hashes, title, body, hashes, title, body,...]
    i=1
    while i < len(parts):
        lvl=len(parts[i]); title=parts[i+1].strip(); body=parts[i+2]
        # include subsections until heading of same or higher level
        j=i+3; full=body
        while j < len(parts) and len(parts[j])>lvl:
            full+=parts[j+1]+parts[j+2]; j+=3
        for s in secs:
            if title.lower().startswith(s.lower()) and not (s=='Goals'):
                if s=='Alternatives' and 'rationale' in title.lower(): pass
                present[s]+=1
                stripped=re.sub(r'<!--.*?-->','',full,flags=re.S).strip()
                if len(stripped)<20 or re.fullmatch(r'(n/?a|none\.?|tbd\.?)', stripped, re.I): empty[s]+=1
        i+=3
print('n',n); print({s:f'present {present[s]}, empty {empty[s]}' for s in secs})
