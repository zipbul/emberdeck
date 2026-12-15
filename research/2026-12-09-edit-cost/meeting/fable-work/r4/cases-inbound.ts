// cases.ts: named changes through the round 4 model, and through emberdeck 0.5.1 as it is.
// usage: bun cases.ts <repo> <codelinks.json> <seeds.json> <out.json>
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { readBundle, SEMANTIC } from "./parts.ts";
import { state, necessary } from "./model-inbound.ts";
const [repo, linksPath, seedsPath, outPath] = Bun.argv.slice(2);
const seeds: any[] = JSON.parse(readFileSync(seedsPath, "utf8"));
const main = readBundle(repo);
const apply = (texts: Record<string, string>, edits: any[]) => { const t = { ...texts }; for (const e of edits) { if (!(e.file in t)) { if (e.old === "") { t[e.file] = e.new; continue; } continue; } if (!t[e.file].includes(e.old)) throw new Error("edit does not apply: " + e.file + " " + e.old.slice(0, 40)); t[e.file] = t[e.file].replace(e.old, e.new); } return t; };
const reproOld = "  configuration](declarations.md#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9) or [Write records only inside the\n";
const reproNew = "  configuration](declarations.md#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9), [Fail on an unreadable\n  scan](declarations.md#dd46ac72-361a-4b1a-b5e0-959af7039cec), [Name documents and files by\n  path](../trust/confirmation.md#bf70ea66-5ce2-43f0-826c-aadc52212bf2) or [Write records only inside the\n";
const cases: { id: string; what: string; before: Record<string, string>; after: Record<string, string>; live?: any[] }[] = [];
{ const before = apply(main, [{ file: "docs/code-linkage/code-review.md", old: reproNew, new: reproOld }]); cases.push({ id: "repro", what: "PR #26 step 3: bf185aa7 gains two exclusions", before, after: main }); }
for (const s of seeds) { const docEdits = s.edits.filter((e: any) => e.file.startsWith("docs/")); if (!docEdits.length) continue; cases.push({ id: s.id, what: s.cls, before: main, after: apply(main, docEdits), live: docEdits }); }
{ const t = "---\ntype: Domain\ntitle: Remote\ndescription: A draft from outside every closure.\nstatus: draft\n---\n\n# Purpose\n\nA draft.\n\n# Open issues\n\n- The token is not yet bound for remote bundles. Affects: [Bind the token to the reviewed\n  content](../trust/confirmation.md#f849631c-beba-45c6-a480-4037e97d769a)\n";
  cases.push({ id: "outside", what: "an Open issues bullet added in a new document that nothing links", before: main, after: { ...main, "docs/remote/remote.md": t }, live: [{ file: "docs/remote/remote.md", old: "", new: t }] }); }
const { fileSizes } = JSON.parse(readFileSync(linksPath, "utf8"));
const words = (s: string) => new Set((s.toLowerCase().match(/[a-z][a-z0-9_-]{2,}/g) || []));
const out: any[] = [];
for (const c of cases) {
  const b = state(c.before), a = state(c.after);
  const store = new Set(b.keys.keys()); const pairStore = new Set(b.sem.map((p) => p.key + "=" + p.norm));
  const nec = necessary(store, pairStore, a);
  const changed = a.sem.filter((p) => b.norms.get(p.key) !== p.norm); const removed = b.sem.filter((p) => !a.norms.has(p.key));
  const bytesChanged = Object.keys({ ...c.before, ...c.after }).filter((d) => c.before[d] !== c.after[d]);
  // words the change adds or drops, and the other parts that hold them
  const lex: Record<string, number> = {};
  for (const p of changed) { const o = b.byKey.get(p.key); const wa = words(p.text), wb = words(o ? o.text : ""); for (const w of [...wa].filter((x) => !wb.has(x)).concat([...wb].filter((x) => !wa.has(x)))) lex[w] = a.sem.filter((q) => q.key !== p.key && new RegExp("\\b" + w.replace(/[-]/g, "\\-") + "\\b", "i").test(q.text)).length; }
  const g = (k: string) => nec.out[k] || { n: 0, bytes: 0, subjects: [] };
  const row: any = { id: c.id, what: c.what, documentsWithChangedBytes: bytesChanged.length, partsChanged: changed.map((p) => p.key.replace("docs/", "")), partsRemoved: removed.map((p) => p.key.replace("docs/", "")),
    U: g("U").n, J: { n: g("J").n, subjects: g("J").subjects.map((s) => s.replace("docs/", "")), bytes: g("J").bytes }, D: g("D").n, pairs: nec.pairs, C: { links: g("C").n, files: new Set(g("C").subjects.map((s) => s.split(" ")[0])).size, ownLinks: g("C").subjects.filter((s) => changed.some((p) => p.name === s.split(" ")[1])).length, ownFiles: new Set(g("C").subjects.filter((s) => changed.some((p) => p.name === s.split(" ")[1])).map((s) => s.split(" ")[0])).size },
    smallBytes: g("U").bytes + g("J").bytes + g("D").bytes, lexical: lex };
  if (c.live) {
    const saved: Record<string, string | null> = {};
    try {
      for (const e of c.live) { const p = join(repo, e.file); let cur: string | null = null; try { cur = readFileSync(p, "utf8"); } catch {} if (!(e.file in saved)) saved[e.file] = cur; if (cur === null) { Bun.spawnSync(["mkdir", "-p", join(repo, e.file, "..")]); writeFileSync(p, e.new); } else writeFileSync(p, cur.replace(e.old, e.new)); }
      const r = Bun.spawnSync(["emberdeck", "status", "--bundle", "docs"], { cwd: repo }); const ck = Bun.spawnSync(["emberdeck", "check", "--bundle", "docs"], { cwd: repo });
      const ls = new TextDecoder().decode(r.stdout).trim().split("\n").filter(Boolean).map((l) => JSON.parse(l)); const docs = ls.filter((l) => l.path && "confirmed" in l);
      const files = ls.filter((l) => l.path && l.reviewed === false).map((l) => l.path);
      row.today = { summary: ls[0], notConfirmed: docs.filter((d) => !d.confirmed).length, notBuildable: docs.filter((d) => !d.buildable).length, flaggedDocs: docs.filter((d) => d.flagged).length, files: files.length, fileBytes: files.reduce((x: number, f: string) => x + (fileSizes[f] || 0), 0), checkFindings: new TextDecoder().decode(ck.stdout).trim().split("\n").filter(Boolean).length };
    } finally { for (const [f, cur] of Object.entries(saved)) { const p = join(repo, f); if (cur === null) { Bun.spawnSync(["rm", "-rf", join(repo, f, "..")]); } else writeFileSync(p, cur); } }
  }
  out.push(row);
}
writeFileSync(outPath, JSON.stringify(out, null, 1));
for (const r of out) console.log(JSON.stringify({ ...r, lexical: Object.fromEntries(Object.entries(r.lexical).sort((x: any, y: any) => x[1] - y[1]).slice(0, 12)) }));
