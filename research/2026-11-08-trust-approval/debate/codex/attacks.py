from pathlib import Path
import importlib.util,json,shutil,subprocess,itertools
BASE=Path(__file__).resolve().parent
SIM=BASE/'research/2026-11-08-trust-approval/sim'
def module(name,path):
 s=importlib.util.spec_from_file_location(name,path);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
t=module('test',SIM/'test_no_roles.py');v=t.v
t.ROOT=BASE/'attacks-fixtures';shutil.rmtree(t.ROOT,ignore_errors=True);t.ROOT.mkdir()
# A literal sidecar-only port: retain K5 but omit frontmatter mirroring.
s=(SIM/'v14_no_roles.py').read_text()
a=s.index('def set_trust(');b=s.index('\ndef confirm(',a)
s=s[:a]+'def set_trust(root, path, verified):\n    pass\n\n'+s[b:]
a=s.index('        if st not in (None, "stable")');b=s.index('            if e["content"]',a)
s=s[:a]+'''        if st not in (None, "stable"):
            k.append("K1")
        if not e:
            k.append("K2")
        else:
'''+s[b:]
(SIM/'d1_literal.py').write_text(s);d1=module('d1',SIM/'d1_literal.py')
# Durable invalidation in the same record; preserve prior term sets.
s=s.replace('def set_trust(root, path, verified):\n    pass','''def set_trust(root, path, verified):
    if verified is None:
        rec = load(root)
        if path in rec['entries']:
            rec['entries'][path]['invalidated'] = True
            save(root, rec)''')
s=s.replace('        else:\n            if e["content"]','        else:\n            if e.get("invalidated", False):\n                k.append("K5-durable")\n            if e["content"]')
(SIM/'d1_durable.py').write_text(s);dplus=module('dplus',SIM/'d1_durable.py')
count=0
def check(name,condition,detail=''):
 global count
 assert condition,(name,detail)
 count+=1;print('PASS',name,detail)
def new(name,mod=v):
 r=t.new(name)
 for p in (t.DP,t.FP,t.GP):mod.confirm(r,p,t.C,affected=[] if p==t.DP else None)
 return r
def facts(r,p=t.FP):return v.facts(p,*v.bundle(r))
def token(r):
 return v.sha(json.dumps({'docs':v.docs_of(r),'record':v.load(r)},sort_keys=True))
def build(r,p=t.FP,mod=v):return mod.evaluate(r)[p]['buildable'][0]
def conf(r,p=t.FP,mod=v):return mod.evaluate(r)[p]['confirmed'][0]
def fp(r,p=t.FP):return facts(r,p)['content']
# Accepting a fresh snapshot instead of the reviewed snapshot.
r=new('reference-race');given=fp(r);t.edit(r,t.DP,'has 14 days','has 9 days');v.confirm(r,t.DP,t.C);v.confirm(r,t.FP,t.C,given=given)
check('D2 accepts unseen referenced change and becomes buildable',build(r))
r=new('issue-race');given=fp(r);(r/t.FP).write_text((r/t.FP).read_text()+'\n# Open issues\n\n- Payment might be illegal.\n');v.confirm(r,t.FP,t.C,given=given)
check('D2 accepts unseen issue and becomes buildable',build(r))
r=new('terms-race');given=fp(r);t.edit(r,t.DP,'Saturday, Sunday','Sunday');v.confirm(r,t.DP,t.C,affected=[t.FP]);v.confirm(r,t.FP,t.C,given=given)
check('D2 accepts unseen global term change',build(r))
r=new('own-race');given=fp(r);t.edit(r,t.FP,'within 14','within 9');check('D2 rejects own content race',t.refused(lambda:v.confirm(r,t.FP,t.C,given=given)))
v.confirm(r,t.FP,t.C);check('D2 optional given bypasses review binding',build(r))
for kind in ['ref','issue','term','record','inbound','lifecycle']:
 r=new('token-'+kind);old=token(r)
 if kind=='ref':t.edit(r,t.DP,'has 14 days','has 9 days')
 if kind=='issue':(r/t.FP).write_text((r/t.FP).read_text()+'\n# Open issues\n\n- New issue.\n')
 if kind=='term':t.edit(r,t.DP,'Saturday, Sunday','Sunday')
 if kind=='record':v.confirm(r,t.GP,t.C)
 if kind=='inbound':(r/t.GP).write_text((r/t.GP).read_text()+f'\n- Related: [Refund due date](refund-payment.md#{t.Q})\n')
 if kind=='lifecycle':t.edit(r,t.FP,'description: Paying','status: deprecated\ndescription: Paying')
 check('whole review token changes for '+kind,old!=token(r))
for mod,name in [(v,'D2'),(d1,'D1-literal'),(dplus,'D1-durable')]:
 r=new('history-'+name,mod);t.edit(r,t.DP,'Saturday, Sunday','Sunday');mod.confirm(r,t.DP,t.C,affected=[t.FP]);first=conf(r,mod=mod);t.edit(r,t.DP,'description: Refund rules.','description: New rules.');mod.confirm(r,t.DP,t.C);second=conf(r,mod=mod)
 check(name+' affected history',not first and second==(mod==d1),f'confirmed immediately={first}, after replacement={second}')
 if mod==dplus:
  mod.confirm(r,t.FP,t.C);check('D1-durable explicit reconfirmation clears invalidation',build(r,mod=mod))
r=new('withdraw-sync');t.edit(r,t.FP,'description: Paying','status: deprecated\ndescription: Paying');v.sync(r)
check('D2 sync overwrites deprecated with draft',v.t5.fm_value((r/t.FP).read_text(),'status')=='draft')
r=new('withdraw-confirm');t.edit(r,t.FP,'description: Paying','status: deprecated\ndescription: Paying');v.confirm(r,t.FP,t.C)
check('D2 confirm silently reactivates deprecated',build(r))
r=new('stale-mirror');t.edit(r,t.FP,'within 14','within 9');check('D2 direct reader sees old verified until sync',not conf(r) and v.t5.fm_value((r/t.FP).read_text(),'verified') is not None)
r=new('foundation-mirror');v.set_trust(r,t.DP,None);v.sync(r)
check('D2 sync leaves confirmed but unbuildable feature verified',conf(r) and not build(r) and v.t5.fm_value((r/t.FP).read_text(),'verified') is not None)
r=new('removed-issue');(r/t.FP).write_text((r/t.FP).read_text()+'\n# Open issues\n\n- Still broken.\n');v.confirm(r,t.FP,t.C);t.edit(r,t.FP,'- Still broken.','');check('D2 deleting unresolved issue preserves confirmation',build(r))
r=new('record-deleted');v.rec_path(r).unlink();check('D2 absent record denies all',not any(e['buildable'][0] for e in v.evaluate(r).values()))
r=new('record-corrupt');v.rec_path(r).write_text('{broken')
try:v.evaluate(r);raise AssertionError('expected parse error')
except json.JSONDecodeError:check('D2 malformed record raises JSONDecodeError',True)
r=new('forged-record');t.edit(r,t.FP,'within 14','within 900');rec=v.load(r);rec['entries'][t.FP]['content']=fp(r);v.save(r,rec);check('D2 matching forgery accepted',build(r))
r=new('revert');old=(r/t.FP).read_text();t.edit(r,t.FP,'within 14','within 9');(r/t.FP).write_text(old);check('D2 exact unsynced revert restores confirmation',build(r))
r=new('revert-sync');old=(r/t.FP).read_text();t.edit(r,t.FP,'within 14','within 9');v.sync(r);t.edit(r,t.FP,'within 9','within 14');check('D2 body revert after sync stays unconfirmed',not conf(r));(r/t.FP).write_text(old);check('D2 full file revert resurrects confirmation',build(r))
r=new('move');newpath='docs/refund/renamed.md';(r/t.FP).rename(r/newpath);check('D2 moved doc has no entry',not conf(r,newpath))
r=new('delete-term-holder');(r/t.DP).unlink();check('D2 deletion of term holder blocks independent doc B3','B3' in v.evaluate(r)[t.GP]['buildable'][1])
r=new('copy-bundle');copy=t.ROOT/'second-bundle';shutil.copytree(r,copy);check('whole bundle plus record copy transfers confirmation',build(copy))
r=new('same-model',v);v.confirm(r,t.FP,t.W);check('removed role restriction allows writer model',build(r))
r=new('empty-sources');check('prototype accepts confirmation with no source-read evidence',v.load(r)['entries'][t.DP]['sources']=={} and build(r))
r=new('unknown-affected');v.confirm(r,t.DP,t.C,affected=['docs/typo.md']);check('prototype accepts unknown affected path',build(r))
r=new('rollback',dplus);old=v.rec_path(r).read_text();dplus.set_trust(r,t.FP,None);check('D1 durable invalidation denies',not conf(r,mod=dplus));v.rec_path(r).write_text(old);check('D1 record rollback restores revoked confirmation',build(r,mod=dplus))
# Finite exhaustive graph oracle: all directed graphs of 3 docs, all local-valid masks.
# Descending fixed point must equal absence of any reachable locally-invalid node.
num=0
for bits in range(512):
 edges={(i,j) for i in range(3) for j in range(3) if bits&(1<<(3*i+j))}
 for valid in range(8):
  good={i for i in range(3) if valid&(1<<i)}
  while True:
   nxt={i for i in good if all(j in good for a,j in edges if a==i)}
   if nxt==good:break
   good=nxt
  expected=set()
  for i in range(3):
   reach={i}
   while True:
    nxt=reach|{j for a,j in edges if a in reach}
    if nxt==reach:break
    reach=nxt
   if all(valid&(1<<j) for j in reach):expected.add(i)
  assert good==expected;num+=1
check('all three-node graph/local-state combinations',num==4096,str(num))
# Real git branch and merge demonstration: unrelated cross-document term use is invisible to Git.
r=new('git-merge',dplus)
def git(*args,ok=True):
 p=subprocess.run(['git','-C',str(r),*args],text=True,capture_output=True)
 if ok:assert p.returncode==0,p.stderr
 return p
# All git changes stay in this scratch fixture.
git('init','-q','-b','main');git('config','user.name','Simulation');git('config','user.email','simulation@example.invalid');git('add','.');git('commit','-qm','base');git('checkout','-qb','terms');t.edit(r,t.DP,'Saturday, Sunday','Sunday');dplus.confirm(r,t.DP,t.C,affected=[]);git('add','.');git('commit','-qm','term reviewed with no affected docs');git('checkout','-q','main');git('checkout','-qb','consumer');t.edit(r,t.GP,'email a notice when a refund is sent','email a notice within 2 working days');dplus.confirm(r,t.GP,t.C);git('add','.');git('commit','-qm','new implicit term use');p=git('merge','--no-edit','terms',ok=False)
check('git independently reviewed changes merge cleanly',p.returncode==0,p.stdout.strip())
# Common valid-JSON resolution: retain one reviewed entry from each side.
ours=json.loads(git('show','HEAD:.emberdeck/record.json').stdout);theirs=json.loads(git('show','terms:.emberdeck/record.json').stdout);ours['entries'][t.DP]=theirs['entries'][t.DP];ours['clock']=max(ours['clock'],theirs['clock']);v.save(r,ours);git('add','.');git('commit','--allow-empty','-qm','resolve record by taking both confirmations')
check('merged independent confirmations miss new implicit term impact',build(r,t.GP,dplus))
print(f'\n{count}/{count} adversarial assertions passed (PASS can mean a defect reproduced)')
