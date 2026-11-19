import importlib.util, json, hashlib
from pathlib import Path
HERE=Path(__file__).resolve().parent
s=importlib.util.spec_from_file_location('f',HERE.parent.parent/'debate-fable/r2sim.py'); f=importlib.util.module_from_spec(s); s.loader.exec_module(f)
v=f.v

def digest(x): return hashlib.sha256(json.dumps(x,sort_keys=True).encode()).hexdigest()
def state(root,mode):
 docs,items,foot,issues,terms=v.bundle(root)
 edges={p:set(v.facts(p,docs,items,foot,issues,terms)['ref_docs']) for p in docs}
 # These fixtures have no status or verified keys. Raw bytes therefore implement the agreed exclusion.
 assert all(v.t5.fm_value(txt,k) is None for txt in docs.values() for k in ('status','verified'))
 content={p:(root/p).read_bytes().hex() for p in docs}
 term=digest(sorted((lb,owner,v.term_fp(lb,terms,items,foot)) for lb,(_,owner) in terms.items()))
 holders={p for _,p in terms.values()}
 termrefs={items[u][0]['doc'] for line,_ in terms.values() for _,_,u in v.LINK.findall(line) if u in items}
 fps={}
 for p in docs:
  incoming={q for q in docs if p in edges[q]} if mode=='b' else set()
  selected={p}|edges[p]|incoming
  if mode in ('b','c'):
   todo=list(selected)
   while todo:
    for q in edges[todo.pop()]:
     if q not in selected: selected.add(q);todo.append(q)
  fps[p]=digest([p,[(q,content[q]) for q in sorted(selected)],sorted(incoming),term])
 deps={p:edges[p]|termrefs|(holders if mode=='a' else set()) for p in docs}
 return fps,term,holders,deps,v.validate(docs,items)
def evaluate(before,after,mode,project=False):
 old,oldterm,oldholders,_,_=before
 now,term,holders,deps,errors=after
 good={p for p in now if now[p]==old.get(p)} if not errors else set()
 if mode=='d' and any(p not in old or oldterm!=term for p in holders): good=set()
 if project: deps={p:ds|{'docs/project.md'} for p,ds in deps.items()}
 while True:
  nxt={p for p in good if deps[p]<=good}
  if nxt==good: return len(now)-len(good)
  good=nxt
print('edit | a | b | c | d | universal-project a,b,c,d')
for i,(name,apply) in enumerate(f.EDITS):
 r=f.new(HERE,'fixture'+str(i),f.bundle16())
 before={m:state(r,m) for m in 'abcd'}
 assert all(evaluate(before[m],before[m],m)==0 for m in 'abcd')
 apply(r)
 after={m:state(r,m) for m in 'abcd'}
 print(name,*(evaluate(before[m],after[m],m) for m in 'abcd'),','.join(str(evaluate(before[m],after[m],m,True)) for m in 'abcd'),sep=' | ')
# Confirm published R5 against the original Fable function.
r=f.new(HERE,'issue-probe',{f.DP:f.tv.DOMAIN,f.FP:f.tv.FEATURE,f.GP:f.tv.NOTICES})
old=f.fingerprints(r,'F-doc');p=r/f.DP;p.write_text(p.read_text()+'\n# Open issues\n\n- New unresolved question.\n')
assert old[f.FP]==f.fingerprints(r,'F-doc')[f.FP]
print('R5 reproduced: original Fable code leaves consumer fingerprint unchanged.')
# Metadata-only graph probe, B2 propagation.
good={'consumer','independent'};deps={'foundation':set(),'consumer':{'foundation'},'independent':set()}
while True:
 nxt={p for p in good if deps[p]<=good}
 if nxt==good:break
 good=nxt
assert good=={'independent'}
print('Metadata mismatch on foundation: foundation and consumer blocked; independent buildable.')
# B3 prime deliberately tests term review, not current own-content applicability.
old={'holder':'entry'};oldterm=currentterm='terms-v1'
assert all(p in old and oldterm==currentterm for p in ['holder'])
print('B3-prime bare predicate accepts a deprecated holder with an old matching-term record.')
