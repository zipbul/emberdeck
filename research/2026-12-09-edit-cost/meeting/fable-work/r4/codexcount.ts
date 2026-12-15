// codexcount.ts: the semantic parts, other than one given item, whose text names Codex: case-sensitive and case-insensitive.
// usage: bun codexcount.ts <repo> <codelinks.json> <item id prefix>
import { readBundle } from "./parts.ts";
import { state } from "./model.ts";
const [repo, , idp] = [Bun.argv[2], Bun.argv[3], Bun.argv[4]];
const s = state(readBundle(repo));
const ids = [...s.item.keys()].filter((k) => k.startsWith(idp));
if (ids.length !== 1) throw new Error(ids.length + " items start with " + idp);
const target = s.item.get(ids[0])!;
const ITEM = ["rule", "decision", "requirement"];
const parts = s.sem.filter((p) => p.key !== target.key);
const count = (re: RegExp) => {
  const hits = parts.filter((p) => re.test(p.text));
  const by = (f: (p: any) => string) => hits.reduce((a: any, p) => ((a[f(p)] = (a[f(p)] || 0) + 1), a), {});
  const items = hits.filter((p) => ITEM.includes(p.kind));
  return { pattern: String(re), parts: hits.length, byKind: by((p) => p.kind), byDoc: by((p) => p.doc.replace("docs/", "")), items: items.length, itemDocs: new Set(items.map((p) => p.doc)).size };
};
console.log(JSON.stringify({ target: target.key, semanticParts: s.sem.length, considered: parts.length, caseSensitive: count(/\bCodex\b/), caseInsensitive: count(/\bcodex\b/i) }, null, 1));
