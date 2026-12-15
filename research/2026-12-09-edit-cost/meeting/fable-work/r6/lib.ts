import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { bundleParts, hash, normalise, readBundle, SEMANTIC } from "/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/fable-work/r4/parts.ts";
import type { Part } from "/home/revil/projects/zipbul/emberdeck/research/2026-12-09-edit-cost/meeting/fable-work/r4/parts.ts";
export { bundleParts, hash, normalise, readBundle, SEMANTIC };
export type { Part };
export const REF = process.env.R6_ROOT || "/home/revil/.claude/jobs/7fbd229b/tmp/r4-fable";
export const T = process.env.R6_T || "/home/revil/.claude/jobs/7fbd229b/tmp/r6";
export type Texts = Record<string, string>;
export type Edit = { file: string; old: string; new: string };
export type ChangeSet = { changed: string[]; added: string[]; removed: string[]; other: string[] };
export type Unit = { layout: string; kk: string; keys: string[]; docs: string[]; parts: number; bytes: number };
export const LAYOUTS = ["S11", "S4", "SD", "S1"];
const SIZE: Record<string, number> = { S11: 11, S4: 4, S1: 1 };
export const isSem = (p: Part) => SEMANTIC.includes(p.kind);
export const isItem = (p: Part) => ["rule", "decision", "requirement"].includes(p.kind);
export const bytesOf = (s: string) => Buffer.byteLength(s, "utf8");
export const byKey = (ps: Part[]) => new Map(ps.map((p) => [p.key, p] as [string, Part]));

let cached: { texts: Texts; parts: Part[] } | undefined;
export function base() {
  if (!cached) { const texts = readBundle(REF); cached = { texts, parts: bundleParts(texts) }; }
  return cached;
}

export function applyEdits(texts: Texts, edits: Edit[], sources: Texts = {}) {
  const t = { ...texts }; const s = { ...sources };
  for (const e of edits) {
    const bundle = e.file.startsWith("docs/") && e.file in t;
    let cur: string;
    if (bundle) cur = t[e.file];
    else if (e.file in s) cur = s[e.file];
    else { const p = join(REF, e.file); if (!existsSync(p)) throw new Error("no file " + e.file); cur = readFileSync(p, "utf8"); }
    const i = e.old === "" ? -1 : cur.indexOf(e.old);
    if (i < 0) throw new Error("edit not found in " + e.file + ": " + JSON.stringify(e.old.slice(0, 60)));
    if (cur.indexOf(e.old, i + 1) >= 0) throw new Error("edit found more than once in " + e.file + ": " + JSON.stringify(e.old.slice(0, 60)));
    const next = cur.slice(0, i) + e.new + cur.slice(i + e.old.length);
    if (bundle) t[e.file] = next; else s[e.file] = next;
  }
  return { texts: t, sources: s };
}

export function changeSet(before: Part[], after: Part[]): ChangeSet {
  const bk = byKey(before), ak = byKey(after);
  const changed: string[] = [], added: string[] = [], removed: string[] = [], other: string[] = [];
  for (const p of after) {
    const o = bk.get(p.key);
    if (isSem(p)) { if (!o) added.push(p.key); else if (o.norm !== p.norm) changed.push(p.key); }
    else if (!o || o.norm !== p.norm) other.push(p.key);
  }
  for (const p of before) if (!ak.has(p.key)) (isSem(p) ? removed : other).push(p.key);
  return { changed, added, removed, other };
}
export const csKeys = (cs: ChangeSet) => new Set([...cs.changed, ...cs.added, ...cs.removed]);

const unitCache = new Map<string, Unit[]>();
export function units(layout: string): Unit[] {
  const hit = unitCache.get(layout); if (hit) return hit;
  const sem = base().parts.filter(isSem);
  const groups: Part[][] = [];
  if (layout === "SD") { for (const p of sem) { const g = groups[groups.length - 1]; if (g && g[0].doc === p.doc) g.push(p); else groups.push([p]); } }
  else {
    const k = SIZE[layout]; if (!k) throw new Error("unknown layout " + layout);
    const total = sem.reduce((a, p) => a + bytesOf(p.text), 0); let cum = 0;
    for (let j = 0; j < k; j++) groups.push([]);
    for (const p of sem) { const b = bytesOf(p.text); groups[Math.min(k - 1, Math.floor(((cum + b / 2) * k) / total))].push(p); cum += b; }
    if (groups.some((g) => g.length === 0)) throw new Error("empty unit in " + layout);
  }
  const out = groups.map((g, i) => ({ layout, kk: String(i + 1).padStart(2, "0"), keys: g.map((p) => p.key), docs: [...new Set(g.map((p) => p.doc))], parts: g.length, bytes: g.reduce((a, p) => a + bytesOf(p.text), 0) }));
  unitCache.set(layout, out); return out;
}
export function assign(layout: string, afterSem: Part[]): Map<string, number> {
  const us = units(layout); const m = new Map<string, number>(); const docUnit = new Map<string, number>();
  us.forEach((u, i) => { for (const k of u.keys) m.set(k, i); for (const d of u.docs) if (!docUnit.has(d)) docUnit.set(d, i); });
  const out = new Map<string, number>(); let prev = 0;
  for (const p of afterSem) {
    let i = m.get(p.key);
    if (i === undefined) i = layout === "SD" && docUnit.has(p.doc) ? docUnit.get(p.doc)! : prev;
    out.set(p.key, i); prev = i;
  }
  return out;
}

export function words(text: string): Set<string> {
  return new Set(text.replace(/\]\([^)]*\)/g, "]").toLowerCase().match(/[a-z0-9][a-z0-9_-]{2,}/g) ?? []);
}
const ident = (p: Part) => (isItem(p) ? ["item:" + p.name] : p.kind === "term" ? ["term:" + p.doc + "#" + p.name] : []);
const refsOf = (p: Part) => [...p.items.map((i) => "item:" + i), ...p.affects.map((i) => "item:" + i), ...p.terms.map((t) => "term:" + t)];
export function pins(before: Part[], after: Part[], cs: ChangeSet): Map<string, string[]> {
  const bk = byKey(before), ak = byKey(after); const ks = csKeys(cs);
  const vb: Part[] = [], va: Part[] = [];
  for (const k of ks) { const b = bk.get(k), a = ak.get(k); if (b) vb.push(b); if (a) va.push(a); }
  const csIdent = new Set([...vb, ...va].flatMap(ident)); const csRefs = new Set([...vb, ...va].flatMap(refsOf));
  const wb = new Set(vb.flatMap((p) => [...words(p.text)])), wa = new Set(va.flatMap((p) => [...words(p.text)]));
  const afterSem = after.filter(isSem); const tok = new Map(afterSem.map((p) => [p.key, words(p.text)] as [string, Set<string>]));
  const diff = [...new Set([...wb, ...wa])].filter((w) => wb.has(w) !== wa.has(w)).sort();
  const limit = afterSem.length / 3;
  const live = diff.filter((w) => afterSem.filter((p) => tok.get(p.key)!.has(w)).length <= limit);
  const out = new Map<string, string[]>();
  for (const p of afterSem) {
    if (ks.has(p.key)) continue; const r: string[] = [];
    if (refsOf(p).some((x) => csIdent.has(x)) || ident(p).some((x) => csRefs.has(x))) r.push("link");
    for (const w of live) if (tok.get(p.key)!.has(w)) r.push("word:" + w);
    if (r.length) out.set(p.key, r);
  }
  return out;
}
export const pinWords = (before: Part[], after: Part[], cs: ChangeSet) => {
  const bk = byKey(before), ak = byKey(after); const ks = csKeys(cs);
  const wb = new Set([...ks].flatMap((k) => (bk.get(k) ? [...words(bk.get(k)!.text)] : []))), wa = new Set([...ks].flatMap((k) => (ak.get(k) ? [...words(ak.get(k)!.text)] : [])));
  return { added: [...wa].filter((w) => !wb.has(w)).sort(), dropped: [...wb].filter((w) => !wa.has(w)).sort() };
};

export function lineMap(texts: Texts, parts: Part[]): Map<string, number> {
  const m = new Map<string, number>(); const cur: Record<string, number> = {};
  for (const p of parts) {
    if (p.kind === "skeleton") continue;
    const t = texts[p.doc];
    if (p.kind === "frontmatter") { m.set(p.key, 2); continue; }
    let i = t.indexOf(p.text, cur[p.doc] ?? 0);
    while (i > 0 && t[i - 1] !== "\n") i = t.indexOf(p.text, i + 1);
    if (i < 0) { m.set(p.key, 0); continue; }
    cur[p.doc] = i + Math.max(1, p.text.length);
    const lead = (p.text.match(/^\n*/) ?? [""])[0].length;
    m.set(p.key, t.slice(0, i).split("\n").length + lead);
  }
  return m;
}
export const show = (p: Part) => p.doc.replace(/^docs\//, "") + " · " + p.kind + (p.title ? " · " + p.title : "") + (isItem(p) ? " · " + p.name.slice(0, 8) : "");
export const trimBlank = (s: string) => s.replace(/^(?:[ \t]*\n)+/, "").replace(/(?:\n[ \t]*)+$/, "");
