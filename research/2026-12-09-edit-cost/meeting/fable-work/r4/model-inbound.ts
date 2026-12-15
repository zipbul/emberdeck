// model.ts: the obligations of the round 4 algorithm, their keys, and which of them a change makes necessary.
// usage: bun model.ts <repo> <codelinks.json> <today.json> <out.json>
// An obligation is one question with a closed input (its packet); its key is the content of that input. A recorded
// judgment stays valid while the key can be derived from the bundle. Kinds:
//   T  is the new text of a part the same in meaning as the old one (asked only for a changed part)
//   U  a part against the rules that read it alone; input: the part, the term definitions it links, the footnotes it uses
//   J  a part against what it rests on; input: the part, the parts it references or links (its marked relations)
//   D  a document's own rules (order, placement, scope); input: the document
//   P  a pair of parts: does either bear on the other; input: the two parts. One scan answers all pairs of one part
//   C  a code link: does the code at a declaration carry out its requirement; input: the file, the requirement, what it rests on
import { readFileSync, writeFileSync } from "node:fs";
import { readBundle, bundleParts, SEMANTIC, normalise, type Part } from "./parts.ts";
const [repo, linksPath, todayPath, outPath] = Bun.argv.slice(2);
const { codeLinks, fileSizes } = JSON.parse(readFileSync(linksPath, "utf8"));
const len = (s: string) => Buffer.byteLength(s) + 1;
export function state(texts: Record<string, string>) {
  const parts = bundleParts(texts); const sem = parts.filter((p) => SEMANTIC.includes(p.kind));
  const byKey = new Map(parts.map((p) => [p.key, p]));
  const item = new Map(parts.filter((p) => ["rule", "decision", "requirement"].includes(p.kind)).map((p) => [p.name, p]));
  const term = new Map(parts.filter((p) => p.kind === "term").map((p) => [p.doc + "#" + p.name, p]));
  const note = (p: Part, n: string) => byKey.get(p.doc + "#definition:^" + n);
  const deps = (p: Part): Part[] => [...p.items, ...p.affects].map((x) => item.get(x)).concat(p.terms.map((t) => term.get(t))).filter((x): x is Part => !!x && x.key !== p.key);
  const inbound = (p: Part): Part[] => ["rule", "decision", "requirement"].includes(p.kind) ? sem.filter((q) => q.kind === "issue" && q.affects.includes(p.name)) : [];
  const referrers = new Map<string, Part[]>();
  for (const p of sem) for (const d of deps(p)) { if (!referrers.has(d.key)) referrers.set(d.key, []); referrers.get(d.key)!.push(p); }
  for (const p of sem) for (const q of inbound(p)) { if (!referrers.has(q.key)) referrers.set(q.key, []); referrers.get(q.key)!.push(p); }
  const keys = new Map<string, { kind: string; subject: string; bytes: number }>();
  for (const p of sem) {
    const local = [...p.terms.map((t) => term.get(t)), ...p.notes.map((n) => note(p, n))].filter((x): x is Part => !!x);
    keys.set("U|" + p.key + "|" + p.norm + "|" + local.map((x) => x.key + "=" + x.norm).sort().join("|"), { kind: "U", subject: p.key, bytes: len(p.text) + local.reduce((a, x) => a + len(x.text), 0) });
    const d = [...deps(p), ...inbound(p)];
    if (d.length) keys.set("J|" + p.key + "|" + p.norm + "|" + d.map((x) => x.key + "=" + x.norm).sort().join("|"), { kind: "J", subject: p.key, bytes: len(p.text) + d.reduce((a, x) => a + len(x.text), 0) });
  }
  for (const doc of Object.keys(texts)) keys.set("D|" + doc + "|" + parts.filter((p) => p.doc === doc).map((p) => p.key + "=" + p.norm).join("|"), { kind: "D", subject: doc, bytes: Buffer.byteLength(texts[doc]) });
  for (const [f, links] of Object.entries<any>(codeLinks)) for (const l of links) {
    const p = item.get(l.id); if (!p) continue; const d = deps(p);
    const iss = sem.filter((q) => q.kind === "issue" && q.affects.includes(p.name));
    keys.set("C|" + f + "|" + p.key + "|" + p.norm + "|" + [...d, ...iss].map((x) => x.key + "=" + x.norm).sort().join("|"), { kind: "C", subject: f + " " + p.name, bytes: fileSizes[f] + len(p.text) + [...d, ...iss].reduce((a, x) => a + len(x.text), 0) });
  }
  const norms = new Map(sem.map((p) => [p.key, p.norm]));
  return { parts, sem, byKey, item, term, deps, referrers, keys, norms };
}
// the obligations of "after" that no judgment of "store" answers; pairs counted apart
export function necessary(store: Set<string>, pairStore: Set<string>, after: ReturnType<typeof state>) {
  const out: Record<string, { n: number; bytes: number; subjects: string[] }> = {};
  for (const [k, v] of after.keys) if (!store.has(k)) { const o = (out[v.kind] ||= { n: 0, bytes: 0, subjects: [] }); o.n++; o.bytes += v.bytes; o.subjects.push(v.subject); }
  const fresh = after.sem.filter((p) => ![...after.sem].some(() => false) && !pairStoreHas(pairStore, p));
  let pairs = 0; const seen = new Set<string>();
  for (const p of fresh) for (const q of after.sem) { if (q.key === p.key) continue; const k = [p.key + "=" + p.norm, q.key + "=" + q.norm].sort().join("||"); if (!seen.has(k)) { seen.add(k); pairs++; } }
  return { out, pairs, centres: fresh.map((p) => p.key) };
}
function pairStoreHas(pairStore: Set<string>, p: Part) { return pairStore.has(p.key + "=" + p.norm); }
const stats = (a: number[]) => { const s = [...a].sort((x, y) => x - y); const q = (p: number) => s[Math.min(s.length - 1, Math.floor(p * s.length))]; return { median: q(0.5), mean: +(a.reduce((x, y) => x + y, 0) / a.length).toFixed(1), p90: q(0.9), max: s[s.length - 1], min: s[0] }; };
if (import.meta.main) {
  const today: any[] = JSON.parse(readFileSync(todayPath, "utf8"));
  const texts = readBundle(repo); const base = state(texts);
  const store = new Set(base.keys.keys()); const pairStore = new Set(base.sem.map((p) => p.key + "=" + p.norm));
  const bundleBytes = Object.values(texts).reduce((a, t) => a + Buffer.byteLength(t), 0);
  const filesOf = new Map<string, string[]>(); for (const [f, links] of Object.entries<any>(codeLinks)) for (const l of links) { if (!filesOf.has(l.id)) filesOf.set(l.id, []); filesOf.get(l.id)!.push(f); }
  const rows: any[] = [];
  for (const p of base.sem.filter((x) => x.statement)) {
    const t2 = { ...texts, [p.doc]: texts[p.doc].replace(p.statement!, p.statement!.replace("- Statement: ", "- Statement: Indeed ")) };
    if (t2[p.doc] === texts[p.doc]) throw new Error("no edit " + p.key);
    const after = state(t2); const nec = necessary(store, pairStore, after);
    // every part that rests on the changed one through marked relations at any depth
    const reach = new Set<string>(); const q = [p.key];
    while (q.length) { const k = q.pop()!; for (const r of base.referrers.get(k) || []) if (!reach.has(r.key) && r.key !== p.key) { reach.add(r.key); q.push(r.key); } }
    const reachItems = [...reach].map((k) => base.byKey.get(k)!).filter((x) => ["rule", "decision", "requirement"].includes(x.kind));
    const reachFiles = new Set<string>([...(filesOf.get(p.name) || []), ...reachItems.flatMap((x) => filesOf.get(x.name) || [])]);
    const reachJBytes = [...reach].reduce((a, k) => { const x = base.byKey.get(k)!; return a + len(x.text) + base.deps(x).reduce((b, d) => b + len(d.text), 0); }, 0);
    const direct = (base.referrers.get(p.key) || []).filter((r) => r.key !== p.key);
    const td = today.find((r) => r.id === p.name)!;
    const T = 2 * len(p.text) + 7;
    const g = (k: string) => nec.out[k] || { n: 0, bytes: 0, subjects: [] };
    rows.push({ id: p.name, doc: p.doc, kind: p.kind,
      T, U: g("U"), J: g("J"), D: g("D"), C: g("C"), pairs: nec.pairs, scanBytes: bundleBytes + len(p.text),
      directReferrers: direct.length, directReferrerDocs: new Set(direct.map((r) => r.doc).filter((d) => d !== p.doc)).size,
      declaringFiles: (filesOf.get(p.name) || []).length, cFiles: new Set(g("C").subjects.map((s) => s.split(" ")[0])).size,
      reach: reach.size, reachDocs: new Set([...reach].map((k) => base.byKey.get(k)!.doc)).size, reachFiles: reachFiles.size, reachJBytes, reachFileBytes: [...reachFiles].reduce((a, f) => a + fileSizes[f], 0),
      today: { docs: td.notConfirmed, flagged: td.flaggedDocs.length, files: td.files.length, fileBytes: td.files.reduce((a: number, f: string) => a + fileSizes[f], 0), check: td.checkFindings } });
  }
  const col = (f: (r: any) => number) => stats(rows.map(f));
  const summary = {
    edits: rows.length, bundleBytes,
    today: { wholeReviews: col((r) => r.today.docs), flaggedDocs: col((r) => r.today.flagged), filesReopened: col((r) => r.today.files), fileBytes: col((r) => r.today.fileBytes), checkFindings: col((r) => r.today.check), docBytesByPromise: 15 * bundleBytes },
    r4: {
      T_bytes: col((r) => r.T),
      U: col((r) => r.U.n), U_bytes: col((r) => r.U.bytes), J: col((r) => r.J.n), J_bytes: col((r) => r.J.bytes), D: col((r) => r.D.n), D_bytes: col((r) => r.D.bytes),
      pairs: col((r) => r.pairs), scanBytes: col((r) => r.scanBytes),
      C_links: col((r) => r.C.n), C_files: col((r) => r.cFiles), C_bytes: col((r) => r.C.bytes),
      directReferrers: col((r) => r.directReferrers), directReferrerDocs: col((r) => r.directReferrerDocs), declaringFiles: col((r) => r.declaringFiles),
      docPacketsChanged: col((r) => 1 + r.U.n + r.J.n + r.D.n + 1), docBytesChanged: col((r) => r.T + r.U.bytes + r.J.bytes + r.D.bytes + r.scanBytes),
      reach: col((r) => r.reach), reachDocs: col((r) => r.reachDocs), reachFiles: col((r) => r.reachFiles), reachJBytes: col((r) => r.reachJBytes), reachFileBytes: col((r) => r.reachFileBytes),
    },
    baseObligations: [...base.keys.values()].reduce((a: any, v) => ((a[v.kind] = (a[v.kind] || 0) + 1), a), {}),
    baseBytes: [...base.keys.values()].reduce((a: any, v) => ((a[v.kind] = (a[v.kind] || 0) + v.bytes), a), {}),
  };
  writeFileSync(outPath, JSON.stringify({ summary, rows }));
  console.log(JSON.stringify(summary, null, 1));
}
