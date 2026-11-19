"""Finite graph model; valid references, matching metadata, fixed term set.
Bindings hash exact synthetic content bytes; B2 is greatest fixed point.
No repository code or documents modified. Records are not recursively hashed.
"""
import hashlib
from copy import deepcopy
G = {'P':set(), 'F1':{'F2'}, 'F2':{'F3','D2'}, 'F3':{'F4'}, 'F4':{'P'},
     'D1':{'D2'}, 'D2':{'D3','F2'}, 'D3':{'D4'}, 'D4':{'P'},
     'U':{'V'}, 'V':{'U','F3'}}
base = {p: (p+' original content').encode() for p in G}
def closure(p):
    seen, todo = {p}, [p]
    while todo:
        for q in G[todo.pop()]-seen:
            seen.add(q); todo.append(q)
    return seen
def binding(p, content, mode):
    members = closure(p) if mode=='c' else {p}|G[p]
    return tuple((q,hashlib.sha256(content[q]).hexdigest()) for q in sorted(members))
def evaluate(content, records, mode, disabled=frozenset()):
    invalid = {p for p in G if records[p]!=binding(p,content,mode)}
    ok = set(G)-invalid-set(disabled)
    while True:
        nxt = {p for p in ok if G[p]<=ok}
        if nxt==ok: return len(invalid),len(G)-len(ok)
        ok=nxt
records = {m:{p:binding(p,base,m) for p in G} for m in 'cd'}
assert all(evaluate(base,records[m],m)==(0,0) for m in 'cd')
print('11 docs; independent edits from all-confirmed baseline; invalidated/not-buildable')
for p in G:
    content=dict(base); content[p]+=b' edited'
    print(p,*(f'{a}/{b}' for a,b in [evaluate(content,records[m],m) for m in 'cd']))
print('cycle F2,D2 closures:', sorted(closure('F2')), sorted(closure('D2')))
print('cycle U,V closures:', sorted(closure('U')), sorted(closure('V')))
assert closure('F2')==closure('D2') and closure('U')==closure('V')
# Renew all and only stale records: all cycles recover, in any order.
for edited in G:
    content=dict(base); content[edited]+=b' edited'
    for m in 'cd':
        rec=deepcopy(records[m])
        for p in reversed(list(G)):
            if rec[p]!=binding(p,content,m): rec[p]=binding(p,content,m)
        assert evaluate(content,rec,m)==(0,0)
print('every edit: renewing stale records restores 11/11, including both cycles')
# A deep leaf change, then renew only pairwise-invalid records in each design.
content=dict(base); content['F4']+=b' edited'
local={p for p in G if records['d'][p]!=binding(p,content,'d')}
for m in 'cd':
    rec=deepcopy(records[m])
    for p in local: rec[p]=binding(p,content,m)
    print('F4 edit then renew '+','.join(sorted(local)),m,evaluate(content,rec,m))
# No supporting record: the greatest fixed point cannot invent confirmation.
for m in 'cd':
    rec=deepcopy(records[m]); rec['F2']=None
    print('missing F2 record',m,evaluate(base,rec,m))
# Withdrawal: independent X, H holds unchanged term set; ordinary B2 empty.
for guard in (False,True):
    historical_terms_match=True; deprecated=True
    gate=historical_terms_match and (not guard or not deprecated)
    print('deprecated term holder; withdrawal guard',guard,'X buildable',gate)
