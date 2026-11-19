import conservative as c
from pathlib import Path
import importlib.util,json,shutil,subprocess
B=Path(__file__).resolve().parent
s=importlib.util.spec_from_file_location('t',B/'research/2026-11-08-trust-approval/sim/test_no_roles.py');t=importlib.util.module_from_spec(s);s.loader.exec_module(t);v=t.v
t.ROOT=B/'extra-fixtures';shutil.rmtree(t.ROOT,ignore_errors=True);t.ROOT.mkdir();n=0
def check(name,yes):
 global n
 assert yes,name
 n+=1;print('PASS',name)
def new(name):
 r=t.new(name)
 for p in (t.DP,t.FP,t.GP):c.confirm(r,p,c.token(r,p))
 return r
r=new('two-a');q=new('two-b');old=c.snapshot(r);t.edit(q,t.FP,'within 14','within 9');check('second bundle edits do not affect first',c.snapshot(r)==old and c.status(r)[t.FP]['buildable'])
r=new('delete-record');(r/'.emberdeck/conservative.json').unlink();check('absent sidecar denies all',not any(x['confirmed'] for x in c.status(r).values()))
r=new('delete-holder');(r/t.DP).unlink();(r/t.FP).unlink();c.confirm(r,t.GP,c.token(r,t.GP));check('deleted term holder leaves no permanent B3 tombstone',c.status(r)[t.GP]['buildable'])
r=new('restore-old-record');old=(r/'.emberdeck/conservative.json').read_text();t.edit(r,t.GP,'email a notice','send a notice');(r/'.emberdeck/conservative.json').write_text(old);check('old sidecar with new docs denied',not any(x['confirmed'] for x in c.status(r).values()))
r=new('unknown-doc')
try:c.confirm(r,'docs/no.md',c.token(r,'docs/no.md'));denied=False
except ValueError:denied=True
check('unknown confirmation target denied',denied)
r=new('withdrawn');t.edit(r,t.FP,'description: Paying','status: deprecated\ndescription: Paying')
try:c.confirm(r,t.FP,c.token(r,t.FP));denied=False
except ValueError:denied=True
check('current token cannot reactivate withdrawal',denied and c.v.t5.fm_value((r/t.FP).read_text(),'status')=='deprecated')
r=new('git-conflict')
def git(*args,ok=True):
 p=subprocess.run(['git','-C',str(r),*args],capture_output=True,text=True)
 if ok:assert p.returncode==0,p.stderr
 return p
git('init','-q','-b','main');git('config','user.name','Simulation');git('config','user.email','simulation@example.invalid');git('add','.');git('commit','-qm','base');git('checkout','-qb','left');t.edit(r,t.FP,'within 14','within 8');c.confirm(r,t.FP,c.token(r,t.FP));git('add','.');git('commit','-qm','left');git('checkout','-q','main');t.edit(r,t.FP,'within 14','within 9');c.confirm(r,t.FP,c.token(r,t.FP));git('add','.');git('commit','-qm','right');p=git('merge','left',ok=False);check('real git conflicting document and record edits',p.returncode==1 and 'CONFLICT' in p.stdout)
try:c.status(r);denied=False
except json.JSONDecodeError:denied=True
check('conflict-marked record cannot produce a status',denied)
print(f'\n{n}/{n} additional assertions passed')
