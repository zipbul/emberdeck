// lex.ts: the parts that hold a word, by kind and document, and which of them reach a given item through marked relations.
// usage: bun lex.ts <repo> <word> <item id prefix>
import { readBundle } from "./parts.ts";
import { state } from "./model.ts";
const [repo, , word, idp] = [Bun.argv[2], Bun.argv[3], Bun.argv[4], Bun.argv[5]];
const s = state(readBundle(repo)); const re = new RegExp("\\b" + word + "\\b", "i");
const target = s.item.get([...s.item.keys()].find((k) => k.startsWith(idp))!)!;
const reaches = (p: any) => { const seen = new Set<string>(); const q = [p]; while (q.length) { const x = q.pop(); for (const d of s.deps(x)) { if (d.key === target.key) return true; if (!seen.has(d.key)) { seen.add(d.key); q.push(d); } } } return false; };
const hits = s.sem.filter((p) => p.key !== target.key && re.test(p.text));
const by = (f: (p: any) => string) => hits.reduce((a: any, p) => ((a[f(p)] = (a[f(p)] || 0) + 1), a), {});
console.log(JSON.stringify({ word, target: target.key, parts: hits.length, byKind: by((p) => p.kind), byDoc: by((p) => p.doc.replace("docs/", "")), items: hits.filter((p) => ["rule", "decision", "requirement"].includes(p.kind)).length, itemDocs: new Set(hits.filter((p) => ["rule", "decision", "requirement"].includes(p.kind)).map((p) => p.doc)).size, directlyReference: hits.filter((p) => p.items.includes(target.name) || p.affects.includes(target.name)).length, reachThroughMarks: hits.filter(reaches).length, allPartsReferencingTarget: (s.referrers.get(target.key) || []).length }, null, 1));
