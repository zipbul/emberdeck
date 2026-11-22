import hashlib, json, os, re, shutil, subprocess, sys

ROOT_SRC = sys.argv[1]
WORK = sys.argv[2]
BIN = sys.argv[3]
UUID = re.compile(rb'@ed\(([0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12})\)')
TOKEN = re.compile(rb'@ed\(')
ID_LINE = re.compile(r'^- ID: ([0-9a-f-]{36})$')
REF = re.compile(r'\]\(([^)#]*)#([0-9a-f-]{36})\)')

def sha(b):
    return hashlib.sha256(b).hexdigest()

def items(bundle):
    out = {}
    for dirpath, _, files in os.walk(bundle):
        if '.emberdeck' in dirpath:
            continue
        for f in files:
            if not f.endswith('.md') or f in ('index.md', 'log.md'):
                continue
            path = os.path.join(dirpath, f)
            doc = os.path.relpath(path, bundle)
            lines = open(path, encoding='utf-8').read().split('\n')
            section, start, title = None, None, None
            def close(end):
                if start is None:
                    return
                block = lines[start:end]
                ident = next((m.group(1) for l in block if (m := ID_LINE.match(l))), None)
                if ident:
                    text = '\n'.join(block)
                    refs = [m.group(2) for m in REF.finditer(text)]
                    out[ident] = {'doc': doc, 'kind': section, 'text': text, 'refs': refs}
            for i, l in enumerate(lines):
                if l.startswith('# '):
                    close(i); start = None; section = l[2:].strip()
                elif l.startswith('## '):
                    close(i); start = i
            close(len(lines))
    return out

def tokens(root, bundle_rel):
    out = subprocess.run([BIN, 'status', '--bundle', bundle_rel], cwd=root, capture_output=True, text=True).stdout
    res = {}
    for line in out.splitlines():
        o = json.loads(line)
        res[os.path.relpath(o['path'], bundle_rel)] = o['token']
    return res

def scan(root, bundle_rel, exclude):
    decls, errors = [], []
    for dirpath, dirs, files in os.walk(root):
        rel_dir = os.path.relpath(dirpath, root)
        dirs[:] = [d for d in dirs if os.path.normpath(os.path.join(rel_dir, d)) not in exclude
                   and d not in ('.git', 'target', '.emberdeck') and os.path.normpath(os.path.join(rel_dir, d)) != bundle_rel]
        for f in files:
            rel = os.path.normpath(os.path.join(rel_dir, f))
            if rel in exclude:
                continue
            full = os.path.join(dirpath, f)
            if os.path.islink(full):
                continue
            data = open(full, 'rb').read()
            if b'\0' in data[:8000]:
                continue
            for m in TOKEN.finditer(data):
                good = UUID.match(data, m.start())
                line = data.count(b'\n', 0, m.start()) + 1
                if good:
                    decls.append((rel, line, good.group(1).decode()))
                else:
                    errors.append((rel, line))
    return decls, errors

def item_context(ident, its):
    it = its[ident]
    parts = [it['text']] + [its[r]['text'] for r in sorted(set(it['refs'])) if r in its and r != ident]
    return sha('\0'.join(parts).encode())

def snapshot_state(root, bundle_rel, exclude):
    bundle = os.path.join(root, bundle_rel)
    its = items(bundle)
    toks = tokens(root, bundle_rel)
    decls, errors = scan(root, bundle_rel, exclude)
    files = {}
    for rel, line, ident in decls:
        files.setdefault(rel, set()).add(ident)
    return its, toks, files, errors

def confirm_all(root, bundle_rel, exclude):
    its, toks, files, _ = snapshot_state(root, bundle_rel, exclude)
    records = {}
    for rel, ids in files.items():
        fp = sha(open(os.path.join(root, rel), 'rb').read())
        records[rel] = {
            'file': fp,
            'links': sorted(ids),
            'docs': {its[i]['doc']: toks[its[i]['doc']] for i in ids if i in its},
            'items': {i: item_context(i, its) for i in ids if i in its},
        }
    return records

def suspects(root, bundle_rel, exclude, records, mode):
    its, toks, files, errors = snapshot_state(root, bundle_rel, exclude)
    out = []
    for rel, ids in files.items():
        rec = records.get(rel)
        fp = sha(open(os.path.join(root, rel), 'rb').read())
        for i in sorted(ids):
            if i not in its:
                out.append((rel, i, 'C2'))
                continue
            if rec is None or i not in rec['links']:
                out.append((rel, i, 'unreviewed')); continue
            if rec['file'] != fp:
                out.append((rel, i, 'code changed')); continue
            if mode == 'document':
                if any(toks.get(d) != t for d, t in rec['docs'].items()):
                    out.append((rel, i, 'documents changed'))
            else:
                if rec['items'].get(i) != item_context(i, its):
                    out.append((rel, i, 'item changed'))
    return out, errors

def main():
    if os.path.exists(WORK):
        shutil.rmtree(WORK)
    shutil.copytree(ROOT_SRC, WORK, ignore=shutil.ignore_patterns('target', '.git'))
    exclude = {'research', 'lints', 'lint-tests', 'ENGINEERING.md', 'PLAN.md', 'tests/fixtures'}
    its = items(os.path.join(WORK, 'docs'))
    reqs = sorted(i for i, v in its.items() if v['kind'] == 'Requirements')
    srcs = sorted(os.path.join(dp, f) for dp, _, fs in os.walk(os.path.join(WORK, 'src')) for f in fs if f.endswith('.rs') and 'tests' not in f)
    # declare each requirement in one source file, round robin, plus a file declaring items of two documents
    for n, r in enumerate(reqs):
        path = srcs[n % len(srcs)]
        with open(path, 'a') as fh:
            fh.write(f'\n// @ed({r})\n')
    print('requirements:', len(reqs), 'declared in files:', len(set(srcs[n % len(srcs)] for n in range(len(reqs)))))
    base = confirm_all(WORK, 'docs', exclude)
    total_links = sum(len(r['links']) for r in base.values())
    print('links:', total_links)
    for mode in ('document', 'item'):
        s, e = suspects(WORK, 'docs', exclude, base, mode)
        print(mode, 'after confirm: suspects', len(s), 'C1', len(e))

    def scenario(name, edit):
        snap = WORK + '.bak'
        shutil.copytree(WORK, snap)
        edit()
        row = [name]
        for mode in ('document', 'item'):
            s, _ = suspects(WORK, 'docs', exclude, base, mode)
            row.append(len(s))
        shutil.rmtree(WORK); shutil.move(snap, WORK)
        print(f'{row[0]:<55} document-token: {row[1]:>3}  item-context: {row[2]:>3}')

    def replace(rel, old, new):
        p = os.path.join(WORK, rel); t = open(p, encoding='utf-8').read()
        assert old in t, (rel, old); open(p, 'w', encoding='utf-8').write(t.replace(old, new, 1))

    one_req = reqs[0]
    doc0 = its[one_req]['doc']
    stmt_line = next(l for l in its[one_req]['text'].split('\n') if l.startswith('- Statement:'))
    scenario(f'edit one requirement Statement ({doc0})', lambda: replace('docs/' + doc0, stmt_line, stmt_line + ' Changed.'))
    scenario('edit Purpose prose of that document', lambda: replace('docs/' + doc0, '# Purpose\n', '# Purpose\n\nAdded sentence.\n'))
    scenario('edit project.md Purpose (in every closure)', lambda: replace('docs/project.md', '# Purpose\n', '# Purpose\n\nAdded sentence.\n'))
    term_doc = next(d for d in ('project.md', 'validation/validation.md') if '# Terms' in open(os.path.join(WORK, 'docs', d)).read())
    scenario(f'edit one term definition ({term_doc})', lambda: replace('docs/' + term_doc, '# Terms\n', '# Terms\n\n- **zzterm**: added.\n'))
    first_src = os.path.relpath(srcs[0], WORK)
    scenario(f'edit a declared code file ({first_src})', lambda: open(os.path.join(WORK, first_src), 'a').write('\nfn added() {}\n'))
    scenario('add an Open issues bullet to that document', lambda: replace('docs/' + doc0, '# Requirements\n', '# Requirements\n') or open(os.path.join(WORK, 'docs', doc0), 'a').write('\n# Open issues\n\n- A new question.\n'))

main()
