import { readBundle, bundleParts, normalise } from "/home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/fable-work/r4/parts.ts";
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
const REPO = "/home/revil/.claude/jobs/7fbd229b/tmp/r4-fable";
const R4 = "/home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/fable-work/r4";
const OUT = "/home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/fable-work/r5/data/packets";
type C = { type: string; expect: "changed" | "same"; id8: string; field: string; old?: string; next?: string; ws?: boolean };
const cases: C[] = [
  { type: "A1", expect: "changed", id8: "c304e1d5", field: "Statement", old: "as `items`, every requirement of the", next: "as `items`, the first requirement of the" },
  { type: "A2", expect: "changed", id8: "36003828", field: "Statement", old: "code links is reviewed and each of its code declarations", next: "code links is reviewed or each of its code declarations" },
  { type: "A3", expect: "changed", id8: "22568818", field: "Statement", old: "is recorded only while", next: "is recorded while" },
  { type: "A4", expect: "changed", id8: "2a51ef9c", field: "Statement", old: "[confirmed](#term:confirmed)", next: "[confirmed](#term:buildable)" },
  { type: "A5", expect: "changed", id8: "bda1b553", field: "Statement", old: "first 8,000 bytes", next: "first 8,000 characters" },
  { type: "A6", expect: "changed", id8: "484a8459", field: "Statement", old: "evaluated deny,\n  then ask, then allow", next: "evaluated ask,\n  then deny, then allow" },
  { type: "A7", expect: "changed", id8: "fc41ce96", field: "Statement", old: "a warning to the user", next: "a warning to the agent" },
  { type: "A8", expect: "changed", id8: "79c532ad", field: "Statement", old: "`reviewed`, `new`, `changed` or `removed`", next: "`reviewed`, `changed` or `removed`" },
  { type: "A9", expect: "changed", id8: "cef27c49", field: "Statement", old: "MUST then exit 2 on", next: "MUST then exit 1 on" },
  { type: "A10", expect: "changed", id8: "9bae9473", field: "Statement", old: "confirms them before the code", next: "confirms them after the code" },
  { type: "A11", expect: "changed", id8: "23831160", field: "Statement", old: "the documents that are not [buildable]", next: "the document that is not [buildable]" },
  { type: "A12", expect: "changed", id8: "f175cf47", field: "Statement", old: "1 when it has at least one", next: "1 when it has at most one" },
  { type: "A13", expect: "changed", id8: "81eb4aa0", field: "Statement", old: "labelled as such.[^plan]", next: "labelled as such.[^handoff]" },
  { type: "A14", expect: "changed", id8: "1bcfefe0", field: "Statement", old: "`--version` or `-V`", next: "`--version` or `-v`" },
  { type: "A15", expect: "changed", id8: "26d23de2", field: "Statement", old: "`emberdeck confirm <path>`", next: "emberdeck confirm <path>" },
  { type: "A16", expect: "changed", id8: "0d3504d9", field: "Statement", ws: true },
  { type: "B1", expect: "same", id8: "442a060f", field: "Statement", old: "Codex loads hooks only\n  from trusted project layers", next: "Hooks are loaded by Codex only\n  from trusted project layers" },
  { type: "B2", expect: "same", id8: "5e4cb323", field: "Statement", old: "by path filtering, branch filtering or a commit message", next: "by branch filtering, path filtering or a commit message" },
  { type: "B3", expect: "same", id8: "573c5e71", field: "Statement", old: "first 8,000 bytes", next: "first 8000 bytes" },
  { type: "B4", expect: "same", id8: "8edd84aa", field: "Statement", old: "re-opens it", next: "reopens it" },
  { type: "B5", expect: "same", id8: "d7c084cb", field: "Rationale", old: "code link does not\n  make", next: "code link doesn't\n  make" },
  { type: "B6", expect: "same", id8: "c26bf4f0", field: "Rationale", old: "unpacked archive; with `docs/`", next: "unpacked archive. With `docs/`" },
  { type: "B7", expect: "same", id8: "6e60ffba", field: "Alternatives", old: "Heuristic checks, for example several", next: "Heuristic checks, e.g. several" },
  { type: "B8", expect: "same", id8: "d47d60c8", field: "Rationale", old: "verifies mechanical matches", next: "verifies *mechanical* matches" },
  { type: "B9", expect: "same", id8: "88c25be8", field: "Statement", old: "conformant when every non-reserved", next: "conformant when each non-reserved" },
  ...(process.env.B10 ? [JSON.parse(process.env.B10) as C] : []),
];
const texts = readBundle(REPO);
const parts = bundleParts(texts);
const count = (h: string, n: string) => h.split(n).length - 1;
function field(text: string, name: string): string {
  const L = text.split("\n"); const s = L.findIndex((x) => x.startsWith("- " + name + ": "));
  if (s < 0) throw new Error("no field " + name);
  let e = s + 1; while (e < L.length && !/^- /.test(L[e]) && !/^##? /.test(L[e])) e++;
  while (e > s + 1 && L[e - 1] === "") e--;
  return L.slice(s, e).join("\n");
}
function clause(a: string, b: string, raw: boolean): [string, string] {
  const x = raw ? a : normalise(a), y = raw ? b : normalise(b);
  let p = 0; while (p < x.length && p < y.length && x[p] === y[p]) p++;
  let s = 0; while (s < x.length - p && s < y.length - p && x[x.length - 1 - s] === y[y.length - 1 - s]) s++;
  const bound = /[.;:](?=\s)|^- [A-Za-z]+: /g;
  let st = 0; for (const m of x.slice(0, p).matchAll(/[.;](\s+)|^- [A-Za-z]+: /g)) st = m.index! + m[0].length;
  const endOf = (t: string, from: number) => { const m = t.slice(from).match(/[.;](?=\s|$)/); return m ? from + m.index! + 1 : t.length; };
  let bx = x.slice(st, endOf(x, x.length - s)), by = y.slice(st, endOf(y, y.length - s));
  const cut = (t: string, d0: number, d1: number) => { if (t.length <= 300) return t; const room = Math.max(0, 300 - (d1 - d0)); const a0 = Math.max(0, d0 - Math.floor(room / 2)); return t.slice(a0, a0 + 300); };
  return [cut(bx, p - st, x.length - s - st), cut(by, p - st, y.length - s - st)];
}
let seed = 20261211;
const rnd = () => { seed = (seed + 0x6d2b79f5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
const order = cases.map((_, i) => i); for (let i = order.length - 1; i > 0; i--) { const j = Math.floor(rnd() * (i + 1)); [order[i], order[j]] = [order[j], order[i]]; }
const T = readFileSync(R4 + "/data/packets/T.md", "utf8");
let md = T.slice(T.indexOf("# Triage packet"), T.indexOf("## Case 1"));
const map: any[] = []; const used = new Set<string>();
order.forEach((k, n) => {
  const c = cases[k];
  const ps = parts.filter((p) => p.name.startsWith(c.id8)); if (ps.length !== 1) throw new Error(c.type + " part " + c.id8 + " " + ps.length);
  const p = ps[0]; if (used.has(p.key)) throw new Error("reused " + p.key); used.add(p.key);
  const before = c.field === "Statement" ? p.statement! : field(p.text, c.field);
  if (count(texts[p.doc], before) !== 1) throw new Error(c.type + " block not unique in doc");
  let after: string;
  if (c.ws) { const L = before.split("\n"); if (L.length < 2) throw new Error("A16 one line"); after = L[0] + "\n\n" + L.slice(1).map((l) => l.replace(/^  /, "")).join("\n"); }
  else { if (count(before, c.old!) !== 1) throw new Error(c.type + " old not unique: " + count(before, c.old!)); after = before.replace(c.old!, () => c.next!); }
  if (c.type === "A13") { const f = c.next!.match(/\[\^([^\]]+)\]/)![1]; if (!texts[p.doc].includes("\n[^" + f + "]: ")) throw new Error("A13 footnote undefined"); }
  if (c.type === "A4") { const t = c.next!.match(/#term:([^)]+)/)![1]; if (!parts.some((q) => q.doc === p.doc && q.kind === "term" && q.name === decodeURIComponent(t))) throw new Error("A4 term undefined"); }
  md += "## Case " + (n + 1) + "\n\n### Before\n\n" + before + "\n\n### After\n\n" + after + "\n\n";
  const [cb, ca] = clause(before, after, !!c.ws);
  map.push({ case: n + 1, type: c.type, expect: c.expect, id8: c.id8, doc: p.doc, kind: p.kind, title: p.title, before: cb, after: ca });
});
mkdirSync(OUT, { recursive: true });
writeFileSync(OUT + "/T2.md", md);
writeFileSync(OUT + "/T2.map.json", JSON.stringify(map, null, 1) + "\n");
console.log(JSON.stringify({ bytes: Buffer.byteLength(md), cases: map.length }));
