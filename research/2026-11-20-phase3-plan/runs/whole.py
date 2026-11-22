import os, re, sys, statistics
ID_LINE = re.compile(r'^- ID: ([0-9a-f-]{36})$'); ANCHOR = re.compile(r'^## <a name="([0-9a-f-]{36})"></a>')
REF = re.compile(r'\]\(([^)#\s]*)#([0-9a-f-]{36})\)'); TERM = re.compile(r'^- \*\*([^*]+)\*\*:')
def parse(bundle):
    items, term_refs = {}, set()
    for dp, _, fs in os.walk(bundle):
        for f in fs:
            if not f.endswith('.md') or f in ('index.md','log.md'): continue
            doc = os.path.relpath(os.path.join(dp,f), bundle)
            lines = open(os.path.join(dp,f), encoding='utf-8').read().split('\n')
            section, start, in_term = None, None, False
            def close(end):
                if start is None: return
                blk = lines[start:end]
                m = next((ID_LINE.match(l) or ANCHOR.search(l) for l in blk if ID_LINE.match(l) or ANCHOR.search(l)), None)
                if m: items[m.group(1)] = {'doc': doc, 'kind': section, 'refs': {r.group(2) for r in REF.finditer('\n'.join(blk))}}
            for i,l in enumerate(lines):
                if l.startswith('# '): close(i); start=None; section=l[2:].strip()
                elif l.startswith('## '): close(i); start=i
                if section == 'Terms':
                    if TERM.match(l): in_term = True
                    elif not l.startswith('  '): in_term = False
                    if in_term: term_refs |= {r.group(2) for r in REF.finditer(l)}
            close(len(lines))
    return items, term_refs
def reach(start, items):
    seen, todo = set(start), list(start)
    while todo:
        x = todo.pop()
        for r in items.get(x, {}).get('refs', ()):
            if r in items and r not in seen: seen.add(r); todo.append(r)
    return seen
for name, b in zip(sys.argv[1::2], sys.argv[2::2]):
    items, term_refs = parse(b)
    reqs = [i for i,v in items.items() if v['kind']=='Requirements']
    term_docs = {items[x]['doc'] for x in reach({t for t in term_refs if t in items}, items)}
    rdocs = {r: {items[x]['doc'] for x in reach({r}, items)} for r in reqs}
    without = [sum(1 for r in reqs if items[i]['doc'] in rdocs[r]) for i in items]
    with_terms = [len(reqs) if items[i]['doc'] in term_docs else w for i, w in zip(items, without)]
    print(f"{name}: term definitions reach documents {sorted(term_docs)}; (d) re-opened per item edit: without term reach {100*statistics.mean(without)/len(reqs):.0f}%, with term reach {100*statistics.mean(with_terms)/len(reqs):.0f}%")
