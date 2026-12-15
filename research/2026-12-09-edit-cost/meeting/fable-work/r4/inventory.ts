// inventory.ts: counts of parts, marked relations and pairs.  usage: bun inventory.ts <repo>
import { readBundle, bundleParts, SEMANTIC } from "./parts.ts";
const texts = readBundle(Bun.argv[2]); const parts = bundleParts(texts);
const by: Record<string, { n: number; bytes: number }> = {};
for (const p of parts) { (by[p.kind] ||= { n: 0, bytes: 0 }).n++; by[p.kind].bytes += Buffer.byteLength(p.text) + 1; }
const sem = parts.filter((p) => SEMANTIC.includes(p.kind));
const itemIds = new Set(parts.filter((p) => ["rule", "decision", "requirement"].includes(p.kind)).map((p) => p.name));
const termKeys = new Set(parts.filter((p) => p.kind === "term").map((p) => p.doc + "#" + p.name));
let itemEdges = 0, affEdges = 0, termEdges = 0, dangling = 0, docEdges = 0;
for (const p of sem) { itemEdges += p.items.length; affEdges += p.affects.length; termEdges += p.terms.length; docEdges += p.docs.length; for (const x of [...p.items, ...p.affects]) if (!itemIds.has(x)) dangling++; for (const t of p.terms) if (!termKeys.has(t)) dangling++; }
const perDoc: Record<string, number> = {}; for (const p of sem) perDoc[p.doc] = (perDoc[p.doc] || 0) + 1;
const N = sem.length; const intra = Object.values(perDoc).reduce((a, n) => a + (n * (n - 1)) / 2, 0); const all = (N * (N - 1)) / 2;
const cross = all - intra;
console.log(JSON.stringify({ docs: Object.keys(texts).length, bundleBytes: Object.values(texts).reduce((a, t) => a + Buffer.byteLength(t), 0), parts: parts.length, by, semantic: N, semanticBytes: sem.reduce((a, p) => a + Buffer.byteLength(p.text) + 1, 0), statementBytes: parts.reduce((a, p) => a + (p.statement ? Buffer.byteLength(p.statement) : 0), 0), edges: { itemEdges, affEdges, termEdges, docEdges, dangling }, pairs: { all, intra, cross, coveredTodayByPromise: intra + 2 * cross }, perDoc }, null, 1));
