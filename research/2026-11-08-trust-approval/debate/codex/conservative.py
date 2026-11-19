"""Executable design model, not a production CLI. Reuses prototype's partial B0/parser.
No locking, crash recovery, source retrieval, or agent enforcement is implemented.
"""
from pathlib import Path
import hashlib,json,importlib.util
P=Path(__file__).resolve().parent/'research/2026-11-08-trust-approval/sim/v14_no_roles.py'
s=importlib.util.spec_from_file_location('v',P);v=importlib.util.module_from_spec(s);s.loader.exec_module(v)
def digest(value):return hashlib.sha256(json.dumps(value,sort_keys=True,separators=(',',':')).encode()).hexdigest()
def snapshot(root):
 return digest({str(p.relative_to(root)):p.read_bytes().hex() for p in sorted((Path(root)/'docs').rglob('*.md'))})
def record(root):
 p=Path(root)/'.emberdeck/conservative.json'
 return json.loads(p.read_text()) if p.exists() else {'schema':1,'entries':{}}
def token(root,path):return digest({'schema':1,'path':path,'bundle':snapshot(root),'record':record(root)})
def confirm(root,path,given):
 docs,items,*_=v.bundle(root)
 if path not in docs:raise ValueError('missing document')
 if given!=token(root,path):raise ValueError('snapshot changed')
 if v.validate(docs,items):raise ValueError('B0')
 if v.t5.fm_value(docs[path],'status') not in (None,'stable'):raise ValueError('withdrawn/draft')
 rec=record(root);rec['entries'][path]={'bundle':snapshot(root)}
 p=Path(root)/'.emberdeck/conservative.json';p.parent.mkdir(exist_ok=True);p.write_text(json.dumps(rec,sort_keys=True))
def status(root):
 docs,items,foot,issues,terms=v.bundle(root);rec=record(root);h=snapshot(root)
 confirmed={p:rec['entries'].get(p,{}).get('bundle')==h and v.t5.fm_value(text,'status') in (None,'stable') for p,text in docs.items()}
 deps={p:set(v.facts(p,docs,items,foot,issues,terms)['ref_docs'])|{q for _,q in terms.values()} for p in docs}
 good={p for p in docs if confirmed[p] and not v.validate(docs,items)}
 while True:
  nxt={p for p in good if deps[p]<=good}
  if nxt==good:break
  good=nxt
 return {p:{'confirmed':confirmed[p],'buildable':p in good} for p in docs}
