import sys, re, html
from html.parser import HTMLParser
BLOCK = {"p","div","tr","li","h1","h2","h3","h4","h5","h6","br","table","td"}
class P(HTMLParser):
    def __init__(s): super().__init__(); s.out=[]; s.skip=0
    def handle_starttag(s,t,a):
        if t in ("script","style"): s.skip+=1
        if t in BLOCK: s.out.append("\n")
    def handle_endtag(s,t):
        if t in ("script","style"): s.skip-=1
        if t in BLOCK: s.out.append("\n")
    def handle_data(s,d):
        if not s.skip: s.out.append(d)
for f in sys.argv[1:]:
    p=P(); p.feed(open(f,encoding="utf-8").read())
    t="".join(p.out).replace("\xa0"," ")
    t=re.sub(r"[ \t]+"," ",t); t=re.sub(r"\n\s*\n+","\n",t)
    open(f.rsplit(".",1)[0]+".txt","w",encoding="utf-8").write(t)
    print(f, len(t.splitlines()))
