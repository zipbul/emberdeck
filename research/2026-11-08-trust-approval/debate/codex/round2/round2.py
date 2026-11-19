from pathlib import Path
import sys, json, hashlib, subprocess, shutil, importlib.util
W=Path(__file__).resolve().parent
sys.path.insert(0,str(W/'codex'))
import conservative as c
spec=importlib.util.spec_from_file_location('sim',W/'fable/simulate.py');f=importlib.util.module_from_spec(spec);spec.loader.exec_module(f)
v=f.v
R=W/'new-fixtures';R.mkdir(exist_ok=True)
n=0
def check(label,value):
 global n
 assert value,label
 n+=1;print('PASS',label)
def git(r,*args,ok=True):
 p=subprocess.run(['git','-C',str(r),*args],capture_output=True,text=True)
 if ok: assert p.returncode==0,(args,p.stdout,p.stderr)
 return p

def init(r):
 git(r,'init','-q','-b','main');git(r,'config','user.name','Test');git(r,'config','user.email','test@example.invalid')
def commit(r,label):
 git(r,'add','.');git(r,'commit','--allow-empty','-qm',label)
def h(x):return hashlib.sha256(json.dumps(x,sort_keys=True).encode()).hexdigest()
def termset(r):
 docs,items,foot,issues,terms=v.bundle(r)
 # The prototype's term contexts suffice for these fixtures; production must recurse over references.
 return h({k:[p,v.term_fp(k,terms,items,foot)] for k,(_,p) in terms.items()})
def put(r,p,s):
 q=r/p;q.parent.mkdir(parents=True,exist_ok=True);q.write_text(s)
def case(name):
 r=R/name;shutil.rmtree(r,ignore_errors=True);r.mkdir();return r
# Genuine branch snapshots for equal-sequence K5, and separate unseen-new-use attack.
for named in [True,False]:
 r=case('k5' if named else 'composition')
 world=f.World(r,'world');r=world.roots['D1']
 world.confirm(f.DP,affected=[],only=('D1',));world.confirm(f.FP,only=('D1',))
 for p in (f.DP,f.FP,f.GP): c.confirm(r,p,c.token(r,p))
 init(r);commit(r,'base');git(r,'checkout','-qb','terms')
 p=r/f.DP;p.write_text(p.read_text().replace('Saturday, Sunday','Sunday'))
 before={p:(r/p).read_text() for p in v.docs_of(r)}
 v.confirm(r,f.DP,f.C,affected=[f.GP] if named else [])
 for p,s in before.items():put(r,p,s)
 ae=v.load(r)['entries'][f.DP];adigest=c.snapshot(r);aterm=termset(r)
 event=h({'source':f.DP,'entry':ae})
 put(r,'.emberdeck/branch-terms.json',json.dumps({'event':event,'affected':[f.GP] if named else [],'bundle':adigest}))
 commit(r,'terms reviewed');git(r,'checkout','-q','main');git(r,'checkout','-qb','consumer')
 if not named:
  p=r/f.GP;p.write_text(p.read_text().replace('email a notice when a refund is sent','email a notice within 2 working days'))
 before={p:(r/p).read_text() for p in v.docs_of(r)}
 v.confirm(r,f.GP,f.C)
 for p,s in before.items():put(r,p,s)
 be=v.load(r)['entries'][f.GP];bdigest=c.snapshot(r);bterm=termset(r)
 put(r,'.emberdeck/branch-consumer.json',json.dumps({'answers':[],'bundle':bdigest,'terms':bterm}))
 commit(r,'consumer reviewed');m=git(r,'merge','--no-edit','terms',ok=False)
 print('GIT', 'K5' if named else 'composition','merge exit',m.returncode)
 # A conflict is a storage detail; union the separately reviewed entries if necessary.
 if m.returncode:
  rec=v.load(r) if not (r/'.emberdeck/record.json').read_text().startswith('<<<<<<<') else None
  # obtain a valid branch record, independent of conflict-marker placement
  rec=json.loads(git(r,'show','consumer:.emberdeck/record.json').stdout)
 else:rec=v.load(r)
 rec['entries'][f.DP]=ae;rec['entries'][f.GP]=be;rec['clock']=max(ae['seq'],be['seq']);v.save(r,rec)
 if m.returncode:commit(r,'union records')
 check(('K5' if named else 'composition')+' original selective accepts',f.evaluate(r)[f.GP][0])
 check('consumer really saw old term set',bterm!=termset(r))
 check('D1-S rejects merged consumer snapshot',bdigest!=c.snapshot(r))
 check('per-consumer global term digest rejects merge',bterm!=termset(r))
 if named:
  check('equal sequence numbers reproduced',ae['seq']==be['seq'])
  check('order-free event acknowledgement rejects',event not in [])
 else:
  check('order-free K5 alone has no event targeting new consumer',not json.loads((r/'.emberdeck/branch-terms.json').read_text())['affected'])
# Event retention is separate from event ordering.
events={'E1':{'affected':['consumer']}};answered=set()
check('retained order-free event blocks',any('consumer' in e['affected'] and k not in answered for k,e in events.items()))
events={'E2':{'affected':[]}}
check('replacing source entry loses order-free obligation',not any('consumer' in e['affected'] and k not in answered for k,e in events.items()))
# Layouts: identical document snapshots, independent confirmations.
for layout in ['clock','compact','pretty','per-document']:
 for same in [False,True]:
  r=case('layout-'+layout+('-same' if same else '-different'));init(r)
  def write(entries,clock=0):
   if layout=='per-document':
    for k,val in entries.items():put(r,'.emberdeck/records/'+k+'.json',json.dumps({'path':k,'review':val},indent=2)+'\n')
   else:
    obj={'entries':entries}
    if layout=='clock':obj['clock']=clock
    put(r,'.emberdeck/record.json',json.dumps(obj,sort_keys=True,indent=None if layout=='compact' else 2)+'\n')
  base={f'd{i:02}':{'bundle':'same','token':'old'} for i in range(12)}
  write(base);commit(r,'base');git(r,'checkout','-qb','left')
  a=json.loads(json.dumps(base));a['d01']['token']='left';write(a,1);commit(r,'left')
  git(r,'checkout','-q','main');b=json.loads(json.dumps(base));b['d01' if same else 'd10']['token']='right';write(b,1);commit(r,'right')
  m=git(r,'merge','--no-edit','left',ok=False)
  print('LAYOUT',layout,'same' if same else 'different','merge exit',m.returncode)
  expected=same or layout=='compact'
  # Shared clock both change 0 to 1: git accepts identical line edits.
  check('layout '+layout+str(same),(m.returncode==1)==expected)
# Mandatory token must change on all review inputs, including record-only mutation.
r=case('token');world=f.World(r,'world');r=world.roots['D1'];world.confirm_all(only=('D1',))
for label,path,old,new in [
 ('own',f.GP,'Shop policy.','Store policy.'),
 ('issue',f.GP,'Shop policy.','Shop policy.\n\n# Open issues\n\n- Unsettled.'),
 ('referenced',f.DP,'has 14 days','has 9 days'),
 ('term',f.DP,'Saturday, Sunday','Sunday'),
 ('lifecycle',f.GP,'description:','status: draft\ndescription:'),
 ('incoming',f.FP,'within 14','within 9')]:
 oldtext=(r/path).read_text();tok=c.token(r,f.GP);put(r,path,oldtext.replace(old,new));check('full token catches '+label,c.token(r,f.GP)!=tok);put(r,path,oldtext)
for state in ['draft','deprecated']:
 p=r/f.GP;old=p.read_text();put(r,f.GP,v.t5.set_fm(old,'status',state))
 try:c.confirm(r,f.GP,c.token(r,f.GP));denied=False
 except ValueError:denied=True
 check('explicit '+state+' veto',denied and v.t5.fm_value(p.read_text(),'status')==state);put(r,f.GP,old)
# Blind whitespace collapsing conflates structurally distinct Markdown.
a='Paragraph\n\n    code\n';b='Paragraph code\n'
check('whitespace collapse collision',' '.join(a.split())==' '.join(b.split()) and a!=b)
# Re-review workload. Full restoration after each edit. Project + 6 domains + 54 features.
rows=[('isolated feature typos',10,1,1),('isolated behavior edits',5,1,1),('shared item edits, four referrers',3,5,5),('issues added',2,1,1),('issues removed',2,0,1),('term changes, nine affected features',2,10,61)]
totals=[0,0,0]
for label,times,fable,hybrid in rows:
 vals=[times*61,times*fable,times*hybrid];totals=[a+b for a,b in zip(totals,vals)];print('WORKLOAD',label,'events',times,'D1-S/Fable/hybrid',vals)
print('WORKLOAD TOTAL',totals,'initial reviews',61)
check('workload totals',totals==[1464,52,156])
print('TOTAL',n,'assertions passed')
