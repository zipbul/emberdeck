#!/usr/bin/env bun
// partdiff.ts: the parts of a document version and what changed between two versions of a bundle.
// usage: bun partdiff.ts <before docs dir> <after docs dir> [<subject document, relative to docs>]
// Prints one JSON line per document that differs (kind, name and title of each part changed, added or removed);
// with a subject, one JSON object shaped as the "changes" key proposed for "emberdeck status <doc>".
// Parts: frontmatter without the exact status/verified lines; purpose; each use case; each term definition; each item
// (by ID); each Open issues bullet (by fingerprint); each footnote or link reference definition (by label); and the
// skeleton: the document with every other part replaced by its name, so every byte is in one part and a part that
// moves to another section changes the skeleton.
import { readdirSync, readFileSync, statSync, existsSync } from "node:fs";
import { join } from "node:path";
const sha = (s: string) => new Bun.CryptoHasher("sha256").update(s).digest("hex");
type Part = { kind: string; name: string; title?: string; fp: string };
const managed = [/^status: \S+$/, /^verified:$/, /^  by: \S.*$/, /^  at: \S.*$/, /^  - by: \S.*$/, /^    at: \S.*$/];
export function partsOf(text: string): Part[] {
  const L = text.split("\n"); const out: Part[] = []; const skel: string[] = [];
  const take = (kind: string, name: string, lines: string[], title?: string) => { out.push({ kind, name, title, fp: sha(lines.join("\n")) }); skel.push("<" + kind + " " + name + ">"); };
  let i = 0;
  if (L[0] === "---") { const j = L.indexOf("---", 1); if (j > 0) { take("frontmatter", "", L.slice(1, j).filter((l) => !managed.some((r) => r.test(l)))); skel.push("---"); i = j + 1; } }
  let sec = "";
  const isDef = (l: string) => /^\[\^?[^\]]+\]: /.test(l);
  while (i < L.length) {
    const l = L[i];
    if (isDef(l)) { let e = i + 1; while (e < L.length && /^\s+\S/.test(L[e])) e++; take("definition", l.slice(0, l.indexOf("]:") + 1), L.slice(i, e)); i = e; continue; }
    const h1 = l.match(/^# (.+)$/);
    if (h1) { sec = h1[1]; skel.push(l); i++;
      if (sec === "Purpose") { let e = i; while (e < L.length && !/^# /.test(L[e]) && !isDef(L[e])) e++; take("purpose", "", L.slice(i, e)); i = e; }
      continue; }
    const h2 = l.match(/^## (.+)$/);
    if (h2 && ["Use cases", "Rules", "Decisions", "Requirements"].includes(sec)) {
      let e = i + 1; while (e < L.length && !/^##? /.test(L[e]) && !isDef(L[e])) e++;
      const block = L.slice(i, e); const id = block.map((x) => x.match(/^- ID: ([0-9a-f-]{36})$/)).find(Boolean);
      if (sec === "Use cases") take("use case", h2[1], block); else take(sec === "Rules" ? "rule" : sec === "Decisions" ? "decision" : "requirement", id ? id[1] : h2[1], block, h2[1]);
      i = e; continue; }
    if (/^- /.test(l) && (sec === "Terms" || sec === "Open issues")) {
      let e = i + 1; while (e < L.length && /^  \S/.test(L[e])) e++;
      const block = L.slice(i, e);
      if (sec === "Terms") { const k = l.match(/^- \*\*([^*]+)\*\*: /); take("term", k ? k[1] : l.slice(0, 30), block); }
      else take("issue", sha(block.join("\n")).slice(0, 8), block, "line " + (i + 1));
      i = e; continue; }
    skel.push(l); i++;
  }
  out.push({ kind: "skeleton", name: "", fp: sha(skel.join("\n")) });
  return out;
}
const walk = (root: string, d = ""): string[] => { const r: string[] = []; if (!existsSync(join(root, d))) return r; for (const n of readdirSync(join(root, d))) { if (n.startsWith(".")) continue; const p = d ? d + "/" + n : n; if (statSync(join(root, p)).isDirectory()) r.push(...walk(root, p)); else if (n.endsWith(".md") && n !== "index.md" && n !== "log.md") r.push(p); } return r.sort(); };
export function diffDoc(before: string | null, after: string | null) {
  const A = new Map((before === null ? [] : partsOf(before)).map((p) => [p.kind + "\t" + p.name, p]));
  const B = new Map((after === null ? [] : partsOf(after)).map((p) => [p.kind + "\t" + p.name, p]));
  const show = (p: Part) => ({ kind: p.kind, name: p.name, ...(p.title ? { title: p.title } : {}) });
  const changed = [...B].filter(([k, p]) => A.has(k) && A.get(k)!.fp !== p.fp).map(([, p]) => show(p));
  const added = [...B].filter(([k]) => !A.has(k)).map(([, p]) => show(p));
  const removed = [...A].filter(([k]) => !B.has(k)).map(([, p]) => show(p));
  return { changed, added, removed };
}
if (import.meta.main) {
  const [before, after, subject] = Bun.argv.slice(2);
  const docs = [...new Set([...walk(before), ...walk(after)])].sort();
  const rd = (root: string, p: string) => (existsSync(join(root, p)) ? readFileSync(join(root, p), "utf8") : null);
  const per: Record<string, any> = {};
  for (const d of docs) { const a = rd(before, d), b = rd(after, d); if (a === b) continue; const x = diffDoc(a, b); if (x.changed.length + x.added.length + x.removed.length === 0) continue; per[d] = { state: a === null ? "joined" : b === null ? "left" : "changed", ...x }; }
  if (!subject) { for (const [d, x] of Object.entries(per)) console.log(JSON.stringify({ path: d, ...x })); }
  else {
    const terms = Object.entries(per).flatMap(([d, x]: any) => [["changed", x.changed], ["added", x.added], ["removed", x.removed]].flatMap(([st, arr]: any) => arr.filter((p: any) => p.kind === "term").map((p: any) => ({ path: d, key: p.name, state: st }))));
    console.log(JSON.stringify({ path: subject, changes: { own: per[subject] ? { changed: per[subject].changed, added: per[subject].added, removed: per[subject].removed } : { changed: [], added: [], removed: [] }, closure: Object.entries(per).filter(([d]) => d !== subject).map(([d, x]: any) => ({ path: d, state: x.state, changed: x.changed, added: x.added, removed: x.removed })), terms } }));
  }
}
