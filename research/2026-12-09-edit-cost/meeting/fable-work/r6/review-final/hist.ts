// hist.ts: how often the scope edge of final-proposal.md 3.5 would fire on the bundle's history, counted per part.
// usage: bun hist.ts <repo> [since]   (reads git history only; writes hist.json beside itself)
import { writeFileSync } from "node:fs";
import { partsOf, normalise, type Part } from "../../r4/parts.ts";
const REPO = process.argv[2], SINCE = process.argv[3] ?? "2026-11-08";
const git = (a: string[], must = true) => { const r = Bun.spawnSync(["git", "-C", REPO, ...a], { stdout: "pipe", stderr: "pipe" }); if (r.exitCode !== 0) { if (must) throw new Error("git " + a.join(" ") + ": " + r.stderr.toString()); return null; } return r.stdout.toString(); };
const SEM = ["rule", "decision", "requirement", "usecase", "term", "purpose", "issue"], ITEM = ["rule", "decision", "requirement"], TRIG = ["rule", "decision", "term"];
const isDoc = (p: string) => { const b = p.split("/").pop()!; return p.startsWith("docs/") && p.endsWith(".md") && b !== "index.md" && b !== "log.md" && !p.startsWith("docs/.emberdeck/"); };
const typeOf = (text: string) => (text.match(/^type: (\S+)$/m)?.[1] ?? "?");
const dir = (p: string) => p.slice(0, p.lastIndexOf("/"));
type Doc = { path: string; type: string; parts: Part[] };
const cache = new Map<string, Doc[]>();
function bundle(rev: string): Doc[] {
  if (cache.has(rev)) return cache.get(rev)!;
  const names = (git(["ls-tree", "-r", "--name-only", rev, "--", "docs"], false) ?? "").split("\n").filter(isDoc);
  const ds = names.map((p) => { const t = git(["show", rev + ":" + p])!; return { path: p, type: typeOf(t), parts: partsOf(p, t).filter((x) => SEM.includes(x.kind)) }; });
  cache.set(rev, ds); return ds;
}
const scopeDocs = (d: Doc, all: Doc[]) => d.type === "Project" ? all : d.type === "Domain" ? all.filter((x) => x.path.startsWith(dir(d.path) + "/")) : [d];
const log = git(["log", "--first-parent", "--since=" + SINCE, "--format=%H%x09%cI%x09%s", "--", "docs"])!.trim().split("\n").map((l) => { const [h, d, ...s] = l.split("\t"); return { h, d, s: s.join("\t") }; }).reverse();
const rows: any[] = []; const tot: any = { partChanges: 0, byClass: {} as Record<string, number>, wsOnly: 0 };
const inc = (o: Record<string, number>, k: string, n = 1) => { o[k] = (o[k] ?? 0) + n; };
for (const c of log) {
  const parent = git(["rev-parse", "--verify", "--quiet", c.h + "^1"], false)?.trim() || null;
  const B = bundle(c.h), A = parent ? bundle(parent) : [];
  const keyed = (ds: Doc[]) => { const m = new Map<string, { p: Part; d: Doc }>(); for (const d of ds) for (const p of d.parts) m.set(p.key, { p, d }); return m; };
  const ka = keyed(A), kb = keyed(B);
  const changed: { p: Part; d: Doc; ws: boolean }[] = [], added: { p: Part; d: Doc }[] = [], removed: { p: Part; d: Doc }[] = [];
  for (const [k, b] of kb) { const a = ka.get(k); if (!a) added.push(b); else if (a.p.text !== b.p.text) changed.push({ ...b, ws: normalise(a.p.text) === normalise(b.p.text), stmtSame: ITEM.includes(b.p.kind) ? normalise(a.p.statement ?? "") === normalise(b.p.statement ?? "") : false } as any); }
  for (const [k, a] of ka) if (!kb.has(k)) removed.push(a);
  if (!changed.length && !added.length && !removed.length) continue;
  const all = B.flatMap((d) => d.parts), N = all.length;
  const trig = (x: { p: Part; d: Doc }) => TRIG.includes(x.p.kind) && (x.d.type === "Project" || x.d.type === "Domain");
  const cls = (x: { p: Part; d: Doc }) => x.p.kind + "@" + x.d.type;
  // reopened by the scope edge, in the state after the commit
  const reopen = (xs: { p: Part; d: Doc }[]) => { const s = new Set<string>(); let whole = false; for (const x of xs) if (trig(x)) { const d = B.find((y) => y.path === x.d.path) ?? x.d; if (d.type === "Project") whole = true; for (const y of scopeDocs(d, B)) for (const p of y.parts) s.add(p.key); } return { n: s.size, whole }; };
  // reopened by written links: the changed parts and the parts that link to one of them
  const idKey = new Map<string, string>(); for (const p of all) if (ITEM.includes(p.kind)) idKey.set(p.name, p.key);
  const outsOf = (p: Part) => [...p.items.map((i) => idKey.get(i)), ...p.affects.map((i) => idKey.get(i)), ...p.terms.map((t) => { const i = t.lastIndexOf("#"); return t.slice(0, i) + "#term:" + t.slice(i + 1); })].filter((o): o is string => !!o && o !== p.key);
  const linkSet = (xs: { p: Part; d: Doc }[]) => { const C = new Set(xs.map((x) => x.p.key)); const s = new Set(C); for (const p of all) if (outsOf(p).some((o) => C.has(o))) s.add(p.key); return s; };
  const links = (xs: { p: Part; d: Doc }[]) => linkSet(xs).size;
  // every part that reaches a changed part through written links at any depth (the item context the tool flags by today)
  const chainSet = (xs: { p: Part; d: Doc }[]) => { const rev = new Map<string, string[]>(); for (const p of all) for (const o of outsOf(p)) (rev.get(o) ?? rev.set(o, []).get(o)!).push(p.key); const s = new Set(xs.map((x) => x.p.key)); const q = [...s]; while (q.length) { const k = q.pop()!; for (const r of rev.get(k) ?? []) if (!s.has(r)) { s.add(r); q.push(r); } } return s; };
  const scopeSet = (xs: { p: Part; d: Doc }[]) => { const s = new Set<string>(); for (const x of xs) if (trig(x)) { const d = B.find((y) => y.path === x.d.path) ?? x.d; for (const y of scopeDocs(d, B)) for (const p of y.parts) s.add(p.key); } return s; };
  const union = (a: Set<string>, b: Set<string>) => new Set([...a, ...b]).size;
  const real = changed.filter((x) => !x.ws);
  const files = (git(["diff-tree", "-r", "--no-renames", "--name-only", ...(parent ? [parent, c.h] : ["--root", c.h]), "--", "docs"]) ?? "").split("\n").filter(Boolean);
  const managed = /^[+-](status: \S+|verified:|  by: \S.*|  at: \S.*)$/;
  const projDiff = parent && files.includes("docs/project.md") ? (git(["diff", "-U0", parent, c.h, "--", "docs/project.md"]) ?? "").split("\n").filter((l) => /^[+-]/.test(l) && !/^(\+\+\+|---)/.test(l)) : [];
  const projOnlyManaged = projDiff.length > 0 && projDiff.every((l) => managed.test(l));
  const sc1 = reopen(real), sc2 = reopen([...real, ...added, ...removed]);
  const perPart = real.map((x) => { const r = reopen([x]); return { key: x.p.key, cls: cls(x), scope: r.n, whole: r.whole, stmtSame: (x as any).stmtSame }; });
  const realStmt = real.filter((x) => !(x as any).stmtSame), scS = reopen(realStmt), realRD = real.filter((x) => x.p.kind !== "term"), scRD = reopen(realRD), realRDS = realRD.filter((x) => !(x as any).stmtSame), scRDS = reopen(realRDS);
  for (const x of real) { tot.partChanges++; inc(tot.byClass, cls(x)); }
  tot.wsOnly += changed.length - real.length;
  rows.push({ h: c.h.slice(0, 8), date: c.d.slice(0, 10), subject: c.s.slice(0, 70), docs: B.length, types: B.reduce((o: any, d) => (inc(o, d.type), o), {}), parts: N,
    changed: real.length, wsOnly: changed.length - real.length, added: added.length, removed: removed.length,
    trigChanged: real.filter(trig).length, trigChangedProject: real.filter((x) => trig(x) && x.d.type === "Project").length, trigChangedDomain: real.filter((x) => trig(x) && x.d.type === "Domain").length,
    trigAdded: added.filter(trig).length, trigAddedProject: added.filter((x) => trig(x) && x.d.type === "Project").length, trigRemoved: removed.filter(trig).length,
    linksReopen: links(real), chainReopen: chainSet(real).size, linksScopeUnion: union(linkSet(real), scopeSet(real)), chainScopeUnion: union(chainSet(real), scopeSet(real)), touchesProjectFile: files.includes("docs/project.md"), projectFileOnlyManagedLines: projOnlyManaged, docFilesTouched: files.filter(isDoc).length, scopeStmtOnly: scS.n, wholeStmtOnly: scS.whole || scS.n === N, scopeNoTerms: scRD.n, wholeNoTerms: scRD.whole || scRD.n === N, scopeNoTermsStmtOnly: scRDS.n, wholeNoTermsStmtOnly: scRDS.whole || scRDS.n === N, scopeReopenChanged: sc1.n, wholeByChanged: sc1.whole || sc1.n === N, scopeReopenAll: sc2.n, wholeByAll: sc2.whole || sc2.n === N,
    perPart });
}
const pp = rows.flatMap((r) => r.perPart.map((x: any) => ({ ...x, parts: r.parts })));
const summary = {
  repoHead: git(["rev-parse", "HEAD"])!.trim(), since: SINCE, commitsInLog: log.length, commitsWithPartChanges: rows.length,
  partChanges: pp.length, wsOnlyLeftOut: tot.wsOnly, byClass: Object.fromEntries(Object.entries(tot.byClass).sort((a: any, b: any) => b[1] - a[1])),
  perPart: { triggerWholeBundle: pp.filter((x) => x.whole).length, triggerDomain: pp.filter((x) => !x.whole && x.scope > 0).length, noTrigger: pp.filter((x) => x.scope === 0).length,
    meanShareReopenedByScope: +(pp.reduce((a, x) => a + x.scope / x.parts, 0) / pp.length).toFixed(4) },
  triggerChanges: { n: pp.filter((x) => x.scope > 0).length, itemsStatementUnchanged: pp.filter((x) => x.scope > 0 && x.stmtSame).length, terms: pp.filter((x) => x.scope > 0 && x.cls.startsWith("term@")).length, byClassStmtSame: pp.filter((x) => x.scope > 0 && x.stmtSame).reduce((o: any, x) => (inc(o, x.cls), o), {}) },
  variants: (() => { const cs = rows.filter((r) => r.changed > 0); const f = (k: string, w: string) => ({ commitsFiring: cs.filter((r) => r[k] > 0).length, commitsWhole: cs.filter((r) => r[w]).length, meanShare: +(cs.reduce((a, r) => a + r[k] / r.parts, 0) / cs.length).toFixed(4) }); return { of: cs.length, ruleDecisionTerm: f("scopeReopenChanged", "wholeByChanged"), statementOnly: f("scopeStmtOnly", "wholeStmtOnly"), noTerms: f("scopeNoTerms", "wholeNoTerms"), noTermsStatementOnly: f("scopeNoTermsStmtOnly", "wholeNoTermsStmtOnly") }; })(),
  perCommit: { n: rows.length, withChangedParts: rows.filter((r) => r.changed > 0).length, wholeBundleByChanged: rows.filter((r) => r.wholeByChanged).length, someScopeByChanged: rows.filter((r) => r.scopeReopenChanged > 0).length, wholeBundleByAll: rows.filter((r) => r.wholeByAll).length, someScopeByAll: rows.filter((r) => r.scopeReopenAll > 0).length,
    meanShareByChanged: +(rows.filter((r) => r.changed > 0).reduce((a, r) => a + r.scopeReopenChanged / r.parts, 0) / rows.filter((r) => r.changed > 0).length).toFixed(4),
    meanShareLinks: +(rows.filter((r) => r.changed > 0).reduce((a, r) => a + r.linksReopen / r.parts, 0) / rows.filter((r) => r.changed > 0).length).toFixed(4),
    meanShareChain: +(rows.filter((r) => r.changed > 0).reduce((a, r) => a + r.chainReopen / r.parts, 0) / rows.filter((r) => r.changed > 0).length).toFixed(4),
    meanShareLinksScope: +(rows.filter((r) => r.changed > 0).reduce((a, r) => a + r.linksScopeUnion / r.parts, 0) / rows.filter((r) => r.changed > 0).length).toFixed(4),
    meanShareChainScope: +(rows.filter((r) => r.changed > 0).reduce((a, r) => a + r.chainScopeUnion / r.parts, 0) / rows.filter((r) => r.changed > 0).length).toFixed(4),
    touchProjectFile: rows.filter((r) => r.touchesProjectFile).length, projectFileOnlyManagedLines: rows.filter((r) => r.projectFileOnlyManagedLines).length },
};
writeFileSync(import.meta.dir + "/hist.json", JSON.stringify({ summary, rows }, null, 1));
console.log(JSON.stringify(summary, null, 1));
for (const r of rows) console.log([r.h, r.date, "docs", r.docs, "parts", r.parts, "changed", r.changed, "ws", r.wsOnly, "added", r.added, "removed", r.removed, "| trig changed P/D", r.trigChangedProject + "/" + r.trigChangedDomain, "added", r.trigAdded, "removed", r.trigRemoved, "| links", r.linksReopen, "chain", r.chainReopen, "links+scope", r.linksScopeUnion, "chain+scope", r.chainScopeUnion, "| project.md", r.touchesProjectFile ? (r.projectFileOnlyManagedLines ? "managed lines only" : "content") : "no", "| scope", r.scopeReopenChanged, r.wholeByChanged ? "WHOLE" : "", "| all", r.scopeReopenAll, r.wholeByAll ? "WHOLE" : "", "|", r.subject].join(" "));
