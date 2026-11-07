import os, re, sys, collections
root=sys.argv[1]; c=collections.Counter(); ex=[]
for dp, dn, fn in os.walk(root):
    if 'NNNN-kep-template' in dp or 'kep.yaml' not in fn or 'README.md' not in fn: continue
    y=open(os.path.join(dp,'kep.yaml'),encoding='utf-8',errors='replace').read()
    st=(re.search(r'^status:\s*(\S+)',y,re.M) or [None,None])[1]
    t=re.sub(r'<!--.*?-->','',open(os.path.join(dp,'README.md'),encoding='utf-8',errors='replace').read(),flags=re.S)
    k=len(re.findall(r'<<\[UNRESOLVED',t))
    if k: c[st]+=1
    if k and st=='implemented': ex.append((dp,k))
print(dict(c)); print(ex[:8])
