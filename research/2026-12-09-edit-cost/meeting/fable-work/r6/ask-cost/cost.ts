// cost.ts: what each reopening design reads per edit kind, what deterministic candidate rules reach, and whether
// a claim was named when the part it needs was in the same packet. Reads saved round 6 data only; runs no model.
// usage: bun cost.ts   (reads ../t6, ../data, ../review-final/scope.json; writes cost.json beside itself)
import { readFileSync, writeFileSync } from "node:fs";
const HERE = import.meta.dir, R6 = HERE + "/..", T = R6 + "/t6";
const J = (p: string) => JSON.parse(readFileSync(p, "utf8"));
type Part = { key: string; doc: string; kind: string; name: string; title: string; bytes: number; slice: any; items: string[]; terms: string[]; docs: string[]; affects: string[]; text: string };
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
const out = new Map<string, Set<string>>();
for (const p of parts) { const s = new Set<string>(); for (const i of p.items) { const k = itemKey.get(i); if (k) s.add(k); } for (const t of p.terms) { const k = termKey.get(t); if (k) s.add(k); } for (const a of p.affects) { const k = itemKey.get(a); if (k) s.add(k); } s.delete(p.key); out.set(p.key, s); }
const referrers = new Map<string, Set<string>>(parts.map((p) => [p.key, new Set<string>()]));
for (const [k, s] of out) for (const t of s) referrers.get(t)!.add(k);
const RDT = ["rule", "decision", "term"], RD = ["rule", "decision"];
const above = (k: string) => { const p = byKey.get(k)!; const ds = [...ancestors(p.doc), ...(docType(p.doc) !== "Feature" ? [p.doc] : [])]; return new Set(parts.filter((x) => ds.includes(x.doc) && RDT.includes(x.kind) && x.key !== k).map((x) => x.key)); };
const bytes = (s: Iterable<string>) => { let n = 0; for (const k of s) n += byKey.get(k)?.bytes ?? 0; return n; };
const ndocs = (s: Iterable<string>) => new Set([...s].map((k) => byKey.get(k)!.doc)).size;
const U = (...ss: Iterable<string>[]) => { const r = new Set<string>(); for (const s of ss) for (const k of s) r.add(k); return r; };
const stat = (a: number[]) => { const s = [...a].sort((x, y) => x - y), n = s.length; if (!n) return { n: 0 }; const q = (f: number) => s[Math.min(n - 1, Math.floor(f * n))]; return { n, median: n % 2 ? s[(n - 1) / 2] : (s[n / 2 - 1] + s[n / 2]) / 2, mean: +(s.reduce((x, y) => x + y, 0) / n).toFixed(1), p90: q(0.9), max: s[n - 1], min: s[0] }; };

// ---- tokens
const tok = (t: string) => { const r = new Set<string>(); const spans = t.match(/\x60[^\x60\n]+\x60/g) ?? []; for (const s of spans) r.add(s.toLowerCase());
  const rest = t.replace(/\x60[^\x60\n]+\x60/g, " ").replace(/\]\([^)]*\)/g, "] ").replace(/[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/g, " ");
  for (const w of rest.match(/[A-Za-z][A-Za-z'-]{3,}/g) ?? []) { let x = w.toLowerCase().replace(/'s$/, ""); if (x.length > 4 && x.endsWith("s") && !x.endsWith("ss")) x = x.slice(0, -1); r.add(x); }
  for (const n of rest.match(/\b\d[\d,.]*\d|\b\d\b/g) ?? []) r.add("#" + n);
  return r; };
const ptok = new Map(parts.map((p) => [p.key, tok(p.text)]));
const df = new Map<string, number>(); for (const s of ptok.values()) for (const t of s) df.set(t, (df.get(t) ?? 0) + 1);

// ---- generators
const refsOf = (C: string[]) => { const s = new Set<string>(); for (const c of C) for (const r of referrers.get(c) ?? []) s.add(r); return s; };
const outOf = (C: string[]) => { const s = new Set<string>(); for (const c of C) for (const r of out.get(c) ?? []) s.add(r); return s; };
const aboveOf = (C: string[]) => { const s = new Set<string>(); for (const c of C) for (const r of above(c)) s.add(r); return s; };
const scopeOf = (C: string[], kinds: string[], ok: (k: string) => boolean) => { const s = new Set<string>(); for (const c of C) { const p = byKey.get(c)!; if (kinds.includes(p.kind) && docType(p.doc) !== "Feature" && ok(c)) { const sd = scopeDocs(p.doc); for (const x of parts) if (sd.includes(x.doc)) s.add(x.key); } } return s; };
const sameDoc = (C: string[]) => { const ds = new Set(C.map((c) => byKey.get(c)!.doc)); return new Set(parts.filter((p) => ds.has(p.doc)).map((p) => p.key)); };
const coCite = (C: string[], cap: number) => { const s = new Set<string>(); for (const c of C) for (const r of referrers.get(c) ?? []) { const o = out.get(r)!; if (o.size <= cap) for (const x of o) s.add(x); } return s; };
const couple = (C: string[], cap: number) => { const s = new Set<string>(); for (const c of C) for (const t of out.get(c) ?? []) { const rs = referrers.get(t)!; if (rs.size <= cap) for (const x of rs) s.add(x); } return s; };
const byTokens = (ts: Set<string>, K: number) => { const s = new Set<string>(); const use = [...ts].filter((t) => (df.get(t) ?? 0) <= K); if (!use.length) return s; for (const p of parts) { const pt = ptok.get(p.key)!; if (use.some((t) => pt.has(t))) s.add(p.key); } return s; };
// undirected distance
const nb = (k: string) => U(out.get(k) ?? [], referrers.get(k) ?? []);
const dist = (C: string[]) => { const d = new Map<string, number>(); const q: string[] = []; for (const c of C) { d.set(c, 0); q.push(c); } while (q.length) { const c = q.shift()!; for (const n of nb(c)) if (!d.has(n)) { d.set(n, d.get(c)! + 1); q.push(n); } } return d; };

// ---- cases
const S = J(R6 + "/review-final/scope.json");
const casesRaw: any[] = J(T + "/cases/cases.json"); const editsOf = new Map(casesRaw.map((c) => [c.id, c.edits]));
const fieldsAt = (text: string, i: number, len: number) => { const re = /^- ([A-Z][A-Za-z -]*):/gm; let m: RegExpExecArray | null; const marks: [number, string][] = []; while ((m = re.exec(text))) marks.push([m.index, m[1]]); const f = new Set<string>(); let cur = "head"; for (const [ix, name] of marks) { if (ix <= i) cur = name; } f.add(cur); for (const [ix, name] of marks) if (ix > i && ix < i + len) f.add(name); return f; };
const lineOf = (text: string, i: number, len: number) => { const a = text.lastIndexOf("\n", i) + 1; let b = text.indexOf("\n", i + len); if (b < 0) b = text.length; return text.slice(a, b); };
const KS = [5, 10, 20, 40];
const caseRows: any[] = []; const claimRows: any[] = [];
for (const c of S.cases) {
  const C: string[] = c.changed.filter((k: string) => byKey.has(k));
  const edits: any[] = editsOf.get(c.case) ?? [];
  const fields = new Map<string, Set<string>>(); const diffTok = new Set<string>(), lineTok = new Set<string>(); let located = 0;
  for (const e of edits) {
    const to = tok(e.old), tn = tok(e.new); for (const t of to) if (!tn.has(t)) diffTok.add(t); for (const t of tn) if (!to.has(t)) diffTok.add(t);
    for (const k of C) { const p = byKey.get(k)!; if (p.doc !== e.file) continue; const i = p.text.indexOf(e.old); if (i < 0) continue; located++; const f = fields.get(k) ?? new Set<string>(); for (const x of fieldsAt(p.text, i, e.old.length)) f.add(x); fields.set(k, f); for (const t of tok(lineOf(p.text, i, e.old.length))) lineTok.add(t); }
    for (const t of tn) lineTok.add(t);
  }
  const stmt = (k: string) => fields.get(k)?.has("Statement") ?? false;
  const links = U(C, refsOf(C));
  const scopeF = scopeOf(C, RDT, () => true), scopeN = scopeOf(C, RD, stmt);
  const inputs = U(outOf(C), aboveOf(C));
  const g: Record<string, Set<string>> = { sameDoc: sameDoc(C), coCite: coCite(C, 1e9), coCite10: coCite(C, 10), couple: couple(C, 1e9), couple10: couple(C, 10) };
  for (const K of KS) { g["tok" + K] = byTokens(diffTok, K); g["line" + K] = byTokens(lineTok, K); }
  const d = dist(C);
  const sz = (s: Set<string>) => ({ parts: s.size, bytes: bytes(s), docs: ndocs(s) });
  const base = U(links, scopeN);
  const extra = (s: Set<string>) => { const r = new Set<string>(); for (const k of s) if (!base.has(k) && !inputs.has(k)) r.add(k); return r; };
  const row: any = { case: c.case, family: c.family, kind: c.kind, class: c.class, changed: C.length, changedKinds: c.changedKinds, fields: Object.fromEntries([...fields].map(([k, v]) => [k.slice(-12), [...v]])), editsFound: edits.length, located, diffTok: [...diffTok].map((t) => t + ":" + (df.get(t) ?? 0)), links: sz(links), linksScopeN: sz(base), linksScopeF: sz(U(links, scopeF)), inputs: sz(inputs), read: sz(U(base, outOf([...base]), aboveOf([...base]))), readLinks: sz(U(links, outOf([...links]), aboveOf([...links]))), gen: Object.fromEntries(Object.entries(g).map(([k, s]) => [k, { all: s.size, extra: extra(s).size, extraBytes: bytes(extra(s)) }])) };
  caseRows.push(row);
  for (const cl of S.claims.filter((x: any) => x.case === c.case && x.scored)) {
    const q = cl.part; const r: any = { case: c.case, n: cl.n, part: q, mark: cl.mark, kind: cl.kind, namedOpus: cl.namedOpus, namedCodex: cl.namedCodex, askedCodex: cl.askedCodex, isChanged: C.includes(q), links: links.has(q), scopeN: scopeN.has(q), scopeF: scopeF.has(q), inputs: inputs.has(q), dist: d.has(q) ? d.get(q) : -1, sameDomain: C.some((k) => domainOf(byKey.get(k)!.doc) === domainOf(byKey.get(q)?.doc ?? "")), exists: byKey.has(q) };
    for (const [k, s] of Object.entries(g)) r[k] = s.has(q);
    claimRows.push(r);
  }
}
// ---- coverage
const tally = (rows: any[], f: (r: any) => string) => { const t: Record<string, number> = {}; for (const r of rows) { const k = f(r); t[k] = (t[k] ?? 0) + 1; } return t; };
const first = (r: any, K: number) => r.links ? "1 changed or links to it" : r.scopeN ? "2 scope (Statement of a rule or decision)" : r.inputs ? "3 input of the changed part" : r["tok" + K] ? "4 rare token of the diff" : r.sameDoc ? "5 same document" : r.couple10 ? "6 shares a link target" : r.coCite10 ? "7 shares a referrer" : r["line" + K] ? "8 rare token of the changed line" : "9 none";
const coverage: any = { n: claimRows.length, byFirst: Object.fromEntries(KS.map((K) => [K, tally(claimRows, (r) => first(r, K))])), dist: tally(claimRows, (r) => String(r.dist)) };
const residual = claimRows.filter((r) => !r.links && !r.scopeN && !r.inputs);
coverage.residual = residual.length; coverage.residualByMark = tally(residual, (r) => r.mark);
coverage.alone = Object.fromEntries(["sameDoc", "coCite", "coCite10", "couple", "couple10", ...KS.flatMap((K) => ["tok" + K, "line" + K])].map((k) => [k, { all121: claimRows.filter((r) => r[k]).length, residual: residual.filter((r) => r[k]).length }]));
const combo = (ks: string[]) => residual.filter((r) => ks.some((k) => r[k])).length;
coverage.combos = { "tok20+sameDoc": combo(["tok20", "sameDoc"]), "tok20+sameDoc+couple10": combo(["tok20", "sameDoc", "couple10"]), "tok20+sameDoc+couple10+coCite10": combo(["tok20", "sameDoc", "couple10", "coCite10"]), "tok40+sameDoc+couple10+coCite10": combo(["tok40", "sameDoc", "couple10", "coCite10"]), "line20+sameDoc+couple10+coCite10": combo(["line20", "sameDoc", "couple10", "coCite10"]), "line40+sameDoc+couple+coCite": combo(["line40", "sameDoc", "couple", "coCite"]) };
const unreached = (ks: string[]) => residual.filter((r) => !ks.some((k) => r[k])).map((r) => r.case + " n" + r.n + " " + r.mark + " d" + r.dist + (r.namedOpus ? " O" : " o") + (r.askedCodex ? (r.namedCodex ? "C" : "c") : "."));
coverage.unreachedA = unreached(["tok20", "sameDoc", "couple10", "coCite10"]); coverage.unreachedB = unreached(["line40", "sameDoc", "couple", "coCite"]);
// sizes of candidate sets per case class
const candSet = (row: any, ks: string[]) => 0;
const sizeBy = (kind: string, f: (r: any) => number) => stat(caseRows.filter((r) => r.kind === kind && r.changed > 0).map(f));
const sizes: any = {};
for (const kind of ["harmful", "harmless"]) sizes[kind] = { cases: caseRows.filter((r) => r.kind === kind && r.changed > 0).length, links: sizeBy(kind, (r) => r.links.parts), linksBytes: sizeBy(kind, (r) => r.links.bytes), scopeN: sizeBy(kind, (r) => r.linksScopeN.parts), scopeNBytes: sizeBy(kind, (r) => r.linksScopeN.bytes), scopeF: sizeBy(kind, (r) => r.linksScopeF.parts), readBytes: sizeBy(kind, (r) => r.read.bytes), readLinksBytes: sizeBy(kind, (r) => r.readLinks.bytes), gen: Object.fromEntries(Object.keys(caseRows[0].gen).map((k) => [k, { extraParts: sizeBy(kind, (r) => r.gen[k].extra), extraBytes: sizeBy(kind, (r) => r.gen[k].extraBytes) }])) };
// union candidate set per case for two recipes
const recipe = (c: any, ks: string[]) => { const C: string[] = c.changed.filter((k: string) => byKey.has(k)); return C; };

// ---- census by edit kind
const group = (p: Part) => { const t = docType(p.doc); if (t === "Feature" && (p.kind === "requirement" || p.kind === "usecase")) return "item@Feature"; if (t !== "Feature" && RD.includes(p.kind)) return "ruleOrDecision@" + t; if (p.kind === "term") return "term"; return "other"; };
const census: any = {};
for (const g of ["item@Feature", "ruleOrDecision@Domain", "ruleOrDecision@Project", "term", "other", "all"]) {
  const ps = parts.filter((p) => g === "all" || group(p) === g); const rows = ps.map((p) => { const C = [p.key]; const links = U(C, refsOf(C)); const sN = U(links, scopeOf(C, RD, () => true)); const rd = (s: Set<string>) => U(s, outOf([...s]), aboveOf([...s])); const rl = rd(links), rs = rd(sN); const ex = (s: Set<string>) => [...s].filter((k) => !sN.has(k)).length;
    return { lp: links.size, lb: bytes(links), ld: ndocs(links), sp: sN.size, sb: bytes(sN), sd: ndocs(sN), rlb: bytes(rl), rld: ndocs(rl), rsb: bytes(rs), rsd: ndocs(rs), same: ex(sameDoc(C)), cc10: ex(coCite(C, 10)), cp10: ex(couple(C, 10)) }; });
  census[g] = { n: ps.length, linksParts: stat(rows.map((r) => r.lp)), linksBytes: stat(rows.map((r) => r.lb)), linksDocs: stat(rows.map((r) => r.ld)), scopeParts: stat(rows.map((r) => r.sp)), scopeBytes: stat(rows.map((r) => r.sb)), scopeDocs: stat(rows.map((r) => r.sd)), readLinksBytes: stat(rows.map((r) => r.rlb)), readLinksDocs: stat(rows.map((r) => r.rld)), readScopeBytes: stat(rows.map((r) => r.rsb)), readScopeDocs: stat(rows.map((r) => r.rsd)), sameDocExtra: stat(rows.map((r) => r.same)), coCite10Extra: stat(rows.map((r) => r.cc10)), couple10Extra: stat(rows.map((r) => r.cp10)) };
}
// neighbourhood size by undirected distance
const nbh = parts.map((p) => { const d = dist([p.key]); const c = [0, 0, 0, 0]; for (const v of d.values()) for (let i = 1; i <= 3; i++) if (v <= i && v > 0) c[i]++; return c; });
census.within = { d1: stat(nbh.map((c) => c[1])), d2: stat(nbh.map((c) => c[2])), d3: stat(nbh.map((c) => c[3])) };

// ---- claims that need another part: was that part in the same packet of the 11 packet scan
const fam = ["KG", "KH", "KJ", "KO1", "KO2", "KO3", "KP", "KU1", "KU2"]; const withRows: any[] = [];
for (const f of fam) for (const c of J(T + "/key/" + f + ".json").cases ?? []) for (const cl of c.claims ?? []) { if (!cl.with?.length) continue; const sc = S.claims.find((x: any) => x.case === c.id && x.n === cl.n); if (!sc || !sc.scored) continue; const C: string[] = (S.cases.find((x: any) => x.case === c.id)?.changed ?? []); const p = byKey.get(cl.part); const ws = cl.with.map((w: string) => byKey.get(w)); const together = !!p && ws.every((w: any) => w && (C.includes(w.key) || String(w.slice) === String(p.slice))); const cr = claimRows.find((r) => r.case === c.id && r.n === cl.n);
  withRows.push({ case: c.id, n: cl.n, slice: p?.slice, withSlices: ws.map((w: any) => w ? (C.includes(w.key) ? "changed" : w.slice) : "?"), together, namedOpus: sc.namedOpus, askedCodex: sc.askedCodex, namedCodex: sc.namedCodex, withInBase: cr ? cl.with.every((w: string) => C.includes(w) || U(refsOf(C), outOf(C), aboveOf(C)).has(w)) : null, claimInBase: cr ? (cr.links || cr.scopeN || cr.inputs) : null }); }
for (const r of withRows) { const key = J(T + "/key/" + (S.cases.find((x: any) => x.case === r.case)?.family ?? "KJ") + ".json"); const cl = (key.cases ?? []).find((c: any) => c.id === r.case)?.claims.find((x: any) => x.n === r.n); const q = cl.part; const pk = (k: string) => U(out.get(k) ?? [], byKey.has(k) ? above(k) : []); const rel = (w: string) => (out.get(q)?.has(w) ? "q links to it" : byKey.has(q) && above(q).has(w) ? "above q" : out.get(w)?.has(q) ? "it links to q" : byKey.has(w) && above(w).has(q) ? "q above it" : "none"); r.rel = cl.with.map(rel); r.closed = cl.with.every((w: string) => rel(w) !== "none"); const dq = dist([q]); r.dqw = cl.with.map((w: string) => dq.has(w) ? dq.get(w) : -1); r.sameDocQW = cl.with.map((w: string) => byKey.get(w)?.doc === byKey.get(q)?.doc); }
const wt = (rows: any[]) => ({ n: rows.length, opus: rows.filter((r) => r.namedOpus).length, codexAsked: rows.filter((r) => r.askedCodex).length, codex: rows.filter((r) => r.askedCodex && r.namedCodex).length });
const withSummary = { closed: wt(withRows.filter((r) => r.closed)), closedSplit: wt(withRows.filter((r) => r.closed && !r.together)), notClosed: withRows.filter((r) => !r.closed).map((r) => r.case + " n" + r.n + " rel " + r.rel.join(",") + " d " + r.dqw.join(",") + " sameDoc " + r.sameDocQW.join(",") + (r.namedOpus ? " O" : " o")), rels: withRows.map((r) => r.case + " n" + r.n + ": " + r.rel.join(",") + (r.together ? " [together]" : " [split]") + (r.namedOpus ? " O" : " o")), scoredWithClaims: withRows.length, together: wt(withRows.filter((r) => r.together)), split: wt(withRows.filter((r) => !r.together)), splitList: withRows.filter((r) => !r.together).map((r) => r.case + " n" + r.n + " slice " + r.slice + " with " + r.withSlices.join(",") + (r.namedOpus ? " O" : " o") + (r.askedCodex ? (r.namedCodex ? "C" : "c") : ".")) };
const noWith = claimRows.filter((r) => !withRows.some((w) => w.case === r.case && w.n === r.n)); const noWithSummary = { n: noWith.length, opus: noWith.filter((r) => r.namedOpus).length };

// ---- precision against the key
const harmfulCases = caseRows.filter((r) => r.kind === "harmful" && r.changed > 0), harmless = caseRows.filter((r) => r.kind === "harmless" && r.changed > 0);
const sum = (a: number[]) => a.reduce((x, y) => x + y, 0);
const pr = { scoredClaims: claimRows.length, casesHarmful: harmfulCases.length, casesHarmless: harmless.length,
  today: { partsHarmful: 353 * harmfulCases.length, partsHarmless: 353 * harmless.length },
  links: { partsHarmful: sum(harmfulCases.map((r) => r.links.parts)), partsHarmless: sum(harmless.map((r) => r.links.parts)), claims: claimRows.filter((r) => r.links).length },
  linksScopeN: { partsHarmful: sum(harmfulCases.map((r) => r.linksScopeN.parts)), partsHarmless: sum(harmless.map((r) => r.linksScopeN.parts)), claims: claimRows.filter((r) => r.links || r.scopeN).length },
  linksScopeF: { partsHarmful: sum(harmfulCases.map((r) => r.linksScopeF.parts)), partsHarmless: sum(harmless.map((r) => r.linksScopeF.parts)), claims: claimRows.filter((r) => r.links || r.scopeF).length },
  withInputs: { claims: claimRows.filter((r) => r.links || r.scopeN || r.inputs).length } };
// ---- interface (Statement) against body: where the premises of a claim lie in the claimed part
const segs = (p: Part) => { const re = /^- ([A-Z][A-Za-z -]*):/gm; let m: RegExpExecArray | null; const marks: [number, string][] = []; while ((m = re.exec(p.text))) marks.push([m.index, m[1]]); const r: { f: string; t: string }[] = []; if (!marks.length) return [{ f: "whole", t: p.text }]; r.push({ f: "head", t: p.text.slice(0, marks[0][0]) }); for (let i = 0; i < marks.length; i++) r.push({ f: marks[i][1], t: p.text.slice(marks[i][0], i + 1 < marks.length ? marks[i + 1][0] : p.text.length) }); return r; };
const sq = (s: string) => s.replace(/\s+/g, " ").trim();
const B = (s: string) => Buffer.byteLength(s, "utf8");
const ifaceBytes = (p: Part) => { if (!ITEM.includes(p.kind)) return p.bytes; let n = 0; for (const s of segs(p)) if (s.f === "head" || s.f === "ID" || s.f === "Statement") n += B(s.t); return n; };
const iface: any = { bundleBytes: bytes(parts.map((p) => p.key)), bundleInterfaceBytes: parts.reduce((n, p) => n + ifaceBytes(p), 0), itemBytes: parts.filter((p) => ITEM.includes(p.kind)).reduce((n, p) => n + p.bytes, 0), itemInterfaceBytes: parts.filter((p) => ITEM.includes(p.kind)).reduce((n, p) => n + ifaceBytes(p), 0), fieldBytes: {} as Record<string, number> };
for (const p of parts) if (ITEM.includes(p.kind)) for (const s of segs(p)) iface.fieldBytes[s.f] = (iface.fieldBytes[s.f] ?? 0) + B(s.t);
const premRows: any[] = [];
for (const f of fam) for (const c of J(T + "/key/" + f + ".json").cases ?? []) for (const cl of c.claims ?? []) { const cr = claimRows.find((r) => r.case === c.id && r.n === cl.n); if (!cr) continue; const p = byKey.get(cl.part); if (!p) continue; const ss = segs(p).map((s) => ({ f: s.f, t: sq(s.t) })); const where: string[] = []; for (const pr of cl.premises ?? []) { const x = sq(pr); const hit = ss.find((s) => s.t.includes(x)); if (hit) where.push(hit.f); }
  const item = ITEM.includes(p.kind); const cls = !where.length ? "no premise located" : !item ? "not an item (whole part)" : where.every((w) => w === "Statement" || w === "head" || w === "ID") ? "Statement only" : where.some((w) => w === "Statement") ? "Statement and another field" : "another field only"; premRows.push({ case: c.id, n: cl.n, kind: p.kind, where, cls, reachedBase: cr.links || cr.scopeN || cr.inputs }); cr.premise = cls; }
iface.premises = tally(premRows, (r) => r.cls); iface.premisesOtherFields = tally(premRows.filter((r) => r.cls !== "Statement only" && r.cls !== "not an item (whole part)" && r.cls !== "no premise located").flatMap((r) => r.where.filter((w: string) => w !== "Statement").map((w: string) => ({ w }))), (r) => r.w);
iface.otherFieldClaims = premRows.filter((r) => r.cls === "another field only").map((r) => r.case + " n" + r.n + " " + r.where.join(","));
// scope narrowed further by the words of the diff
const scopeTok: any[] = [];
for (const c of S.cases) { const row = caseRows.find((r) => r.case === c.case); if (!row || row.linksScopeN.parts === row.links.parts) continue; const C: string[] = c.changed.filter((k: string) => byKey.has(k)); const edits: any[] = editsOf.get(c.case) ?? []; const dt = new Set<string>(); for (const e of edits) { const to = tok(e.old), tn = tok(e.new); for (const t of to) if (!tn.has(t)) dt.add(t); for (const t of tn) if (!to.has(t)) dt.add(t); }
  const scope = scopeOf(C, RD, () => true); const hit = new Set([...scope].filter((k) => [...dt].some((t) => ptok.get(k)!.has(t)))); const cls = claimRows.filter((r) => r.case === c.case && r.scopeN && !r.links); scopeTok.push({ case: c.case, kind: c.kind, tokens: [...dt].map((t) => t + ":" + (df.get(t) ?? 0)), scopeParts: scope.size, scopeBytes: bytes(scope), scopeInterfaceBytes: [...scope].reduce((n, k) => n + ifaceBytes(byKey.get(k)!), 0), withToken: hit.size, withTokenBytes: bytes(hit), claimsScopeOnly: cls.length, claimsWithToken: cls.filter((r) => hit.has(r.part)).length, claimsStatementOnly: cls.filter((r) => r.premise === "Statement only" || r.premise === "not an item (whole part)").length }); }
// ---- pairs: for a claim that needs a second part, the written tie between the two and whether a packet built
// around one of them (the part whole, the parts it links to, the Statements of the rules and decisions above it) holds both
const isAboveOf = (u: string, l: string) => { const Up = byKey.get(u), Lp = byKey.get(l); if (!Up || !Lp) return false; const ds = [...ancestors(Lp.doc), ...(docType(Lp.doc) !== "Feature" ? [Lp.doc] : [])]; return ds.includes(Up.doc) && u !== l; };
const pairRows: any[] = [];
for (const f of fam) for (const c of J(T + "/key/" + f + ".json").cases ?? []) for (const cl of c.claims ?? []) { if (!cl.with?.length) continue; const cr = claimRows.find((r) => r.case === c.id && r.n === cl.n); if (!cr) continue; const q = cl.part; const stmtOnly = cr.premise === "Statement only" || cr.premise === "not an item (whole part)";
  const rel = (w: string) => { const W = byKey.get(w), Q = byKey.get(q); if (!W || !Q) return "none"; if (out.get(q)!.has(w)) return "q links to it"; if (out.get(w)!.has(q)) return "it links to q"; if (isAboveOf(w, q)) return RD.includes(W.kind) ? "rule or decision above q" : W.kind === "term" ? "term above q" : "other above q"; if (isAboveOf(q, w)) return RD.includes(Q.kind) ? (stmtOnly ? "q is a rule or decision above it (Statement)" : "q is a rule or decision above it (other field)") : Q.kind === "term" ? "q is a term above it" : "q other above it"; return "none"; };
  const rs: string[] = cl.with.map(rel); const A = ["q links to it", "it links to q", "rule or decision above q", "q is a rule or decision above it (Statement)"], Tm = [...A, "term above q", "q is a term above it"];
  pairRows.push({ id: c.id + " n" + cl.n, ties: rs, held: rs.every((r) => A.includes(r)), heldWithTerms: rs.every((r) => Tm.includes(r)), named: cr.namedOpus || (cr.askedCodex && cr.namedCodex) }); }
const pairs = { n: pairRows.length, held: pairRows.filter((r) => r.held).length, heldWithTerms: pairRows.filter((r) => r.heldWithTerms).length, ties: tally(pairRows.flatMap((r) => r.ties.map((t: string) => ({ t }))), (r) => r.t), unnamed: pairRows.filter((r) => !r.named).map((r) => r.id + ": " + r.ties.join(",") + (r.held ? " held" : r.heldWithTerms ? " held with terms" : " not held")), notHeld: pairRows.filter((r) => !r.heldWithTerms).map((r) => r.id + ": " + r.ties.join(",")) };
writeFileSync(HERE + "/pairs.json", JSON.stringify({ summary: pairs, rows: pairRows }, null, 1));
const res = { pairs, iface, scopeTok, premRows, coverage, sizes, census, withSummary, noWithSummary, pr, caseRows, claimRows, withRows };
writeFileSync(HERE + "/cost.json", JSON.stringify(res, null, 1));
console.log(JSON.stringify({ coverage, withSummary, noWithSummary, pr, missingEdits: caseRows.filter((r) => r.changed > 0 && (!r.editsFound || !r.located)).map((r) => r.case + ":" + r.editsFound + "/" + r.located) }, null, 1));
