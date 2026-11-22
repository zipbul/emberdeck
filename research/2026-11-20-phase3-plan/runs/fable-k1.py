import os, re, sys, posixpath
SNAP=os.path.dirname(os.path.abspath(__file__))+"/../snap"
B={"emberdeck docs/":SNAP+"/docs","trial v13-a":SNAP+"/research/2026-11-08-template-trial/emberdeck-v13-a/docs-v14","trial v13-b":SNAP+"/research/2026-11-08-template-trial/emberdeck-v13-b/docs-v14"}
LINK=re.compile(r"\]\(([^)\s]*)\)")
def load(root):
    docs={}
    for d,_,fs in os.walk(root):
        for f in fs:
            if f.endswith(".md") and f not in("index.md","log.md"): p=os.path.join(d,f); docs[os.path.relpath(p,root).replace(os.sep,"/")]=open(p).read()
    return docs
def parse(docs):
    items={}; terms={}; issues=[]; doclinks={d:set() for d in docs}
    for d,t in docs.items():
        body=t.split("\n---\n",1)[1] if t.startswith("---\n") else t
        sec=None; cur=None
        for line in body.split("\n"):
            if line.startswith("# "): sec=line[2:].strip(); cur=None; continue
            if line.startswith("## "):
                cur={"doc":d,"kind":sec,"title":line[3:].strip(),"lines":[],"id":None}
                m=re.match(r'## <a name="([0-9a-f-]{36})"></a>',line)
                if m and sec in("Rules","Decisions","Requirements"): cur["id"]=m.group(1); items[cur["id"]]=cur
                continue
            if cur is not None and sec in("Rules","Decisions","Requirements"):
                cur["lines"].append(line); m=re.match(r"- ID: (\S+)",line)
                if m: cur["id"]=m.group(1); items[cur["id"]]=cur
            if sec=="Terms":
                m=re.match(r"- \*\*(.+?)\*\*",line)
                if m: terms[m.group(1).lower()]=d
            if sec=="Open issues" and line.startswith("- "): issues.append((d,line))
        for m in LINK.finditer(body):
            dest=m.group(1).split("#")[0]
            if dest.endswith(".md"):
                tgt=posixpath.normpath(posixpath.join(posixpath.dirname(d),dest))
                if tgt in docs and tgt!=d: doclinks[d].add(tgt)
    for it in items.values():
        text="\n".join(it["lines"]); it["text"]=text
        it["refs"]=set(m.group(1).split("#")[1] for m in LINK.finditer(text) if "#" in m.group(1))&set(items)-{it["id"]}
        it["foot"]=set(re.findall(r"\[\^([^\]]+)\]",text))
    return items,terms,issues,doclinks
def closure(start,edges):
    seen=set(); todo=list(start)
    while todo:
        x=todo.pop()
        if x in seen: continue
        seen.add(x); todo+=list(edges.get(x,()))
    return seen
for name,root in B.items():
    docs=load(root); items,terms,issues,doclinks=parse(docs)
    reqs=[i for i in items.values() if i["kind"]=="Requirements"]; decs=[i for i in items.values() if i["kind"]=="Decisions"]; rules=[i for i in items.values() if i["kind"]=="Rules"]
    edges={i["id"]:i["refs"] for i in items.values()}
    dclos={d:closure([d],doclinks) for d in docs}
    print(f"== {name}: {len(docs)} documents, {len(reqs)} requirements, {len(decs)} decisions, {len(rules)} rules, {len(terms)} terms, {len(issues)} open-issue bullets")
    print("   document closures (documents reachable, itself included):",sorted(len(v) for v in dclos.values()))
    # places where a meaning change escapes (b) = item text + directly referenced items' text
    deep=sum(len(closure(r["refs"],edges)-r["refs"]-{r["id"]}) for r in reqs)
    tuse=sum(1 for r in reqs for lab in terms if re.search(r"\b"+re.escape(lab),r["text"].lower()))
    foot=sum(len(r["foot"]) for r in reqs)
    aff=sum(1 for r in reqs for d,b in issues if r["id"] in b)
    print(f"   (b) blind spots over the {len(reqs)} requirement links: items reachable only through a second reference {deep}; term labels used in the text {tuse}; footnotes cited {foot}; open-issue bullets that name the requirement {aff}")
    # single-edit experiment: edit each item once; which requirement links are flagged
    tot={"a":[0,0],"b":[0,0],"b*":[0,0],"c":[0,0],"own":[0,0]}; flagged={"a":0,"b":0,"b*":0,"c":0,"own":0}; nontrivial=0; edits=0
    for e in items.values():
        edits+=1
        for r in reqs:
            truth = e["id"]==r["id"] or e["id"] in closure(r["refs"],edges)
            fa = e["doc"] in dclos[r["doc"]]
            fb = e["id"]==r["id"] or e["id"] in r["refs"]
            fbs= truth
            cdocs={r["doc"]}|{items[x]["doc"] for x in closure(r["refs"],edges)}
            fc = e["doc"] in cdocs
            fo = e["doc"]==r["doc"]
            for k,f in (("a",fa),("b",fb),("b*",fbs),("c",fc),("own",fo)):
                flagged[k]+=f
                if truth and not f: tot[k][0]+=1
                if f and not truth: tot[k][1]+=1
    n=edits*len(reqs)
    print(f"   one edit per item: {edits} edits x {len(reqs)} links = {n} pairs. [missed, false suspects] and suspects raised:")
    for k,lab in (("a","(a) owning document's token"),("own","(o) owning document's fingerprint only"),("c","(c) fingerprints of the documents the item's references reach"),("b","(b) item text + one level"),("b*","(b*) item text, transitive")):
        print(f"      {lab:62} {tot[k]}  raised {flagged[k]}")
    print("   documents an item's references reach, itself included, per requirement:",sorted(len({r["doc"]}|{items[x]["doc"] for x in closure(r["refs"],edges)}) for r in reqs))
    # decisions not referenced by any requirement (K3)
    refd=set(x for r in reqs for x in closure(r["refs"],edges))
    print(f"   decisions no requirement reaches by reference: {sum(1 for d in decs if d['id'] not in refd)} of {len(decs)}; reached directly: {sum(1 for d in decs if any(d['id'] in r['refs'] for r in reqs))}")
