// scope.ts: what the reopening rule of final-proposal.md 3.5 reopens on the saved round 6 data.
// usage: bun scope.ts   (reads ../t6 and ../data, writes scope.json beside itself)
import { readFileSync, writeFileSync, existsSync } from "node:fs";
const HERE = import.meta.dir, R6 = HERE + "/..", T = R6 + "/t6";
const J = (p: string) => JSON.parse(readFileSync(p, "utf8"));
type Part = { key: string; doc: string; kind: string; name: string; title: string; bytes: number; items: string[]; terms: string[]; docs: string[]; affects: string[]; text: string };
const parts: Part[] = J(T + "/base/parts.json");
const byKey = new Map(parts.map((p) => [p.key, p]));
const ITEM = ["rule", "decision", "requirement"];
const itemKey = new Map<string, string>(); for (const p of parts) if (ITEM.includes(p.kind)) itemKey.set(p.name, p.key);
const termKey = new Map<string, string>(); for (const p of parts) if (p.kind === "term") termKey.set(p.doc + "#" + p.name, p.key);
const docType = (d: string) => d === "docs/project.md" ? "Project" : /^docs\/([^/]+)\/\1\.md$/.test(d) ? "Domain" : "Feature";
const domainOf = (d: string) => d === "docs/project.md" ? null : d.split("/")[1];
const docs = [...new Set(parts.map((p) => p.doc))].sort();
const scopeDocs = (d: string) => docType(d) === "Project" ? docs : docType(d) === "Domain" ? docs.filter((x) => domainOf(x) === domainOf(d)) : [d];
const ancestors = (d: string) => docType(d) === "Project" ? [] : docType(d) === "Domain" ? ["docs/project.md"] : ["docs/" + domainOf(d) + "/" + domainOf(d) + ".md", "docs/project.md"];

// written links of a part: item references, term links, Affects names (all resolved to part keys)
const out = new Map<string, Set<string>>();
for (const p of parts) {
  const s = new Set<string>();
  for (const i of p.items) s.add(itemKey.get(i)!);
  for (const t of p.terms) s.add(termKey.get(t)!);
  for (const a of p.affects) s.add(itemKey.get(a)!);
  s.delete(p.key); out.set(p.key, s);
}
const referrers = new Map<string, Set<string>>(parts.map((p) => [p.key, new Set<string>()]));
for (const [k, s] of out) for (const t of s) referrers.get(t)!.add(k);
// reach: everything a part reaches through written links, at any depth (item, term and Affects links; a link to a document without an item reaches every item of it)
const itemsOfDoc = new Map<string, string[]>(); for (const p of parts) if (ITEM.includes(p.kind)) (itemsOfDoc.get(p.doc) ?? itemsOfDoc.set(p.doc, []).get(p.doc)!).push(p.key);
function reach(k: string, withDocLinks: boolean): Set<string> {
  const seen = new Set<string>([k]), q = [k];
  while (q.length) { const c = q.pop()!; const nx = new Set(out.get(c)!); if (withDocLinks) for (const d of byKey.get(c)!.docs) for (const i of itemsOfDoc.get(d) ?? []) nx.add(i);
    for (const n of nx) if (!seen.has(n)) { seen.add(n); q.push(n); } }
  seen.delete(k); return seen;
}
const reachL = new Map(parts.map((p) => [p.key, reach(p.key, false)]));
const reachD = new Map(parts.map((p) => [p.key, reach(p.key, true)]));
const reachers = (x: string, m: Map<string, Set<string>>) => parts.filter((p) => m.get(p.key)!.has(x)).map((p) => p.key);

const SCOPEKINDS = { rdt: ["rule", "decision", "term"], rd: ["rule", "decision"], all: ["rule", "decision", "term", "requirement"] };
const triggers = (k: string, kinds: string[]) => { const p = byKey.get(k); return !!p && kinds.includes(p.kind) && docType(p.doc) !== "Feature"; };
const scopeDown = (C: string[], kinds: string[]) => { const s = new Set<string>(); for (const c of C) if (triggers(c, kinds)) { const sd = scopeDocs(byKey.get(c)!.doc); for (const p of parts) if (sd.includes(p.doc)) s.add(p.key); } return s; };
// the parts a part's scope puts above it: rules, decisions and terms of its ancestor documents (and of its own document when that is a Project or Domain document)
const above = (k: string, kinds: string[], own: boolean) => { const p = byKey.get(k)!; const ds = [...ancestors(p.doc), ...(own && docType(p.doc) !== "Feature" ? [p.doc] : [])]; return new Set(parts.filter((x) => ds.includes(x.doc) && kinds.includes(x.kind) && x.key !== k).map((x) => x.key)); };
const bytes = (s: Iterable<string>) => { let n = 0; for (const k of s) n += byKey.get(k)?.bytes ?? 0; return n; };
const TOTAL = { parts: parts.length, bytes: bytes(parts.map((p) => p.key)) };

function sets(C: string[]) {
  const Cx = C.filter((k) => byKey.has(k));
  const direct = new Set<string>(); for (const c of Cx) for (const r of referrers.get(c)!) direct.add(r);
  const ctxL = new Set<string>(); for (const c of Cx) for (const r of reachers(c, reachL)) ctxL.add(r);
  const ctxD = new Set<string>(); for (const c of Cx) for (const r of reachers(c, reachD)) ctxD.add(r);
  const back = new Set<string>(); for (const c of Cx) for (const r of out.get(c)!) back.add(r);
  const backAll = new Set<string>(); for (const c of Cx) for (const r of reachL.get(c)!) backAll.add(r);
  const up = new Set<string>(); for (const c of Cx) for (const r of above(c, SCOPEKINDS.rdt, true)) up.add(r);
  return { Cx, direct, ctxL, ctxD, back, backAll, up, down: scopeDown(Cx, SCOPEKINDS.rdt), downRD: scopeDown(Cx, SCOPEKINDS.rd), downAll: scopeDown(Cx, SCOPEKINDS.all) };
}
const U = (...ss: Iterable<string>[]) => { const s = new Set<string>(); for (const x of ss) for (const k of x) s.add(k); return s; };

// ---- the trial's cases
const caseinfo: any[] = J(T + "/cases/caseinfo.json");
const score = J(R6 + "/data/score-final/S11.pin.r1.json");
const pins = readFileSync(R6 + "/data/pincheck.jsonl", "utf8").trim().split("\n").map((l) => JSON.parse(l));
const markOf = (kc: string, n: number, part: string) => { const rows = pins.filter((r) => r.role === "claim" && r.keyCase === kc && r.n === n && r.part === part && r.built); if (!rows.length) return "source/none computed"; return rows.some((r) => r.linkPin) ? "link" : rows.some((r) => r.wordPins.length) ? "word" : "none"; };
const out2: any = { total: TOTAL, docs: docs.map((d) => ({ doc: d, type: docType(d), parts: parts.filter((p) => p.doc === d).length, bytes: bytes(parts.filter((p) => p.doc === d).map((p) => p.key)) })), cases: [], claims: [] };
for (const c of score.cases) {
  let C: string[] = [], added: string[] = [], removed: string[] = [], other: any[] = [], sources: any[] = [];
  const citing = new Set<string>();
  for (const b of c.builds) { const f = T + "/maps/" + b.id + ".json";
    if (!existsSync(f)) { const m = J(T + "/maps/" + b.id + ".SRC.json"); sources.push(...m.changedSources); for (const u of Object.values<any>(m.units)) for (const h of Object.values<any>(u.handles)) citing.add(h.key); continue; }
    const m = J(f); C.push(...m.changed); added.push(...m.added); removed.push(...m.removed); other.push(...m.other); sources.push(...m.sources); }
  C = [...new Set(C)];
  const s = sets(C);
  const V0 = U(s.Cx, s.direct), V2 = U(V0, s.down), V1 = U(s.Cx, s.ctxD), V3 = U(V1, s.down);
  const row: any = { case: c.case, family: c.family, kind: c.kind, class: c.class, changed: C, changedKinds: C.map((k) => (byKey.get(k)?.kind ?? "?") + "@" + docType(k.split("#")[0])), added, removed, other: other.length, sources,
    scopeTrigger: C.filter((k) => triggers(k, SCOPEKINDS.rdt)), links: { parts: V0.size, bytes: bytes(V0) }, linksScope: { parts: V2.size, bytes: bytes(V2) }, context: { parts: V1.size, bytes: bytes(V1) }, contextScope: { parts: V3.size, bytes: bytes(V3) },
    packetOfChanged: { parts: U(s.back, s.up).size, bytes: bytes(U(s.back, s.up)), linked: s.back.size, above: s.up.size }, citingChangedSource: { parts: citing.size, bytes: bytes(citing) } };
  out2.cases.push(row);
  for (const cl of c.claims) {
    const k = cl.part;
    const r = { case: c.case, n: cl.n, part: k, scored: cl.scored, mark: markOf(c.case, cl.n, k), namedOpus: !!(cl.named?.opus?.S || cl.named?.opus?.L), namedCodex: !!(cl.named?.codex?.S || cl.named?.codex?.L), askedCodex: !!cl.asked?.codex,
      isChanged: s.Cx.includes(k), direct: s.direct.has(k), context: s.ctxD.has(k), contextLinksOnly: s.ctxL.has(k), down: s.down.has(k), downRD: s.downRD.has(k), downAll: s.downAll.has(k), back: s.back.has(k), backAny: s.backAll.has(k), up: s.up.has(k), citesChangedSource: citing.has(k), kind: byKey.get(k)?.kind ?? "?", doc: k.split("#")[0], inBase: byKey.has(k) };
    out2.claims.push(r);
  }
}
// ---- every part as a one-part edit
const q = (a: number[], f: number) => { const s = [...a].sort((x, y) => x - y); return s[Math.min(s.length - 1, Math.ceil(f * s.length) - 1)]; };
const stat = (a: number[]) => ({ n: a.length, median: q(a, 0.5), mean: +(a.reduce((x, y) => x + y, 0) / a.length).toFixed(1), p90: q(a, 0.9), max: Math.max(...a) });
const docsOf = (V: Set<string>) => new Set([...V].map((k) => k.split("#")[0])).size;
const one: any = { linksDocs: [], linksScopeDocs: [], contextDocs: [], contextScopeDocs: [], chain: [], chainB: [], chainScope: [], chainScopeB: [], soloPacketB: [], links: [], linksScope: [], context: [], contextScope: [], linksB: [], linksScopeB: [], contextB: [], contextScopeB: [], packetLinked: [], packetAbove: [], packetAboveB: [] };
const trig = { rdt: 0, rd: 0, all: 0, byKindType: {} as Record<string, number>, project: 0, domain: 0 };
for (const p of parts) {
  const s = sets([p.key]); const V0 = U(s.Cx, s.direct), V2 = U(V0, s.down), V1 = U(s.Cx, s.ctxD), V3 = U(V1, s.down);
  { const Vc = U(s.Cx, s.ctxL), Vcs = U(Vc, s.down); one.chain.push(Vc.size); one.chainB.push(bytes(Vc)); one.chainScope.push(Vcs.size); one.chainScopeB.push(bytes(Vcs)); one.soloPacketB.push(p.bytes + bytes(s.back) + bytes(s.up)); }
  one.links.push(V0.size); one.linksScope.push(V2.size); one.context.push(V1.size); one.contextScope.push(V3.size);
  one.linksDocs.push(docsOf(V0)); one.linksScopeDocs.push(docsOf(V2)); one.contextDocs.push(docsOf(V1)); one.contextScopeDocs.push(docsOf(V3));
  one.linksB.push(bytes(V0)); one.linksScopeB.push(bytes(V2)); one.contextB.push(bytes(V1)); one.contextScopeB.push(bytes(V3));
  one.packetLinked.push(s.back.size); one.packetAbove.push(s.up.size); one.packetAboveB.push(bytes(s.up));
  const kt = p.kind + "@" + docType(p.doc); trig.byKindType[kt] = (trig.byKindType[kt] ?? 0) + 1;
  if (triggers(p.key, SCOPEKINDS.rdt)) { trig.rdt++; if (docType(p.doc) === "Project") trig.project++; else trig.domain++; }
  if (triggers(p.key, SCOPEKINDS.rd)) trig.rd++; if (triggers(p.key, SCOPEKINDS.all)) trig.all++;
}
out2.onePartEdit = Object.fromEntries(Object.entries(one).map(([k, v]) => [k, stat(v as number[])]));
out2.onePartEdit.wholeBundleShare = { links: one.links.filter((x: number) => x === parts.length).length, linksScope: one.linksScope.filter((x: number) => x === parts.length).length, context: one.context.filter((x: number) => x === parts.length).length, contextScope: one.contextScope.filter((x: number) => x === parts.length).length };
out2.scopeTriggers = trig;
// reading if each reopened part is reviewed alone with its own packet (itself, the parts it links to, the rules, decisions and terms above it)
out2.soloPackets = { allPartsBytes: one.soloPacketB.reduce((a: number, b: number) => a + b, 0), perPart: stat(one.soloPacketB),
  byDomain: Object.fromEntries(["code-linkage", "delivery", "trust", "validation"].map((d) => { const ps = parts.filter((x) => domainOf(x.doc) === d); return [d, { parts: ps.length, bytes: bytes(ps.map((x) => x.key)), soloBytes: ps.reduce((a, x) => a + one.soloPacketB[parts.indexOf(x)], 0) }]; })),
  aboveBytesByDoc: Object.fromEntries(docs.map((d) => { const ps = parts.filter((x) => x.doc === d); return [d, ps.length ? bytes(above(ps.find((x) => !["rule", "decision", "term"].includes(x.kind))?.key ?? ps[0].key, SCOPEKINDS.rdt, true)) : 0]; })) };
out2.byKindOfClaim = (() => { const o: any = {}; for (const c of out2.claims) if (c.scored) { const reopened = c.isChanged || c.direct || c.down; const k = c.kind; o[k] ??= { n: 0, reopened: 0 }; o[k].n++; if (reopened) o[k].reopened++; } return o; })();
// ---- how much of the dependence a scope edge asserts is written as a link today
const sc: any[] = [];
for (const p of parts) if (triggers(p.key, SCOPEKINDS.rdt)) { const inScope = parts.filter((x) => scopeDocs(p.doc).includes(x.doc) && x.key !== p.key); const refs = referrers.get(p.key)!; const ctx = reachers(p.key, reachD);
  sc.push({ key: p.key, kind: p.kind, type: docType(p.doc), title: p.title || p.name, inScope: inScope.length, referrers: refs.size, referrersInScope: [...refs].filter((r) => inScope.some((x) => x.key === r)).length, referrersOutOfScope: [...refs].filter((r) => !inScope.some((x) => x.key === r)).length, reachers: ctx.length }); }
out2.scopeItems = sc;
// terms: where defined, who links them
out2.terms = parts.filter((p) => p.kind === "term").map((p) => { const refs = [...referrers.get(p.key)!]; const sd = scopeDocs(p.doc); return { key: p.key, type: docType(p.doc), referrers: refs.length, outOfScope: refs.filter((r) => !sd.includes(byKey.get(r)!.doc)).length, otherDoc: refs.filter((r) => byKey.get(r)!.doc !== p.doc).length }; });
// ---- seeds of r6-neon.md on this bundle
const neon = { b1_u1: ["docs/project.md#decision:0d3504d9"], b1_m1: ["docs/code-linkage/code-review.md#requirement:23831160"], b1_c1: ["docs/validation/okf-conformance.md#requirement:033c1273"] };
const find = (pre: string) => parts.find((p) => p.key.startsWith(pre))!.key;
const neonParts = { "7f401cac": "docs/trust/confirmation.md#requirement:7f401cac", "6bcb2f39": "docs/delivery/instructions.md#requirement:6bcb2f39", "write a document": "docs/delivery/instructions.md#usecase:Write a document", "71df46f2": "docs/delivery/instructions.md#requirement:71df46f2", "d5dc5170": "docs/delivery/instructions.md#requirement:d5dc5170", "36003828": "docs/code-linkage/declarations.md#requirement:36003828", "bf185aa7": "docs/code-linkage/code-review.md#requirement:bf185aa7", "review a declaring file": "docs/code-linkage/code-review.md#usecase:Review a declaring file" };
out2.neon = Object.fromEntries(Object.entries(neon).map(([id, pre]) => { const C = pre.map(find); const s = sets(C); const V0 = U(s.Cx, s.direct), V2 = U(V0, s.down), V1 = U(s.Cx, s.ctxD);
  return [id, { changed: C, links: { parts: V0.size, bytes: bytes(V0) }, linksScope: { parts: V2.size, bytes: bytes(V2) }, context: { parts: V1.size, bytes: bytes(V1) }, direct: [...s.direct],
    named: Object.fromEntries(Object.entries(neonParts).map(([n, pp]) => { const k = parts.find((p) => p.key.toLowerCase().startsWith(pp.toLowerCase()))?.key; return [n, k ? { direct: s.direct.has(k), context: s.ctxD.has(k), down: s.down.has(k), back: s.back.has(k), up: s.up.has(k) } : "not found"]; })) }]; }));
writeFileSync(HERE + "/scope.json", JSON.stringify(out2, null, 1));
console.log("written", HERE + "/scope.json", "cases", out2.cases.length, "claims", out2.claims.length);
