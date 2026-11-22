import hashlib, os, re, shutil, subprocess, posixpath
W=os.path.dirname(os.path.abspath(__file__)); SNAP=W+"/../snap"; BIN=W+"/repo/target/release/emberdeck"
LINK=re.compile(r"\]\(([^)\s#]*)#([0-9a-f-]{36})\)"); FOOT=re.compile(r"\[\^([^\]]+)\](?!:)")
def load(root):
    out={}
    for d,_,fs in os.walk(root):
        for f in fs:
            if f.endswith(".md") and f not in("index.md","log.md"):
                p=os.path.join(d,f); out[os.path.relpath(p,root).replace(os.sep,"/")]=open(p).read()
    return out
def model(docs):
    items={}; terms=[]; issues=[]; foots={}; bcp=""
    for d,t in docs.items():
        lines=t.split("\n"); sec=None; start=None
        def close(end):
            if start is None: return
            blk="\n".join(lines[start:end]); m=re.search(r"^- ID: ([0-9a-f-]{36})$",blk,re.M) or re.search(r'<a name="([0-9a-f-]{36})"></a>',lines[start])
            if m and sec in("Rules","Decisions","Requirements"): items[m.group(1)]={"doc":d,"kind":sec,"bytes":blk}
        for i,l in enumerate(lines):
            if l.startswith("# "): close(i); start=None; sec=l[2:].strip()
            elif l.startswith("## "): close(i); start=i
            elif sec=="Terms" and l.startswith("- **"): terms.append((d,l))
            elif sec=="Open issues" and l.startswith("- "): issues.append((d,l))
            m=re.match(r"\[\^([^\]]+)\]:",l)
            if m: foots[(d,m.group(1))]=l
            if "BCP 14" in l or "RFC 2119" in l: bcp+=l
        close(len(lines))
    return items,terms,issues,foots,bcp
def context(rid,m):
    items,terms,issues,foots,bcp=m
    def refs(text,doc): return [u for _,u in LINK.findall(text) if u in items]
    seen=set(); todo=[rid]+[u for d,l in terms for u in refs(l,d)]
    while todo:
        x=todo.pop()
        if x in seen: continue
        seen.add(x); todo+=refs(items[x]["bytes"],items[x]["doc"])
    parts=[items[x]["bytes"] for x in sorted(seen)]
    parts+=[foots[(items[x]["doc"],f)] for x in sorted(seen) for f in sorted(set(FOOT.findall(items[x]["bytes"]))) if (items[x]["doc"],f) in foots]
    parts+=[l for d,l in issues if any(u in seen for _,u in LINK.findall(l))]
    parts+=[l for d,l in terms]+[bcp]
    return hashlib.sha256("\0".join(parts).encode()).hexdigest()
def whole(rid,m,docs):
    items=m[0]; seen=set(); todo=[rid]
    while todo:
        x=todo.pop()
        if x in seen: continue
        seen.add(x); todo+=[u for _,u in LINK.findall(items[x]["bytes"]) if u in items]
    return hashlib.sha256("\0".join(docs[d] for d in sorted({items[x]["doc"] for x in seen})).encode()).hexdigest()
root=SNAP+"/research/2026-11-08-template-trial/emberdeck-v13-a/docs-v14"; docs=load(root); m=model(docs)
rid="a4bed679-a336-4976-9a28-ce93be85ea18"; d=m[0][rid]["doc"]; print("requirement:",rid,"in",d)
def trial(name,edit):
    nd=dict(docs); edit(nd); nm=model(nd)
    print(f"  {name:74} 5.4 context changed: {context(rid,m)!=context(rid,nm)!s:5}  whole documents changed: {whole(rid,m,docs)!=whole(rid,nm,nd)}")
print("control edits")
trial("the requirement's Statement",lambda nd: nd.__setitem__(d,nd[d].replace("The product MUST end a period of days","The product MUST end every period of days",1)))
trial("an Open issues bullet that links the requirement",lambda nd: nd.__setitem__(d,nd[d].replace("# Open issues\n",f"# Open issues\n\n- Half-days are undecided. Affects: [Calendar-day deadlines](#{rid})\n",1)))
print("normative edits outside the context")
trial("Open issues: a known gap for this requirement, written without a link",lambda nd: nd.__setitem__(d,nd[d].replace("# Open issues\n","# Open issues\n\n- Known gap: calendar-day deadlines ignore regional public holidays until the holiday feed exists.\n",1)))
pur=re.search(r"# Purpose\n\n(.*?)\n\n",docs[d],re.S).group(1)
trial("Purpose: a non-goal added (\"Not in scope: orders delivered outside the EU\")",lambda nd: nd.__setitem__(d,nd[d].replace(pur,pur+" Not in scope: orders delivered outside the EU.",1)))
other=[x for x in docs if x!=d and x!="project.md"][0]
def move(nd):
    blk=m[0][rid]["bytes"]; nd[d]=nd[d].replace(blk,"",1); nd[other]=nd[other].replace("# Open issues",blk+"\n# Open issues",1) if "# Open issues" in nd[other] else nd[other]+"\n"+blk
print("  (move target:",other,")")
trial("the requirement moved, bytes unchanged, to another document",move)
trial("a use case step for this requirement rewritten",lambda nd: nd.__setitem__(d,re.sub(r"(# Use cases\n.*?\n1\. )([^\n]*)",r"\1Changed step.",nd[d],count=1,flags=re.S)) if "# Use cases" in nd[d] else None)
# frontmatter sources: does check tie the body's footnote to it?
r=W+"/p/src"; shutil.rmtree(r,ignore_errors=True); os.makedirs(r); shutil.copytree(SNAP+"/docs",r+"/docs")
p=r+"/docs/validation/validation.md"; t=open(p).read(); assert "okf-v0.2/SPEC.md\n" in t
open(p,"w").write(t.replace("okf-v0.2/SPEC.md\n","okf-v0.3/SPEC.md\n",1))
o=subprocess.run([BIN,"check"],cwd=r,capture_output=True); print("frontmatter `sources[].resource` changed, footnote left as it was: check exit",o.returncode,o.stdout.decode()[:160].strip())
