from pathlib import Path
import json,re,subprocess
W=Path(__file__).resolve().parent
# Load only reusable helpers, without repeating the mutation suite.
exec((W/'probe.py').read_text().split('out={}')[0])
out={}
for name in ['self','v13a','v13b']:
    root=W/name;its,docs=parse(root);req=[r for r in its if its[r]['kind']=='Requirements'];base,term=state(root)
    chosen=None
    for i,it in its.items():
        cited=re.findall(r'\[\^([^\]]+)\]',it['text'])
        for label in cited:
            if re.search(r'^\[\^'+re.escape(label)+r'\]:',docs[it['doc']],re.M) and any(its[j]['doc']==it['doc'] and '[^'+label+']' in its[j]['text'] for r in req for j in ({r}|its[r]['refs']) if j in its):chosen=(it['doc'],label);break
        if chosen:break
    d,label=chosen;p=root/'docs'/d;orig=p.read_text();line=next(l for l in orig.splitlines() if l.startswith('[^'+label+']:'))
    p.write_text(orig.replace(line,line+' Updated source interpretation.',1));now,nt=state(root);p.write_text(orig)
    affected={r for r in req if any(its[j]['doc']==d and '[^'+label+']' in its[j]['text'] for j in ({r}|its[r]['refs']) if j in its)}
    dh={r for r in req if base[its[r]['doc']]!=now[its[r]['doc']]}
    selected=affected| (set(req) if nt!=term else set())
    out[name]={'definition':d+' [^'+label+']','known_citation_dependents':len(affected),'document_suspects':len(dh),'raw_direct_missed':len(affected),'expanded_direct_missed':0,'expanded_plus_phase2_terms_suspects':len(selected),'expanded_plus_terms_missed':len(affected-selected),'conservative_extra':len(selected-affected),'term_fingerprint_changed':nt!=term}
(W/'definition-results.json').write_text(json.dumps(out,indent=2));print(json.dumps(out,indent=2))
