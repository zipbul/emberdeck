import os, re, sys
root=sys.argv[1]; empty=[]; n=0
for dp, dn, fn in sorted(os.walk(root)):
    if 'NNNN-kep-template' in dp or 'kep.yaml' not in fn or 'README.md' not in fn: continue
    t=open(os.path.join(dp,'README.md'),encoding='utf-8',errors='replace').read()
    m=re.search(r'^##\s+Drawbacks.*?$(.*?)(?=^##\s(?!#)|\Z)', t, re.M|re.S)
    if not m: continue
    n+=1
    b=re.sub(r'<!--.*?-->','',m.group(1),flags=re.S).strip()
    if len(b)<20 or re.fullmatch(r'(n/?a\.?|none\.?|tbd\.?)', b, re.I): empty.append((dp.split('keps/')[1], b[:40]))
print('with ## Drawbacks:', n, 'empty/NA:', len(empty))
for x in empty[::25]: print(x)
