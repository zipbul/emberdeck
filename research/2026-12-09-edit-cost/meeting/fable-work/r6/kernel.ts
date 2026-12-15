import { partsOf, SEMANTIC, type Part } from "/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/fable-work/r4/parts.ts";
import { readFileSync, writeFileSync, mkdirSync, existsSync, statSync } from "node:fs";
import { posix } from "node:path";
const REPO = "/home/revil/.claude/jobs/7fbd229b/tmp/r4-fable";
const W = "/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/fable-work";
const OUT = W + "/r6/data"; mkdirSync(OUT, { recursive: true });
const ITEM = ["rule", "decision", "requirement"];
const SEP1 = String.fromCharCode(1), SEP2 = String.fromCharCode(2), SEP3 = String.fromCharCode(3);
type Texts = Record<string, string>;
const sha = (s: string | Uint8Array) => new Bun.CryptoHasher("sha256").update(s).digest("hex");
const HM = new Map<string, string>();
const h = (s: string) => { let v = HM.get(s); if (v === undefined) { v = sha(s).slice(0, 24); HM.set(s, v); } return v; };
const len = (s: string) => Buffer.byteLength(s) + 1;
const { codeLinks, fileSizes } = JSON.parse(readFileSync(W + "/r4/data/codelinks.json", "utf8"));
const filesOf = new Map<string, string[]>();
for (const [f, ls] of Object.entries<any>(codeLinks)) for (const l of ls) { const a = filesOf.get(l.id) ?? []; if (!a.includes(f)) a.push(f); filesOf.set(l.id, a); }
const fileSha0: Record<string, string> = {};
for (const f of Object.keys(codeLinks)) fileSha0[f] = existsSync(REPO + "/" + f) ? sha(readFileSync(REPO + "/" + f)) : "missing";
const isFile = (p: string) => { try { return statSync(REPO + "/" + p).isFile(); } catch { return false; } };
function cites(p: Part, defs?: Map<string, Part>): string[] {
  const out = new Set<string>();
  const txt = [p.text, ...p.notes.map((n) => defs?.get(p.doc + "#definition:" + n)?.text ?? "")].join("\n");
  for (const m of txt.matchAll(/\]\(([^)\s]+)\)/g)) { const t = m[1]; if (/^[a-z]+:/.test(t)) continue; const i = t.indexOf("#"); const pth = i < 0 ? t : t.slice(0, i); if (!pth) continue; const tg = posix.normalize(posix.join(posix.dirname(p.doc), pth)); if (tg.startsWith("docs/") && tg.endsWith(".md")) continue; if (isFile(tg) && tg !== ".git") out.add(tg); }
  for (const m of txt.matchAll(/[\x60]([^\x60\s]+)[\x60]/g)) { const t = m[1]; if (!/[\/.]/.test(t) || t.startsWith("docs/") || t === ".git") continue; if (isFile(t)) out.add(t); }
  for (const m of txt.matchAll(/https:\/\/github\.com\/zipbul\/emberdeck\/blob\/main\/([^\s)>\]]+)/g)) { const t = m[1].split("#")[0]; if (isFile(t)) out.add(t); }
  return [...out].sort();
}
type Opts = { fileSha?: Record<string, string>; cite?: boolean; citeSha?: Record<string, string> };
const citeShaCache = new Map<string, string>();
const citeSha = (f: string, o: Opts) => o.citeSha?.[f] ?? (citeShaCache.get(f) ?? (citeShaCache.set(f, sha(readFileSync(REPO + "/" + f))), citeShaCache.get(f)!));
const pk = (a: string, b: string) => (a < b ? a + SEP1 + b : b + SEP1 + a);
const sKey = (x: string, y: string) => "S|" + (x < y ? x + "|" + y : y + "|" + x);
function state(texts: Texts, o: Opts = {}) {
  const parts = Object.keys(texts).sort().flatMap((d) => partsOf(d, texts[d]));
  const sem = parts.filter((p) => SEMANTIC.includes(p.kind));
  const byKey = new Map(sem.map((p) => [p.key, p]));
  const item = new Map(sem.filter((p) => ITEM.includes(p.kind)).map((p) => [p.name, p]));
  const term = new Map(sem.filter((p) => p.kind === "term").map((p) => [p.doc + "#" + p.name, p]));
  const depsC = new Map<string, Part[]>();
  const deps = (p: Part) => { let d = depsC.get(p.key); if (!d) { d = [...new Set([...p.items.map((x) => item.get(x)), ...p.terms.map((t) => term.get(t))].filter((x): x is Part => !!x && x.key !== p.key))]; depsC.set(p.key, d); } return d; };
  const fsha = o.fileSha ?? fileSha0;
  const defs = new Map(parts.filter((p) => p.kind === "definition").map((p) => [p.key, p]));
  const citesOf = (p: Part) => cites(p, defs);
  const uKey = (p: Part) => { let u = "U|" + h(p.norm); if (o.cite) for (const f of citesOf(p)) u += "|c:" + citeSha(f, o); return u; };
  const keys = new Set<string>(); const jpair = new Set<string>();
  for (const p of sem) {
    const hp = h(p.norm); keys.add(uKey(p));
    for (const q of deps(p)) { keys.add("J|" + hp + "|" + h(q.norm)); jpair.add(pk(p.key, q.key)); }
    if (p.kind === "issue") for (const x of p.affects) { const q = item.get(x); if (q && q.key !== p.key) keys.add("I|" + hp + "|" + h(q.norm)); }
    if (ITEM.includes(p.kind)) for (const f of filesOf.get(p.name) ?? []) keys.add("K|" + hp + "|" + fsha[f]);
  }
  const hs = sem.map((p) => h(p.norm));
  for (let i = 0; i < sem.length; i++) for (let j = i + 1; j < sem.length; j++) if (!jpair.has(pk(sem[i].key, sem[j].key))) keys.add(sKey(hs[i], hs[j]));
  const normSet = new Set(sem.map((p) => p.norm)); const hashSet = new Set(hs);
  const shaSet = new Set(Object.values(fsha));
  const docSig: Record<string, string> = {}; for (const p of parts) docSig[p.doc] = (docSig[p.doc] ?? "") + SEP2 + p.key + SEP3 + p.text;
  return { texts, parts, sem, byKey, item, term, deps, keys, jpair, normSet, hashSet, shaSet, fsha, uKey, docSig, o, citesOf };
}
type St = ReturnType<typeof state>;
function changeSet(b: St, a: St) {
  return { changed: a.sem.filter((p) => b.byKey.has(p.key) && b.byKey.get(p.key)!.norm !== p.norm), added: a.sem.filter((p) => !b.byKey.has(p.key)), removed: b.sem.filter((p) => !a.byKey.has(p.key)) };
}
type CS = ReturnType<typeof changeSet>;
function rFull(b: St, a: St) { const o = new Set<string>(); for (const x of b.sem) if (!a.byKey.has(x.key) && !a.normSet.has(x.norm)) for (const q of a.sem) o.add("R|" + h(x.norm) + "|" + h(q.norm)); return o; }
function full(b: St, a: St, store: Set<string>) { const o = new Set<string>(); for (const k of a.keys) if (!store.has(k)) o.add(k); for (const k of rFull(b, a)) if (!store.has(k)) o.add(k); return o; }
function incremental(a: St, cs: CS, store: Set<string>, changedFiles: string[] = []) {
  const raw = new Set<string>();
  for (const p of [...cs.changed, ...cs.added]) {
    const hp = h(p.norm); raw.add(a.uKey(p));
    for (const q of a.deps(p)) raw.add("J|" + hp + "|" + h(q.norm));
    for (const r of a.sem) if (r.key !== p.key && a.deps(r).some((q) => q.key === p.key)) raw.add("J|" + h(r.norm) + "|" + hp);
    for (const q of a.sem) if (q.key !== p.key && !a.jpair.has(pk(p.key, q.key))) raw.add(sKey(hp, h(q.norm)));
    if (p.kind === "issue") for (const x of p.affects) { const q = a.item.get(x); if (q && q.key !== p.key) raw.add("I|" + hp + "|" + h(q.norm)); }
    if (ITEM.includes(p.kind)) {
      for (const bb of a.sem) if (bb.kind === "issue" && bb.key !== p.key && bb.affects.includes(p.name)) raw.add("I|" + h(bb.norm) + "|" + hp);
      for (const f of filesOf.get(p.name) ?? []) raw.add("K|" + hp + "|" + a.fsha[f]);
    }
  }
  for (const x of cs.removed) for (const q of a.sem) raw.add("R|" + h(x.norm) + "|" + h(q.norm));
  for (const f of changedFiles) for (const [id, fs] of filesOf) if (fs.includes(f)) { const p = a.item.get(id); if (p) raw.add("K|" + h(p.norm) + "|" + a.fsha[f]); }
  if (a.o.cite) for (const f of changedFiles) for (const p of a.sem) if (a.citesOf(p).includes(f)) raw.add(a.uKey(p));
  const opened = new Set([...raw].filter((k) => !store.has(k)));
  return { raw, opened };
}
const describe = (k: string, ...sts: St[]) => { const m = new Map<string, string>(); for (const s of sts) for (const p of s.sem) if (!m.has(h(p.norm))) m.set(h(p.norm), p.key.replace("docs/", "")); return k.split("|").map((x, i) => (i === 0 ? x : m.get(x) ?? (x.startsWith("c:") ? "cite-sha " + x.slice(2, 10) : x.length === 64 ? "file-sha " + x.slice(0, 8) : x))).join(" | "); };
function inputsDiffer(k: string, b: St, a: St) {
  const [t, ...xs] = k.split("|");
  if (t === "R") return !a.hashSet.has(xs[0]) || !b.hashSet.has(xs[1]);
  if (t === "K") return !b.hashSet.has(xs[0]) || !b.shaSet.has(xs[1]);
  if (t === "U") return !b.hashSet.has(xs[0]) || (xs.length > 1 && !b.keys.has(k));
  return xs.some((x) => !b.hashSet.has(x));
}
const byType = (s: Iterable<string>) => { const o: Record<string, number> = {}; for (const k of s) o[k[0]] = (o[k[0]] ?? 0) + 1; return o; };
const MM: Record<string, string[]> = {}; const CNT: Record<string, { scenarios: number; mismatching: number; keys: number }> = {};
const WHERE: Record<string, string[]> = {};
const note = (kind: string, scen: string, ks: string[], sts: St[]) => { const c = (CNT[kind] ??= { scenarios: 0, mismatching: 0, keys: 0 }); c.scenarios++; if (ks.length) { c.mismatching++; c.keys += ks.length; (WHERE[kind] ??= []).push(scen + " (" + ks.length + ")"); const l = (MM[kind] ??= []); for (const k of ks) if (l.length < 5) l.push(scen + ": " + describe(k, ...sts)); } };
function run(name: string, b: St, store: Set<string>, a: St, changedFiles: string[] = []) {
  const cs = changeSet(b, a); const F = full(b, a, store); const I = incremental(a, cs, store, changedFiles);
  note("a.incrementalOnly", name, [...I.opened].filter((k) => !F.has(k)), [a, b]);
  note("a.fullOnly", name, [...F].filter((k) => !I.opened.has(k)), [a, b]);
  note("b.unnecessary(full)", name, [...F].filter((k) => !inputsDiffer(k, b, a)), [a, b]);
  note("b.unnecessary(incremental)", name, [...I.opened].filter((k) => !inputsDiffer(k, b, a)), [a, b]);
  const all = new Set([...a.keys, ...rFull(b, a)]);
  const need = [...all].filter((k) => inputsDiffer(k, b, a) && !store.has(k));
  note("b.missed(full)", name, need.filter((k) => !F.has(k)), [a, b]);
  note("b.missed(incremental)", name, need.filter((k) => !I.opened.has(k)), [a, b]);
  return { cs, F, I };
}
function editPart(texts: Texts, p: Part, word = "indeed"): Texts {
  const t = texts[p.doc]; const i = t.indexOf(p.text); if (i < 0) throw new Error("part text not found " + p.key);
  let nt: string;
  if (p.statement) nt = p.text.replace("- Statement: ", "- Statement: " + word + " ");
  else {
    const L = p.text.split("\n"); const ok = (j: number) => !(p.kind === "usecase" && j === 0) && !/^- ID: /.test(L[j]) && !/^#/.test(L[j]) && L[j].trim().length > 0;
    let k = -1; for (let j = L.length - 1; j >= 0; j--) if (ok(j) && L[j].trim().split(/\s+/).length >= 3) { k = j; break; }
    if (k < 0) for (let j = L.length - 1; j >= 0; j--) if (ok(j)) { k = j; break; }
    if (k < 0) throw new Error("no line to edit " + p.key);
    const line = L[k]; const s = line.lastIndexOf(" "); const lead = line.length - line.trimStart().length;
    L[k] = s > lead && line.slice(lead, s).trim().length ? line.slice(0, s) + " " + word + line.slice(s) : line + " " + word;
    nt = L.join("\n");
  }
  return { ...texts, [p.doc]: t.slice(0, i) + nt + t.slice(i + p.text.length) };
}
const git = (args: string[]) => { const r = Bun.spawnSync(["git", "-C", REPO, ...args], { stdout: "pipe", stderr: "pipe" }); if (r.exitCode !== 0) throw new Error("git " + args.join(" ") + ": " + r.stderr.toString()); return r.stdout.toString(); };
const inBundle = (f: string) => { const segs = f.split("/"); const base = segs[segs.length - 1]; return f.endsWith(".md") && base !== "index.md" && base !== "log.md" && !segs.some((s) => s.startsWith(".")); };
function bundleAt(rev: string): Texts { const o: Texts = {}; for (const f of git(["ls-tree", "-r", "--name-only", rev, "--", "docs"]).split("\n").filter(Boolean)) if (inBundle(f)) o[f] = git(["show", rev + ":" + f]); return o; }
function readRef(): Texts { const o: Texts = {}; for (const f of git(["ls-files", "docs"]).split("\n").filter(Boolean)) if (inBundle(f)) o[f] = readFileSync(REPO + "/" + f, "utf8"); return o; }
function closures(texts: Texts) {
  const out = new Map<string, Set<string>>();
  for (const d of Object.keys(texts)) { const s = new Set<string>(); for (const m of texts[d].matchAll(/\]\(([^)\s]+)\)/g)) { const t = m[1]; if (/^[a-z]+:/.test(t)) continue; const i = t.indexOf("#"); const pth = i < 0 ? t : t.slice(0, i); if (!pth) continue; const tg = posix.normalize(posix.join(posix.dirname(d), pth)); if (tg !== d && tg in texts) s.add(tg); } out.set(d, s); }
  const clo = new Map<string, Set<string>>();
  for (const d of Object.keys(texts)) { const seen = new Set<string>(); const st = [...out.get(d)!]; while (st.length) { const x = st.pop()!; if (seen.has(x) || x === d) continue; seen.add(x); st.push(...out.get(x)!); } clo.set(d, seen); }
  return clo;
}
function t8(name: string, b: St, a: St, opened: Set<string>, cs: CS) {
  const ty = byType(opened);
  const inCS = new Set([...cs.changed, ...cs.added].map((p) => p.key));
  const csBytes = cs.changed.reduce((x, p) => x + len(p.text) + len(b.byKey.get(p.key)!.text), 0) + cs.added.reduce((x, p) => x + len(p.text), 0) + cs.removed.reduce((x, p) => x + len(p.text), 0);
  const others = a.sem.filter((p) => !inCS.has(p.key)).reduce((x, p) => x + len(p.text), 0);
  const scan = (ty.S ?? 0) + (ty.R ?? 0) > 0 ? 11 * csBytes + others : 0;
  const linked = new Set<string>();
  for (const p of [...cs.changed, ...cs.added]) {
    for (const q of a.deps(p)) linked.add(q.key);
    for (const r of a.sem) if (a.deps(r).some((q) => q.key === p.key)) linked.add(r.key);
    if (p.kind === "issue") for (const x of p.affects) { const q = a.item.get(x); if (q) linked.add(q.key); }
    if (ITEM.includes(p.kind)) for (const bb of a.sem) if (bb.kind === "issue" && bb.affects.includes(p.name)) linked.add(bb.key);
  }
  for (const k of inCS) linked.delete(k);
  const uji = (ty.U ?? 0) + (ty.J ?? 0) + (ty.I ?? 0) > 0 ? csBytes + [...linked].reduce((x, k) => x + len(a.byKey.get(k)!.text), 0) : 0;
  const clo = closures(a.texts);
  const docs = new Set([...Object.keys(b.docSig), ...Object.keys(a.docSig)]);
  const changedDocs = [...docs].filter((d) => b.docSig[d] !== a.docSig[d]);
  const reviews = Object.keys(a.texts).filter((d) => changedDocs.includes(d) || [...clo.get(d)!].some((x) => changedDocs.includes(x)));
  const A = reviews.reduce((x, d) => x + Buffer.byteLength(a.texts[d]) + [...clo.get(d)!].reduce((y, e) => y + Buffer.byteLength(a.texts[e]), 0), 0);
  const B1 = scan + uji;
  return { name, changed: cs.changed.length, added: cs.added.length, removed: cs.removed.length, opened: ty, openedTotal: opened.size,
    B: { scanBytes: scan, ujiPacketBytes: uji, judges1: B1, judges2: 2 * B1 },
    A: { changedDocs: changedDocs.length, reviews: reviews.length, bytes: A },
    ratio: { B1_A: A ? +(B1 / A).toFixed(4) : null, B2_A: A ? +((2 * B1) / A).toFixed(4) : null } };
}
const stats = (xs: number[]) => { const s = [...xs].sort((x, y) => x - y); const m = s.length >> 1; return { n: s.length, median: s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2, mean: +(xs.reduce((x, y) => x + y, 0) / xs.length).toFixed(4), max: s[s.length - 1] }; };
let rnd = 20261212; const rand = () => { rnd |= 0; rnd = (rnd + 0x6d2b79f5) | 0; let t = Math.imul(rnd ^ (rnd >>> 15), 1 | rnd); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
const RES: any = { model: {
  keys: "key = type + sha256 (24 hex) of each input's normalised text, in order; S sorts its two; K adds the sha256 of the file; equal to hashing the whole input",
  incremental: "change set by part key: changed (same key, other norm), added, removed; opens U(p), J(p,*), J(*,p), S(p,*) for pairs with no J, I for its bullets or items, K(p,*); removed x opens R(x,*); then drops keys already in the store",
  full: "all keys of the after state, plus R(x,q) for each part x of the before state whose key and whose norm are both gone, against every part q of the after state; minus the store",
  S: "pairs with no J in either direction; an I (Affects) relation does not remove the S pair",
  differs: "an input differs when its normalised text is not the norm of any semantic part of the state the store was made on (for R: the removed text is not in the after state, or q is new); a K input differs also when the file sha is new",
  seed: "mulberry32, seed 20261212",
}, timings: {} as Record<string, number> };
const save = () => writeFileSync(OUT + "/kernel.json", JSON.stringify({ ...RES, counts: CNT, mismatchingScenarios: WHERE, firstMismatches: MM }, null, 1));
const t0 = Date.now();
const refTexts = readRef(); const base = state(refTexts); const baseStore = new Set(base.keys);
RES.base = { documents: Object.keys(refTexts).length, semanticParts: base.sem.length, keys: byType(base.keys) };
const single = new Map<string, { texts: Texts; opened: Set<string>; st: St }>(); const anomalies: string[] = [];
for (const p of base.sem) {
  const tx = editPart(refTexts, p); const a = state(tx); const r = run("single " + p.key, base, baseStore, a);
  const ok = p.kind === "issue" ? r.cs.changed.length === 0 && r.cs.removed.length === 1 && r.cs.added.length === 1 : r.cs.changed.length === 1 && r.cs.changed[0].key === p.key && !r.cs.added.length && !r.cs.removed.length;
  if (!ok) anomalies.push(p.key + " changed " + r.cs.changed.length + " added " + r.cs.added.length + " removed " + r.cs.removed.length);
  single.set(p.key, { texts: tx, opened: r.F, st: a });
}
RES.singles = { scenarios: base.sem.length, editAnomalies: anomalies.length, anomalies: anomalies.slice(0, 5), openedPerEdit: stats([...single.values()].map((x) => x.opened.size)) };
RES.timings.singles = Date.now() - t0; save(); console.error("singles", Date.now() - t0);
const D: any = { pairs: 0, triples: 0, mismatching: 0, unexpectedOpened: 0, expectedNotOpened: 0, first: [] as string[], openedPerMerge: [] as number[] };
function merge(ps: Part[], label: string) {
  let tx = refTexts; for (const p of ps) tx = editPart(tx, p);
  const m = state(tx); const union = new Set(baseStore); const br = new Map<string, number>();
  ps.forEach((p, i) => { const s = single.get(p.key)!; for (const k of s.opened) union.add(k); for (const q of s.st.sem) if (!base.hashSet.has(h(q.norm))) br.set(h(q.norm), i); for (const q of base.sem) if (!s.st.normSet.has(q.norm)) br.set(h(q.norm), i); });
  const r = run(label, base, union, m);
  const all = new Set([...m.keys, ...rFull(base, m)]);
  const exp = new Set([...all].filter((k) => new Set(k.split("|").slice(1).filter((x) => br.has(x)).map((x) => br.get(x))).size >= 2));
  const un = [...r.F].filter((k) => !exp.has(k)); const miss = [...exp].filter((k) => !r.F.has(k));
  D.unexpectedOpened += un.length; D.expectedNotOpened += miss.length; D.openedPerMerge.push(r.F.size);
  if (un.length || miss.length) { D.mismatching++; for (const k of [...un.map((x) => "unexpected " + describe(x, m, base)), ...miss.map((x) => "missing " + describe(x, m, base))]) if (D.first.length < 5) D.first.push(label + ": " + k); }
}
for (let n = 0; n < 200; n++) { const i = Math.floor(rand() * base.sem.length); let j = Math.floor(rand() * base.sem.length); while (j === i) j = Math.floor(rand() * base.sem.length); merge([base.sem[i], base.sem[j]], "pair " + n); D.pairs++; }
for (let n = 0; n < 100; n++) { const ix = new Set<number>(); while (ix.size < 3) ix.add(Math.floor(rand() * base.sem.length)); merge([...ix].map((i) => base.sem[i]), "triple " + n); D.triples++; }
{
  const p = base.sem.find((x) => x.statement && x.statement.split(" ").length > 6 && !x.statement.includes("\n"))!; const q = base.sem.find((x) => x.kind === "requirement" && x.key !== p.key)!;
  const rewrap = (tx: Texts, r: Part) => { const s = r.statement!; const i = s.indexOf(" ", "- Statement: ".length + 2); const ns = s.slice(0, i) + "\n " + s.slice(i); return { ...tx, [r.doc]: tx[r.doc].replace(s, ns) }; };
  const ta = editPart(refTexts, q); const tb = rewrap(refTexts, p); const tm = rewrap(ta, p);
  const sa = state(ta), sb = state(tb), sm = state(tm);
  const union = new Set([...baseStore, ...full(base, sa, baseStore), ...full(base, sb, baseStore)]);
  const r = run("merge edit + re-wrap", base, union, sm);
  D.noMeeting = { case: "branch 1 inserts a word in " + q.key + ", branch 2 re-wraps " + p.key, branch2Opened: full(base, sb, baseStore).size, mergedOpened: r.F.size };
}
D.openedPerMerge = stats(D.openedPerMerge); RES.d = D; RES.timings.merges = Date.now() - t0; save(); console.error("merges", Date.now() - t0);
{
  const ans = (ks: Iterable<string>) => [...ks].map((k) => ({ key: k, verdict: "holds", by: "x/y" }));
  const confirmed = (s: St, answers: { key: string; verdict: string }[]) => {
    const by = new Map<string, Set<string>>(); for (const x of answers) { const v = by.get(x.key) ?? new Set<string>(); v.add(x.verdict); by.set(x.key, v); }
    const missing = [...s.keys].filter((k) => !by.has(k)).length;
    const disputed = [...by].filter(([, v]) => v.size > 1).length;
    const valid = (k: string) => { const [t, ...xs] = k.split("|"); return t.length === 1 && "UJSRIK".includes(t) && xs.length >= 1; };
    const stray = answers.filter((x) => !s.keys.has(x.key) && (!valid(x.key) || (x.key[0] !== "R" && x.key.split("|").slice(1).filter((y) => !y.startsWith("c:") && y.length !== 64).every((y) => s.hashSet.has(y))))).length;
    const failing = answers.filter((x) => s.keys.has(x.key) && x.verdict !== "holds").length;
    return { confirmed: missing === 0 && disputed === 0 && stray === 0 && failing === 0, missing, disputed, stray, failing };
  };
  const all = ans(base.keys);
  const anyP = base.sem.find((p) => base.deps(p).length)!; const q = base.deps(anyP)[0];
  const hist = ans(single.get(base.sem[0].key)!.opened);
  RES.e = { rules: [
    "1 complete: every question of the state has at least one answer in the store",
    "2 one verdict: no key of the store holds answers with different verdicts (a dispute stands until a ruling replaces them), and every question's verdict is holds",
    "3 no stray answer: an answer whose key is not a question of the state is stray when its type is unknown or all its inputs are parts of the state (it answers a question the state does not ask, e.g. an S answer for a pair joined by J); answers with an input not in the state are history (earlier texts, removals), kept for reverts",
  ], cases: {
    full: confirmed(base, all),
    fullPlusHistory: confirmed(base, [...all, ...hist]),
    oneMissing: confirmed(base, all.slice(1)),
    twoDisagree: confirmed(base, [...all, { key: all[0].key, verdict: "fails", by: "z/w" }]),
    strayKey: confirmed(base, [...all, { key: sKey(h(anyP.norm), h(q.norm)), verdict: "holds", by: "x/y" }]),
    strayUnknownType: confirmed(base, [...all, { key: "X|" + h(anyP.norm), verdict: "holds", by: "x/y" }]),
  } };
  save();
}
const C: any[] = [];
function caseRun(name: string, b: St, store: Set<string>, a: St, expect: string, changedFiles: string[] = []) {
  const r = run("case " + name, b, store, a, changedFiles);
  C.push({ name, expect, changeSet: { changed: r.cs.changed.map((p) => p.key), added: r.cs.added.map((p) => p.key), removed: r.cs.removed.map((p) => p.key) }, fullOpened: byType(r.F), incrementalOpened: byType(r.I.opened), equal: r.F.size === r.I.opened.size && [...r.F].every((k) => r.I.opened.has(k)) });
  return r;
}
const step = (f: () => void) => { try { f(); } catch (e) { C.push({ error: String(e) }); } };
step(() => {
  const p = base.sem.find((x) => x.statement && !x.statement.includes("\n") && x.statement.split(" ").length > 6)!;
  const s = p.statement!; const i = s.indexOf(" ", "- Statement: ".length + 2);
  const tw = { ...refTexts, [p.doc]: refTexts[p.doc].replace(s, s.slice(0, i) + "\n " + s.slice(i)) };
  caseRun("re-wrap " + p.key, base, baseStore, state(tw), "nothing opens");
  const e1 = single.get(p.key)!; const store1 = new Set([...baseStore, ...e1.opened]);
  caseRun("revert " + p.key, e1.st, store1, state(refTexts), "nothing opens");
});
step(() => {
  const hasReq = (d: string) => refTexts[d].includes("\n# Requirements\n\n");
  const mv = base.sem.find((x) => x.kind === "requirement" && !/\]\(/.test(x.text) && Object.keys(refTexts).some((d) => d !== x.doc && posix.dirname(d) === posix.dirname(x.doc) && hasReq(d))) ?? base.sem.find((x) => x.kind === "requirement" && !/\]\(/.test(x.text))!;
  const dst = Object.keys(refTexts).find((d) => d !== mv.doc && posix.dirname(d) === posix.dirname(mv.doc) && hasReq(d)) ?? Object.keys(refTexts).find((d) => d !== mv.doc && hasReq(d))!;
  const tm = { ...refTexts, [mv.doc]: refTexts[mv.doc].replace(mv.text + "\n", ""), [dst]: refTexts[dst].replace("\n# Requirements\n\n", "\n# Requirements\n\n" + mv.text + "\n") };
  caseRun("move " + mv.key + " to " + dst, base, baseStore, state(tm), "equal text: nothing should open");
});
step(() => {
  const t = base.sem.find((x) => x.kind === "term" && x.title && base.sem.some((r) => r.terms.includes(x.doc + "#" + x.name)))!;
  caseRun("rename term " + t.key, base, baseStore, state({ ...refTexts, [t.doc]: refTexts[t.doc].replace("**" + t.title + "**", "**" + t.title + " renamed**") }), "U, S of the new term; R of the old; its linkers lose J");
});
step(() => {
  const rd = Object.keys(refTexts).find((d) => refTexts[d].includes("\n# Requirements\n\n"))!;
  const np = "## A new requirement of the trial\n\n- ID: 00000000-0000-4000-8000-000000000001\n- Statement: The tool MUST do one new thing.\n- Rationale: A trial case.\n";
  caseRun("new part in " + rd, base, baseStore, state({ ...refTexts, [rd]: refTexts[rd].replace("\n# Requirements\n\n", "\n# Requirements\n\n" + np + "\n") }), "U, S of the new part");
});
step(() => {
  const rm = base.sem.find((x) => x.kind === "requirement" && base.sem.some((r) => r.items.includes(x.name)))!;
  caseRun("remove " + rm.key, base, baseStore, state({ ...refTexts, [rm.doc]: refTexts[rm.doc].replace(rm.text + "\n", "") }), "R of the removed part against every remaining part");
});
step(() => {
  const td = Object.keys(refTexts).find((d) => refTexts[d].includes("\n# Terms\n\n"))!;
  caseRun("new term in " + td, base, baseStore, state({ ...refTexts, [td]: refTexts[td].replace("\n# Terms\n\n", "\n# Terms\n\n- **zeta widget**: A widget only this trial uses.\n") }), "U, S of the new term");
  const rt = base.sem.find((x) => x.kind === "term" && x.doc === td)!;
  caseRun("remove term " + rt.key, base, baseStore, state({ ...refTexts, [rt.doc]: refTexts[rt.doc].replace(rt.text + "\n", "") }), "R of the removed term");
});
step(() => {
  const od = Object.keys(refTexts).find((d) => refTexts[d].includes("\n# Open issues\n\n") && base.sem.some((x) => x.doc === d && ITEM.includes(x.kind)))!;
  const it = base.sem.find((x) => x.doc === od && ITEM.includes(x.kind))!;
  caseRun("new bullet in " + od + " naming " + it.name, base, baseStore, state({ ...refTexts, [od]: refTexts[od].replace("\n# Open issues\n\n", "\n# Open issues\n\n- A new open question of the trial. Affects: [" + (it.title ?? "x") + "](#" + it.name + ")\n") }), "U, S of the bullet; I(bullet, item)");
});
step(() => {
  const citing = base.sem.map((x) => ({ key: x.key, files: base.citesOf(x) })).filter((x) => x.files.length);
  const files = [...new Set(citing.flatMap((x) => x.files))];
  RES.citations = { partsCiting: citing.length, files: files.length, list: citing.slice(0, 40) };
  if (files.length) {
    const f = files.find((x) => x.startsWith("research/")) ?? files[0]; const users = citing.filter((x) => x.files.includes(f)).map((x) => x.key);
    const cb = state(refTexts, { cite: true }); const cbStore = new Set(cb.keys);
    const ca = state(refTexts, { cite: true, citeSha: { [f]: "0".repeat(64) } });
    caseRun("changed source " + f + " (cited by " + users.length + " parts), U keyed by norm and cited file sha, file in the change set", cb, cbStore, ca, "U of every citing part", [f]);
    C[C.length - 1].plainModelOpened = full(base, state(refTexts), baseStore).size; C[C.length - 1].citingParts = users;
  }
});
step(() => {
  const cf = Object.keys(codeLinks)[0]; const fs2 = { ...fileSha0, [cf]: "f".repeat(64) };
  caseRun("changed code file " + cf + ", change set of parts only", base, baseStore, state(refTexts, { fileSha: fs2 }), "K of each requirement it declares");
  caseRun("changed code file " + cf + ", file in the change set", base, baseStore, state(refTexts, { fileSha: fs2 }), "K of each requirement it declares", [cf]);
});
RES.c = C; RES.timings.cases = Date.now() - t0; save(); console.error("cases", Date.now() - t0);
const COMMITS = ["75fc30e7", "b732dedb", "48ddc62b", "80aa3c86", "e376d8cd", "8e862067", "93443f7a", "c234ffb1", "dc7d65df", "f36f2391", "f499c84a", "164ef0bf", "a46a43e9", "bf746f78", "c7d17db6", "1928ca94"];
const T8: any = { commits: [], seeds: [] };
for (const c of COMMITS) {
  const parent = git(["rev-parse", c + "^1"]).trim(); const b = state(bundleAt(parent)); const a = state(bundleAt(c)); const st = new Set(b.keys);
  const r = run("commit " + c, b, st, a); T8.commits.push(t8(c, b, a, r.F, r.cs));
  writeFileSync(OUT + "/t8.json", JSON.stringify(T8, null, 1));
}
console.error("commits", Date.now() - t0);
const seeds: any[] = JSON.parse(readFileSync(W + "/seeds/seeds.json", "utf8"));
for (const s of seeds) {
  const t = { ...refTexts }; const other: string[] = [];
  for (const e of s.edits) { if (!e.file.startsWith("docs/")) { other.push(e.file); continue; } if (!(e.file in t)) { if (e.old === "") t[e.file] = e.new; continue; } if (!t[e.file].includes(e.old)) throw new Error("seed edit does not apply " + s.id); t[e.file] = t[e.file].replace(e.old, e.new); }
  const a = state(t); const r = run("seed " + s.id, base, baseStore, a);
  const row: any = { id: s.id, nonDocFiles: other, ...t8(s.id, base, a, r.F, r.cs) };
  if (other.length) {
    const cs2: Record<string, string> = {}; for (const e of s.edits) if (!e.file.startsWith("docs/")) { const cur = readFileSync(REPO + "/" + e.file, "utf8"); if (!cur.includes(e.old)) throw new Error("seed source edit does not apply " + s.id); cs2[e.file] = sha(cur.replace(e.old, e.new)); }
    const cb = state(refTexts, { cite: true }); const ca = state(t, { cite: true, citeSha: cs2 }); const r2 = run("seed " + s.id + " (cited sources keyed)", cb, new Set(cb.keys), ca, Object.keys(cs2));
    row.withCitedSourcesKeyed = { opened: byType(r2.F), incrementalOpened: byType(r2.I.opened), citingParts: ca.sem.filter((p) => ca.citesOf(p).some((f) => f in cs2)).map((p) => p.key) };
  }
  T8.seeds.push(row);
}
const sum = (rows: any[]) => ({ B1: stats(rows.map((r) => r.B.judges1)), B2: stats(rows.map((r) => r.B.judges2)), A: stats(rows.map((r) => r.A.bytes)), ratioB1_A: stats(rows.filter((r) => r.ratio.B1_A !== null).map((r) => r.ratio.B1_A)), ratioB2_A: stats(rows.filter((r) => r.ratio.B2_A !== null).map((r) => r.ratio.B2_A)), opened: stats(rows.map((r) => r.openedTotal)) });
T8.summary = { commits: sum(T8.commits), seeds: sum(T8.seeds) };
T8.method = { B: "S and R of one change set: 11 packets that each repeat the change set (old and new text of changed parts, new of added, old of removed) plus every other semantic part once; U, J and I: one packet, the change set plus the parts linked to it; K not counted (code files); 0 when no such question opens", A: "documents whose closure (links between documents, transitive, whole text) holds a changed document or that changed; per review the document plus its closure; a document changed when any of its parts' text differs (managed lines excluded)" };
writeFileSync(OUT + "/t8.json", JSON.stringify(T8, null, 1));
RES.timings.all = Date.now() - t0; save();
console.log(JSON.stringify({ counts: CNT, d: { pairs: D.pairs, triples: D.triples, mismatching: D.mismatching, unexpected: D.unexpectedOpened, missing: D.expectedNotOpened, noMeeting: D.noMeeting }, e: RES.e.cases, t8: T8.summary }, null, 1));
