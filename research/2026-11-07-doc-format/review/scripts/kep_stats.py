import os, re, sys, collections
root = sys.argv[1]
status = collections.Counter(); n=0; unres=0; unres_files=[]; replaces=0; superseded=0; seealso=0
heads = ['Non-Goals','Goals','Test Plan','Graduation Criteria','Drawbacks','Alternatives','Risks and Mitigations','Implementation History','User Stories']
hc = collections.Counter(); nreadme=0
for dp, dn, fn in os.walk(root):
    if 'NNNN-kep-template' in dp: continue
    if 'kep.yaml' in fn:
        n+=1
        y = open(os.path.join(dp,'kep.yaml'),encoding='utf-8',errors='replace').read()
        m = re.search(r'^status:\s*(\S+)', y, re.M)
        status[m.group(1).strip('"\'') if m else None]+=1
        if re.search(r'^replaces:\s*\n\s+-', y, re.M): replaces+=1
        if re.search(r'^superseded-by:\s*\n\s+-', y, re.M): superseded+=1
        if re.search(r'^see-also:\s*\n\s+-', y, re.M): seealso+=1
    if 'README.md' in fn and 'kep.yaml' in fn:
        nreadme+=1
        t = open(os.path.join(dp,'README.md'),encoding='utf-8',errors='replace').read()
        if '<<[UNRESOLVED' in t: unres+=1; unres_files.append(dp)
        hs = [h.strip().lower() for h in re.findall(r'^#{1,4}\s+(.+)$', t, re.M)]
        for h in heads:
            if any(x.startswith(h.lower()) for x in hs): hc[h]+=1
print('kep.yaml files:', n)
print('status:', dict(status))
print('with replaces:', replaces, 'with superseded-by:', superseded, 'with see-also:', seealso)
print('READMEs:', nreadme, 'with UNRESOLVED markers:', unres)
print('headings:', {h:f'{c} ({100*c//nreadme}%)' for h,c in hc.items()})
