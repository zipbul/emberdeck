import json, subprocess, sys, os, shutil, re
root=sys.argv[1]; E=sys.argv[2]
def run(*a, cwd=None):
    return subprocess.run([E,*a],capture_output=True,text=True,cwd=cwd or root)
def status():
    return [json.loads(l) for l in run('status').stdout.splitlines()]
files=[o['path'] for o in status() if 'links' in o]
for f in files:
    tok=next(o['token'] for o in status() if o.get('path')==f)
    r=run('confirm',f,'--given',tok,'--by','claude-code/x')
    assert r.returncode==0, (f, r.stderr)
assert all(o['reviewed'] for o in status() if 'links' in o)
docs=[o for o in status() if 'items' in o]
def reopened(path, old, new):
    p=os.path.join(root,path); s=open(p).read(); assert old in s, (path, old)
    open(p,'w').write(s.replace(old,new,1))
    n=[o['path'] for o in status() if 'links' in o and not o['reviewed']]
    open(p,'w').write(s)
    return n
out=[]
for d in docs:
    for item in d['items'][:1]:
        text=open(os.path.join(root,d['path'])).read()
        m=re.search(r'- ID: '+item['id']+r'\n- Statement: (\S+ \S+)', text)
        n=reopened(d['path'], m.group(0), m.group(0)+' x')
        out.append((d['path'], 'requirement '+item['title'], len(n)))
    text=open(os.path.join(root,d['path'])).read()
    m=re.search(r'# Purpose\n\n(\S+)', text)
    if m:
        out.append((d['path'], 'Purpose prose', len(reopened(d['path'], m.group(0), m.group(0)+' x'))))
t=open(os.path.join(root,'docs/project.md')).read()
m=re.search(r'\n- \*\*[^*]+\*\*: (\S+)', t)
if m: out.append(('docs/project.md','a term definition', len(reopened('docs/project.md', m.group(0), m.group(0)+' x'))))
for row in out: print(*row, sep=' | ')
print('files', len(files))
