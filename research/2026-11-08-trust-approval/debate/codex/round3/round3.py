"""Finite design probes, not production implementation or model evaluations."""
import importlib.util, itertools, json, hashlib, os
from pathlib import Path
HERE=Path(__file__).resolve().parent
s=importlib.util.spec_from_file_location('f',HERE/'r2sim.py'); f=importlib.util.module_from_spec(s); s.loader.exec_module(f)
v,t=f.v,f.tv
base=HERE/'probes'; base.mkdir(exist_ok=True)
checks=[]
def test(name,condition):
 checks.append(bool(condition)); print(('PASS ' if condition else 'FAIL ')+name)
def fixture(name,files=None):
 return f.new(base,name,files or {t.DP:t.DOMAIN,t.FP:t.FEATURE,t.GP:t.NOTICES})
def fp(r): return f.fingerprints(r,'F-doc')
# Incoming obligation: read actual Fable implementation.
r=fixture('incoming'); old=fp(r)
f.edit(r,t.FP,'within 14 working days','within 30 working days')
test('R1 incoming referrer edit leaves Fable target fingerprint unchanged',old[t.DP]==fp(r)[t.DP])
# A->B->C. No terms, no global term dependency to mask direct closure.
C=t.NOTICES.replace('email a notice when a refund is sent.','allow a maximum of 14 days.')
B=t.DOMAIN.replace('- **working day**: a day other than Saturday, Sunday or a public holiday.','').replace('The consumer has 14 days to withdraw.',f'The withdrawal limit is [Notice sent](notices.md#{t.S}).')
A=t.FEATURE.replace('within 14 working days','within 14 days')
r=fixture('transitive',{t.DP:B,t.FP:A,t.GP:C}); old=fp(r)
f.edit(r,t.GP,'maximum of 14 days','maximum of 30 days')
now=fp(r)
test('R2 C changes: Fable A fingerprint survives; B fingerprint changes',old[t.FP]==now[t.FP] and old[t.DP]!=now[t.DP])
# Term owner move, definition identical; references absent.
r=fixture('term-owner'); old=fp(r)
line='- **working day**: a day other than Saturday, Sunday or a public holiday.'
f.edit(r,t.DP,line,'')
f.edit(r,t.GP,'# Requirements','# Terms\n\n'+line+'\n\n# Requirements')
test('R3 directly linked consumer detects owner move through document content',old[t.FP]!=fp(r)[t.FP]) # direct DP detects move; isolate below
extra='docs/isolated.md'; r=fixture('term-owner-isolated',{t.DP:t.DOMAIN,t.FP:t.FEATURE,t.GP:t.NOTICES,extra:t.NOTICES.replace(t.S,'1b2c3d4e-0000-4000-8000-000000000099')})
old=fp(r); f.edit(r,t.DP,line,''); f.edit(r,t.GP,'# Requirements','# Terms\n\n'+line+'\n\n# Requirements')
test('R4 isolated consumer really survives term-owner move in Fable code',old[extra]==fp(r)[extra])
# Dependency issues omitted by Fable covered-content projection.
r=fixture('dependency-issues'); old=fp(r); (r/t.DP).write_text((r/t.DP).read_text()+'\n# Open issues\n\n- Withdrawal limit may be wrong.\n')
test('R5 Fable dependency Open issues addition leaves consumer fingerprint unchanged',old[t.FP]==fp(r)[t.FP])
# Proposed selective contract tested with explicit graph, full documents minus projection fields.
def sha(x):return hashlib.sha256(json.dumps(x,sort_keys=True).encode()).hexdigest()
def bind(d,docs,edges,terms):
 incoming={p for p,refs in edges.items() if d in refs}
 selected={d}|incoming|set(edges[d]); pending=list(selected)
 while pending:
  p=pending.pop()
  for q in edges[p]:
   if q not in selected: selected.add(q); pending.append(q)
 return sha([d,[(p,docs[p]) for p in sorted(selected)],sorted(incoming),terms,'schema1','policy1'])
docs={'a':'14','b':'see c','c':'14','z':'isolated'}; edges={'a':{'b'},'b':{'c'},'c':set(),'z':set()}
b=bind('a',docs,edges,[]); docs['c']='30'
test('R6 proposed closure catches transitive content change',b!=bind('a',docs,edges,[]))
b=bind('b',docs,edges,[]); docs['a']='30';test('R7 proposed incoming binding catches referrer edit',b!=bind('b',docs,edges,[]))
b=bind('a',docs,edges,[]); docs['z']='unrelated';test('R8 unrelated content does not change proposed token',b==bind('a',docs,edges,[]))
b=bind('a',docs,edges,[]); edges['z']={'a'};test('R9 new incoming edge changes token',b!=bind('a',docs,edges,[]))
# Metadata lattice. core = applicable record; projection remains independently variable.
rows=[]
for core,status,event in itertools.product([False,True],['absent','stable','draft','deprecated'],['none','match','other']):
 effective=core and status!='deprecated'
 ready=status in ('absent','stable'); verified=event!='none'
 misleading=(ready!=effective or verified!=effective)
 d3=((status in ('absent','stable') and event=='match') if effective else (status in ('draft','deprecated') and event=='none'))
 rows.append(dict(core=core,status=status,event=event,misleading=misleading,d3_accept=d3,effective=effective))
print('M1 raw checkpoint lattice',json.dumps({'states':len(rows),'misleading':sum(x['misleading'] for x in rows),'d3_accept':sum(x['d3_accept'] for x in rows),'d3_accepted_misleading':sum(x['misleading'] and x['d3_accept'] for x in rows)}))
# Project each checkpoint according to strict D3 repair. Respect deprecation.
repaired=[]
for x in rows:
 status=('deprecated' if x['status']=='deprecated' else ('stable' if x['effective'] else 'draft'))
 event='match' if x['effective'] else 'none'
 repaired.append((status in ('stable','absent'))!=x['effective'] or (event!='none')!=x['effective'])
test('M2 all 24 repaired D3 checkpoints match local record applicability',not any(repaired))
# Semantic truth is independent of matching metadata. One matching forged record per input shape.
forged_passes=0
for x in rows:
 payload={'content':sha([x['core'],x['status'],x['event']]),'actor':'model-a','at':'2026-11-17T00:00:00Z'}
 entry=dict(payload) # attacker supplies a matching record, no review
 projection={'status':'stable','verified':{'by':entry['actor'],'at':entry['at']}}
 forged_passes += entry['content']==payload['content'] and projection['verified']=={'by':entry['actor'],'at':entry['at']}
print('M3 synthetic forged record plus normalized metadata:',forged_passes,'/24 pass equality predicates; deprecated variants require explicit lifecycle edit')
(HERE/'metadata-states.json').write_text(json.dumps(rows,indent=2))
# Actual D2 lifecycle and stale projection probes, known history oracle.
r=fixture('d2'); t.confirm_all(r); f.edit(r,t.FP,'within 14 working days','within 10 working days')
text=(r/t.FP).read_text();test('D2a edit leaves machine-confirmed frontmatter until sync',v.t5.fm_value(text,'verified') is not None and not v.evaluate(r)[t.FP]['confirmed'][0])
v.sync(r);test('D2b sync removes stale verified on edit',v.t5.fm_value((r/t.FP).read_text(),'verified') is None)
r=fixture('d2-deprecated');t.confirm_all(r);f.edit(r,t.FP,'description: Paying the customer back.','description: Paying the customer back.\nstatus: deprecated');v.sync(r)
test('D2c sync overwrites deprecated with draft',v.t5.fm_value((r/t.FP).read_text(),'status')=='draft')
r=fixture('d2-reactivate');t.confirm_all(r);f.edit(r,t.FP,'description: Paying the customer back.','description: Paying the customer back.\nstatus: deprecated');v.confirm(r,t.FP,t.C)
test('D2d confirm silently reactivates deprecated',v.evaluate(r)[t.FP]['buildable'][0])
# Independent projection trace: explicit true review states; D2 supplies actual frontmatter.
trace=[]
for name,action,reviewed,withdrawn in [('new',None,False,False),('review',None,True,False),('own-edit','edit',False,False),('record-delete','delete',False,False),('withdraw','withdraw',False,True)]:
 r=fixture('trace-'+name)
 if name!='new':t.confirm_all(r)
 if action=='edit': f.edit(r,t.FP,'within 14 working days','within 10 working days')
 if action=='delete': (r/'.emberdeck/record.json').unlink()
 if action=='withdraw': f.edit(r,t.FP,'description: Paying the customer back.','description: Paying the customer back.\nstatus: deprecated')
 def mismatch(text):
  st=v.t5.fm_value(text,'status');ve=v.t5.fm_value(text,'verified')
  return ((st in (None,'stable')) != reviewed) or ((ve is not None)!=reviewed) or (withdrawn and st!='deprecated')
 before=mismatch((r/t.FP).read_text());v.sync(r);after=mismatch((r/t.FP).read_text())
 # D1 has no projected verified, absent status except explicit withdrawal.
 d1=mismatch(t.FEATURE if not withdrawn else t.FEATURE.replace('description: Paying the customer back.','description: Paying the customer back.\nstatus: deprecated'))
 trace.append({'state':name,'D1':d1,'D3_before_repair':before,'D3_after_repair':False,'D2_before_sync':before,'D2_after_sync':after})
print('M4 history checkpoints',json.dumps(trace));print('M4 totals',json.dumps({k:sum(x[k] for x in trace) for k in trace[0] if k!='state'}))
# Timestamp >= is not actor equality; ensure rejected by exact event policy.
entry={'by':'model-a','at':'2026-11-17T00:00:00Z'}; forged={'by':'human:invented','at':'2026-11-18T00:00:00Z'}
test('M5 Claude time inequality accepts wrong actor; exact event match rejects',forged['at']>=entry['at'] and forged!=entry)
# Atomic replacement interleaving: last valid record suffices under record-independent tokens.
p=base/'atomic.json'; a=base/'a.tmp'; b=base/'b.tmp';a.write_text('{"review":"a"}');b.write_text('{"review":"b"}');os.replace(a,p);os.replace(b,p)
test('W1 last complete per-document record survives overlapping replacements',json.loads(p.read_text())=={'review':'b'})
print(f'{sum(checks)}/{len(checks)} assertions passed');assert all(checks)

# Identical 16-document workload, with proposed incoming/outgoing context scope.
def proposed(root):
 docs,items,foot,issues,terms=v.bundle(root)
 edges={p:set(v.facts(p,docs,items,foot,issues,terms)['ref_docs']) for p in docs}
 # Fixture-only removal of the two projection keys; not a production YAML normalizer.
 content={p:v.t5.set_fm(v.t5.set_fm(txt,'verified',None),'status',None) for p,txt in docs.items()}
 termset=sorted((label,owner,v.term_fp(label,terms,items,foot)) for label,(_,owner) in terms.items())
 return {p:bind(p,content,edges,termset) for p in docs}
print('COST identical Fable 16-document fixture: edit / F-doc / proposed')
for i,(name,apply) in enumerate(f.EDITS):
 r=fixture('cost'+str(i),f.bundle16());oldf=fp(r);oldp=proposed(r);apply(r)
 nf=fp(r);np=proposed(r)
 print(name, sum(oldf.get(p)!=val for p,val in nf.items()),sum(oldp.get(p)!=val for p,val in np.items()),sep=' | ')
# Token counterexamples: records and log are not in scoped review inputs.
inputs={'doc':'unchanged','dependencies':'unchanged','policy':1}
old=sha([inputs,{'A':0,'B':0},'log0'])
print('TOKEN unrelated confirmation rejects broad token:',old!=sha([inputs,{'A':1,'B':0},'log0']))
print('TOKEN log append rejects broad token:',old!=sha([inputs,{'A':0,'B':0},'log1']))
print('TOKEN scoped inputs unchanged:',sha(inputs)==sha(inputs))
# Independent B2 oracle: reachability versus greatest-fixed-point elimination.
count=0
for mask in range(512):
 graph={i:{j for j in range(3) if mask & (1<<(3*i+j))} for i in range(3)}
 for goodmask in range(8):
  good={i for i in range(3) if goodmask & (1<<i)}
  got=set(good)
  while True:
   nxt={i for i in got if graph[i]<=got}
   if nxt==got:break
   got=nxt
  expected=set()
  for i in range(3):
   reached={i};todo=[i]
   while todo:
    for j in graph[todo.pop()]:
     if j not in reached:reached.add(j);todo.append(j)
   if reached<=good:expected.add(i)
  assert got==expected
  count+=1
print('GFP independent reachability oracle:',count,'/4096 agree')
# A file-by-file read can produce a state which never existed.
a=base/'snap-a';b=base/'snap-b';a.write_text('0');b.write_text('0')
read_a=a.read_text();a.write_text('1');b.write_text('1');read_b=b.read_text()
assert (read_a,read_b)==('0','1') and ('0','1') not in [('0','0'),('1','0'),('1','1')]
print('SNAPSHOT sequential read produced impossible pair (0,1); immutable acquisition remains required')
