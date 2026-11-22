import re,json,shutil,subprocess,hashlib
from pathlib import Path
W=Path(__file__).resolve().parent
S=W.parent.parent/'snap'
BIN=W/'instrumented/target/debug/emberdeck'
U=r'[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}'
def parse(root):
    items={}; docs={}
    for p in sorted((root/'docs').rglob('*.md')):
        if '.emberdeck' in p.parts or p.name in ('index.md','log.md'):continue
        text=p.read_text(); d=str(p.relative_to(root/'docs')); docs[d]=text
        section=None; start=None
        lines=text.splitlines(keepends=True)
        def close(end):
            if start is None:return
            b=''.join(lines[start:end]); m=re.search(r'(?:- ID: |<a name=")('+U+')',b)
            if m:
                # Footnote/reference definitions are document-scoped, not part of the last item.
                b=re.split(r'^\[[^\]]+\]:',b,flags=re.M)[0].rstrip()
                items[m[1]]={'doc':d,'kind':section,'text':b,'refs':set(re.findall(r'#('+U+')',b))-{m[1]}}
        for i,l in enumerate(lines):
            if l.startswith('# '):close(i);start=None;section=l[2:].strip()
            elif l.startswith('## '):close(i);start=i
        close(len(lines))
    return items,docs

def state(root):
    p=subprocess.run([str(BIN),'status'],cwd=root,capture_output=True,text=True)
    assert p.returncode in (0,1),p.stderr
    ts=[l.split('=',1)[1] for l in p.stderr.splitlines() if l.startswith('R2_TERMS=')]
    return {json.loads(l)['path'][5:]:json.loads(l)['token'] for l in p.stdout.splitlines()},ts[-1]

def closure(i,its):
    seen={i};todo=[i]
    while todo:
        for r in its[todo.pop()]['refs']:
            if r in its and r not in seen:seen.add(r);todo.append(r)
    return seen

out={}
for name,src in [('self',S/'docs'),('v13a',S/'research/2026-11-08-template-trial/emberdeck-v13-a/docs-v14'),('v13b',S/'research/2026-11-08-template-trial/emberdeck-v13-b/docs-v14')]:
    root=W/name
    if root.exists():shutil.rmtree(root)
    shutil.copytree(src,root/'docs')
    its,docs=parse(root); req=[i for i in its if its[i]['kind']=='Requirements']; base,term=state(root)
    rows=[]
    for i,it in its.items():
        p=root/'docs'/it['doc']; original=p.read_text()
        stmt=next(l for l in it['text'].splitlines() if l.startswith('- Statement:'))
        p.write_text(original.replace(stmt,stmt+' Changed condition for round-two probe.',1))
        now,nt=state(root);p.write_text(original)
        oracle={r for r in req if r==i or i in its[r]['refs']}
        hits={
          'document':{r for r in req if base[its[r]['doc']]!=now[its[r]['doc']]},
          'text':{r for r in req if r==i},
          'direct':{r for r in req if r==i or i in its[r]['refs']},
          'direct_phase2_terms':{r for r in req if r==i or i in its[r]['refs'] or nt!=term},
          'transitive':{r for r in req if i in closure(r,its)},
        }
        rows.append({'item':i,'doc':it['doc'],'expected':len(oracle),'terms_changed':nt!=term,'methods':{k:{'suspects':len(v),'missed':len(oracle-v),'false':len(v-oracle)} for k,v in hits.items()}})
    prose=[]
    for d in docs:
        p=root/'docs'/d;original=p.read_text();p.write_text(original.replace('# Purpose\n','# Purpose\n\nRound-two editorial note.\n',1));now,nt=state(root);p.write_text(original)
        prose.append({'doc':d,'changed_tokens':sum(base[d]!=now[d] for d in base),'document_false':sum(base[its[r]['doc']]!=now[its[r]['doc']] for r in req),'direct_false':0,'direct_phase2_terms_false':len(req) if nt!=term else 0})
    termdoc=next(d for d,t in docs.items() if '# Terms' in t);p=root/'docs'/termdoc;orig=p.read_text();p.write_text(orig.replace('# Terms\n','# Terms\n\n- **roundtwo**: newly defined term.\n',1));now,nt=state(root);p.write_text(orig)
    out[name]={'items':len(its),'requirements':len(req),'item_mutations':rows,'totals':{k:{metric:sum(row['methods'][k][metric] for row in rows) for metric in ('suspects','missed','false')} for k in rows[0]['methods']},'prose':prose,'term_change':{'document':sum(base[its[r]['doc']]!=now[its[r]['doc']] for r in req),'direct':0,'direct_phase2_terms':len(req) if nt!=term else 0}}
(W/'matrix.json').write_text(json.dumps(out,indent=2))
print(json.dumps({k:{a:b for a,b in v.items() if a!='item_mutations'} for k,v in out.items()},indent=2))
