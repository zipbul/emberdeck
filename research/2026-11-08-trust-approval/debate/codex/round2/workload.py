"""Synthetic 61-document maintenance workload. Counts stale confirmation claims, not human/agent time."""
from pathlib import Path
import json,hashlib,shutil
W=Path(__file__).resolve().parent;R=W/'workload-bundle';shutil.rmtree(R,ignore_errors=True);R.mkdir()
def h(x):return hashlib.sha256(json.dumps(x,sort_keys=True).encode()).hexdigest()
paths=['project.md']+[f'domain-{d}.md' for d in range(6)]+[f'feature-{d}-{i}.md' for d in range(6) for i in range(9)]
for p in paths:(R/p).write_text('# '+p+'\n\nRequirement: version 0.\n')
(R/'project.md').write_text('# Project\n\nTerm: working day excludes weekends.\n')
refs={p:[] for p in paths}
for d in range(6):
 for i in range(4):refs[f'feature-{d}-{i}.md']=[f'domain-{d}.md']
def body(p):return (R/p).read_text().split('\n# Open issues')[0]
def terms():return h((R/'project.md').read_text())
def snapshots(design):
 allbytes={p:(R/p).read_text() for p in paths}
 if design=='whole':return {p:h(allbytes) for p in paths}
 out={}
 for p in paths:
  incoming=sorted(q for q in paths if p in refs[q]) if design=='hybrid' else []
  out[p]=h([allbytes[p] if design=='hybrid' else body(p),{q:body(q) for q in refs[p]}, {q:allbytes[q] for q in incoming},terms() if design=='hybrid' else None])
 return out
states={d:snapshots(d) for d in ['whole','fable','hybrid']};tot={d:0 for d in states};num=0

def edit(label,p,change,affected=(),issue_added=False):
 global num
 num+=1;(R/p).write_text(change((R/p).read_text()))
 vals={}
 for d in states:
  cur=snapshots(d);stale={p for p in paths if cur[p]!=states[d][p]}
  if d=='fable':
   stale.update(affected)
   if issue_added:stale.add(p)
  vals[d]=len(stale);tot[d]+=len(stale);states[d]=cur
 print(num,label,vals)
for i in range(10):edit('typo','feature-0-8.md',lambda s:s+'\nSpelling correction.\n')
for i in range(5):edit('behavior','feature-1-8.md',lambda s:s+'\nA behavior changes.\n')
for i in range(3):edit('shared item',f'domain-{i}.md',lambda s:s+'\nShared requirement changes.\n')
for i in range(2):edit('issue added',f'feature-{i}-7.md',lambda s:s+'\n# Open issues\n\n- An unresolved question.\n',issue_added=True)
for i in range(2):edit('issue removed',f'feature-{i}-7.md',lambda s:s.split('\n# Open issues')[0])
for i in range(2):edit('term change','project.md',lambda s:s+'\nTerm definition clarification.\n',affected=[f'feature-{d}-{j}.md' for d in range(3) for j in range(3)])
print('TOTAL',tot);assert tot=={'whole':1464,'fable':52,'hybrid':156}
print('Initial confirmations per design:',len(paths))
