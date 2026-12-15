// parts.ts: the bundle as parts with their marked relations (round 4 model).
// A part is the smallest unit the format names: an item (rule, decision, requirement), a use case, a term definition,
// an Open issues bullet, a Purpose; plus per document its frontmatter (without the managed lines), its footnote
// definitions and its skeleton (the document with every other part replaced by its name), so every byte is in one part.
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, posix } from "node:path";
export type Part = {
  doc: string; kind: string; name: string; key: string; title?: string; text: string; norm: string;
  items: string[]; affects: string[]; terms: string[]; docs: string[]; notes: string[]; statement?: string;
};
const managed = [/^status: \S+$/, /^verified:$/, /^  by: \S.*$/, /^  at: \S.*$/, /^  - by: \S.*$/, /^    at: \S.*$/];
export const normalise = (s: string) => s.replace(/\s+/g, " ").trim();
export const hash = (s: string) => new Bun.CryptoHasher("sha256").update(s).digest("hex").slice(0, 8);
const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;
function relations(doc: string, text: string) {
  const items: string[] = [], terms: string[] = [], docs: string[] = [], notes: string[] = [];
  const dir = posix.dirname(doc);
  for (const mm of text.matchAll(/\]\(([^)\s]+)\)/g)) {
    const t = mm[1]; if (/^[a-z]+:\/\//.test(t)) continue;
    const h = t.indexOf("#"); const p = h < 0 ? t : t.slice(0, h); const f = h < 0 ? "" : t.slice(h + 1);
    const target = p === "" ? doc : posix.normalize(posix.join(dir, p));
    if (f.startsWith("term:")) terms.push(target + "#" + decodeURIComponent(f.slice(5)).toLowerCase());
    else if (UUID.test(f)) items.push(f);
    else if (target.endsWith(".md") && target !== doc) docs.push(target);
  }
  for (const mm of text.matchAll(/\[\^([^\]]+)\](?!:)/g)) notes.push(mm[1]);
  const u = (a: string[]) => [...new Set(a)];
  return { items: u(items), terms: u(terms), docs: u(docs), notes: u(notes) };
}
export function partsOf(doc: string, text: string): Part[] {
  const L = text.split("\n"); const out: Part[] = []; const skel: string[] = [];
  const take = (kind: string, name: string, lines: string[], title?: string) => {
    const t = lines.join("\n"); const r = relations(doc, t); let affects: string[] = []; let statement: string | undefined;
    if (kind === "issue") { const a = t.lastIndexOf("Affects:"); if (a >= 0) { affects = relations(doc, t.slice(a)).items; const before = relations(doc, t.slice(0, a)).items; r.items = before; } }
    if (["rule", "decision", "requirement"].includes(kind)) {
      const s = lines.findIndex((x) => x.startsWith("- Statement: "));
      if (s >= 0) { let e = s + 1; while (e < lines.length && !/^- /.test(lines[e])) e++; statement = lines.slice(s, e).join("\n"); }
      r.items = r.items.filter((x) => x !== name);
    }
    out.push({ doc, kind, name, key: doc + "#" + kind + ":" + name, title, text: t, norm: normalise(t), ...r, affects, statement });
    skel.push("<" + kind + " " + name + ">");
  };
  let i = 0;
  if (L[0] === "---") { const j = L.indexOf("---", 1); if (j > 0) { take("frontmatter", "", L.slice(1, j).filter((l) => !managed.some((r) => r.test(l)))); skel.push("---"); i = j + 1; } }
  let sec = "";
  const isDef = (l: string) => /^\[\^?[^\]]+\]: /.test(l);
  while (i < L.length) {
    const l = L[i];
    if (isDef(l)) { let e = i + 1; while (e < L.length && /^\s+\S/.test(L[e])) e++; take("definition", l.slice(2, l.indexOf("]:")), L.slice(i, e)); i = e; continue; }
    const h1 = l.match(/^# (.+)$/);
    if (h1) { sec = h1[1]; skel.push(l); i++;
      if (sec === "Purpose") { let e = i; while (e < L.length && !/^# /.test(L[e]) && !isDef(L[e])) e++; take("purpose", "", L.slice(i, e)); i = e; }
      continue; }
    const h2 = l.match(/^## (.+)$/);
    if (h2 && ["Use cases", "Rules", "Decisions", "Requirements"].includes(sec)) {
      let e = i + 1; while (e < L.length && !/^##? /.test(L[e]) && !isDef(L[e])) e++;
      const block = L.slice(i, e); const id = block.map((x) => x.match(/^- ID: ([0-9a-f-]{36})$/)).find(Boolean);
      if (sec === "Use cases") take("usecase", h2[1], block, h2[1]); else take(sec === "Rules" ? "rule" : sec === "Decisions" ? "decision" : "requirement", id ? id[1] : h2[1], block, h2[1]);
      i = e; continue; }
    if (/^- /.test(l) && (sec === "Terms" || sec === "Open issues")) {
      let e = i + 1; while (e < L.length && (/^  \S/.test(L[e]) || (L[e] === "" && e + 1 < L.length && /^  \S/.test(L[e + 1])))) e++;
      const block = L.slice(i, e);
      if (sec === "Terms") { const k = l.match(/^- \*\*([^*]+)\*\*: /); take("term", (k ? k[1] : l.slice(2, 30)).toLowerCase(), block, k ? k[1] : undefined); }
      else take("issue", hash(normalise(block.join("\n"))), block, "line " + (i + 1));
      i = e; continue; }
    skel.push(l); i++;
  }
  out.push({ doc, kind: "skeleton", name: "", key: doc + "#skeleton:", text: skel.join("\n"), norm: normalise(skel.join("\n")), items: [], affects: [], terms: [], docs: [], notes: [] });
  return out;
}
export function walk(root: string, d = "docs"): string[] {
  const r: string[] = [];
  for (const n of readdirSync(join(root, d))) { if (n.startsWith(".")) continue; const p = d + "/" + n; if (statSync(join(root, p)).isDirectory()) r.push(...walk(root, p)); else if (n.endsWith(".md") && n !== "index.md" && n !== "log.md") r.push(p); }
  return r.sort();
}
export function readBundle(root: string): Record<string, string> { const o: Record<string, string> = {}; for (const d of walk(root)) o[d] = readFileSync(join(root, d), "utf8"); return o; }
export const SEMANTIC = ["rule", "decision", "requirement", "usecase", "issue", "term", "purpose"];
export function bundleParts(texts: Record<string, string>): Part[] { return Object.keys(texts).sort().flatMap((d) => partsOf(d, texts[d])); }
