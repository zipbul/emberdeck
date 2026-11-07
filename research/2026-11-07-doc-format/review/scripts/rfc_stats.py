import os, re, sys
d = sys.argv[1]
heads = ['Summary','Motivation','Guide-level explanation','Reference-level explanation','Drawbacks','Rationale and alternatives','Prior art','Unresolved questions','Future possibilities']
for lo in (0, 2333, 3000):
    files = [f for f in os.listdir(d) if f.endswith('.md') and f[:4].isdigit() and int(f[:4]) >= lo]
    counts = {h:0 for h in heads}
    for f in files:
        t = open(os.path.join(d,f), encoding='utf-8', errors='replace').read()
        hs = [m.group(1).strip().lower() for m in re.finditer(r'^#{1,3}\s+(.+)$', t, re.M)]
        for h in heads:
            if any(x.startswith(h.lower()) or (h=='Guide-level explanation' and x.startswith('guide level')) for x in hs):
                counts[h]+=1
    print(f'RFC >= {lo}: n={len(files)}', {h:f'{c} ({100*c//len(files)}%)' for h,c in counts.items()})
