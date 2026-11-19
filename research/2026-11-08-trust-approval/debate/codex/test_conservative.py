from pathlib import Path
import importlib.util,shutil,json
import conservative as c
B=Path(__file__).resolve().parent
s=importlib.util.spec_from_file_location('t',B/'research/2026-11-08-trust-approval/sim/test_no_roles.py');t=importlib.util.module_from_spec(s);s.loader.exec_module(t)
t.ROOT=B/'conservative-fixtures';shutil.rmtree(t.ROOT,ignore_errors=True);t.ROOT.mkdir()
n=0
def check(name,yes):
 global n
 assert yes,name
 n+=1;print('PASS',name)
def new(name):
 r=t.new(name)
 for p in (t.DP,t.FP,t.GP):c.confirm(r,p,c.token(r,p))
 assert all(x['buildable'] for x in c.status(r).values())
 return r
def edit(r,p,old,new):t.edit(r,p,old,new)
changes={
 'own edit':lambda r:edit(r,t.FP,'within 14','within 9'),
 'reference edit':lambda r:edit(r,t.DP,'has 14 days','has 9 days'),
 'retitle':lambda r:edit(r,t.DP,'## Withdrawal period','## Withdrawal deadline'),
 'issue add':lambda r:(r/t.FP).write_text((r/t.FP).read_text()+'\n# Open issues\n\n- New.\n'),
 'term add':lambda r:edit(r,t.DP,'# Terms','# Terms\n\n- **week**: seven days.'),
 'term change':lambda r:edit(r,t.DP,'Saturday, Sunday','Sunday'),
 'term removal':lambda r:edit(r,t.DP,'- **working day**: a day other than Saturday, Sunday or a public holiday.',''),
 'withdrawal':lambda r:edit(r,t.FP,'title: Refund payment','title: Refund payment\nstatus: deprecated'),
 'draft':lambda r:edit(r,t.FP,'title: Refund payment','title: Refund payment\nstatus: draft'),
 'move':lambda r:(r/t.FP).rename(r/'docs/refund/moved.md'),
 'copy':lambda r:shutil.copy2(r/t.FP,r/'docs/refund/copied.md'),
 'delete':lambda r:(r/t.FP).unlink(),
 'verified spoof':lambda r:edit(r,t.FP,'title: Refund payment',"title: Refund payment\nverified: { by: x/forged, at: '2026-11-16T00:00:00Z' }"),
 'unrelated edit':lambda r:edit(r,t.GP,'email a notice','send a notice'),
 'incoming reference':lambda r:(r/t.GP).write_text((r/t.GP).read_text()+f'\n- Related: [Refund due date](refund-payment.md#{t.Q})\n'),
}
for name,fn in changes.items():
 r=new(name);old=c.token(r,t.FP);fn(r)
 check(name+' invalidates all current confirmations',not any(x['confirmed'] for x in c.status(r).values()))
 try:c.confirm(r,t.FP,old);refused=False
 except ValueError:refused=True
 check(name+' refuses old review token',refused)
r=new('issue-remove');(r/t.FP).write_text((r/t.FP).read_text()+'\n# Open issues\n\n- Still unresolved.\n')
for p in (t.DP,t.FP,t.GP):c.confirm(r,p,c.token(r,p))
edit(r,t.FP,'- Still unresolved.','');check('issue removal invalidates',not any(x['confirmed'] for x in c.status(r).values()))
r=new('term-move');line='- **working day**: a day other than Saturday, Sunday or a public holiday.';edit(r,t.DP,line,'');edit(r,t.GP,'# Requirements','# Terms\n\n'+line+'\n\n# Requirements');check('term move invalidates',not any(x['confirmed'] for x in c.status(r).values()))
r=new('no-write');before=c.v.docs_of(r);c.confirm(r,t.FP,c.token(r,t.FP));check('confirm never edits documents',before==c.v.docs_of(r));c.status(r);check('status never edits documents',before==c.v.docs_of(r))
r=new('record-change');old=c.token(r,t.FP);rec=c.record(r);del rec['entries'][t.DP];(r/'.emberdeck/conservative.json').write_text(json.dumps(rec));check('foundation loses confirmation: dependent blocked',c.status(r)[t.FP]['confirmed'] and not c.status(r)[t.FP]['buildable']);check('record change invalidates pending token',old!=c.token(r,t.FP))
r=new('wrong-doc');old=c.token(r,t.FP)
try:c.confirm(r,t.GP,old);refused=False
except ValueError:refused=True
check('token bound to document path',refused)
r=new('revert');old=(r/t.FP).read_text();edit(r,t.FP,'within 14','within 9');(r/t.FP).write_text(old);check('exact snapshot restoration accepted',all(x['buildable'] for x in c.status(r).values()))
r=new('merge')
base=c.v.docs_of(r);edit(r,t.DP,'Saturday, Sunday','Sunday');c.confirm(r,t.DP,c.token(r,t.DP));term_entry=c.record(r)['entries'][t.DP]
for p,text in base.items():(r/p).write_text(text)
edit(r,t.GP,'email a notice','email a notice within two working days');c.confirm(r,t.GP,c.token(r,t.GP));edit(r,t.DP,'Saturday, Sunday','Sunday');rec=c.record(r);rec['entries'][t.DP]=term_entry;(r/'.emberdeck/conservative.json').write_text(json.dumps(rec));check('combined branch snapshots invalidate all entries',not any(x['confirmed'] for x in c.status(r).values()))
r=new('forgery');edit(r,t.FP,'within 14','within 900');rec=c.record(r)
for e in rec['entries'].values():e['bundle']=c.snapshot(r)
(r/'.emberdeck/conservative.json').write_text(json.dumps(rec));check('forged matching sidecar still accepted',all(x['buildable'] for x in c.status(r).values()))
print(f'\n{n}/{n} conservative-design assertions passed')
