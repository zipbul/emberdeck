// t4.ts: round 5 triage packets T4 from the medium and large changed parts in t3-all.json that T3 did not show.  usage: bun t4.ts
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { normalise } from "/home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/fable-work/r4/parts.ts";

const R4 = "/home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/fable-work/r4", R5 = "/home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/fable-work/r5";
const ITEM = ["rule", "decision", "requirement"];
const inc = (o: Record<string, number>, k: string, n = 1) => { o[k] = (o[k] ?? 0) + n; };
const bytes = (s: string) => new TextEncoder().encode(s).length;
const trimEnd = (s: string) => s.replace(/\s+$/, "");

const FIELD = /^- ([^:\s][^:]*):(?: |$)/;
function fieldsOf(text: string) {
  const L = text.split("\n"); const blocks: { id: string; lines: string[] }[] = []; const loose: string[] = []; const seen: Record<string, number> = {};
  let i = 1;
  while (i < L.length) {
    const m = L[i].match(FIELD);
    if (!m) { loose.push(L[i]); i++; continue; }
    let e = i + 1; while (e < L.length && !/^- /.test(L[e])) e++;
    const lines = L.slice(i, e); while (lines.length && lines[lines.length - 1].trim() === "") lines.pop();
    inc(seen, m[1]); blocks.push({ id: m[1] + "#" + seen[m[1]], lines }); i = e;
  }
  return { head: L[0], blocks, loose };
}
const anomalies = { looseLinesDiffer: [] as string[], nothingButHeadingDiffers: [] as string[], noFieldOrHeadingDiffersFallbackWhole: [] as string[], wsDisplaysIdentical: [] as string[] };
function shownOf(r: any) {
  if (!ITEM.includes(r.kind) || r.class === "ws") { const s = { before: trimEnd(r.before), after: trimEnd(r.after), mode: "whole" }; if (r.class === "ws" && s.before === s.after) anomalies.wsDisplaysIdentical.push(r.commit + " " + r.key); return s; }
  const A = fieldsOf(r.before), B = fieldsOf(r.after);
  const na = new Map(A.blocks.map((b) => [b.id, normalise(b.lines.join("\n"))])), nb = new Map(B.blocks.map((b) => [b.id, normalise(b.lines.join("\n"))]));
  const differs = (id: string) => na.get(id) !== nb.get(id);
  const ids = [...new Set([...na.keys(), ...nb.keys()])];
  const anyField = ids.some(differs), headDiffers = normalise(A.head) !== normalise(B.head);
  if (normalise(A.loose.join("\n")) !== normalise(B.loose.join("\n"))) anomalies.looseLinesDiffer.push(r.commit + " " + r.key);
  if (!anyField && !headDiffers) { anomalies.noFieldOrHeadingDiffersFallbackWhole.push(r.commit + " " + r.key); return { before: trimEnd(r.before), after: trimEnd(r.after), mode: "whole-fallback" }; }
  if (!anyField) anomalies.nothingButHeadingDiffers.push(r.commit + " " + r.key);
  const pick = (F: ReturnType<typeof fieldsOf>) => trimEnd([F.head, "", ...F.blocks.filter((b) => differs(b.id)).flatMap((b) => b.lines)].join("\n"));
  return { before: pick(A), after: pick(B), mode: "fields" };
}

function mulberry32(a: number) { return () => { a |= 0; a = (a + 0x6d2b79f5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }; }

const all = JSON.parse(readFileSync(join(R5, "data/t3-all.json"), "utf8"));
const rows: any[] = all.parts;
for (const r of rows) { const s = shownOf(r); if (s.mode !== r.shownMode || bytes(s.before) + bytes(s.after) !== r.shownBytes) throw new Error("shown text differs from t3-all.json: " + r.commit + " " + r.key); r.shownBefore = s.before; r.shownAfter = s.after; }
const id = (r: any) => r.commit + "\t" + r.key;
if (new Set(rows.map(id)).size !== rows.length) throw new Error("commit and key do not identify a part");
const T3MAP: any[] = JSON.parse(readFileSync(join(R5, "data/packets/T3.map.json"), "utf8"));
const byId = new Map(rows.map((r) => [id(r), r]));
if (T3MAP.some((m) => !byId.has(id(m)))) throw new Error("T3.map.json names a part missing from t3-all.json");
const inT3 = new Set(T3MAP.map(id));
const LIMIT = 5000;
const of = (c: string) => rows.filter((r) => r.class === c);
const eligible = { medium: of("medium").filter((r) => !inT3.has(id(r)) && r.shownBytes <= LIMIT), large: of("large").filter((r) => !inT3.has(id(r)) && r.shownBytes <= LIMIT) };
const rng = mulberry32(6);
const draw = (xs: any[], k: number) => { const a = [...xs]; for (let i = 0; i < Math.min(k, a.length); i++) { const j = i + Math.floor(rng() * (a.length - i)); [a[i], a[j]] = [a[j], a[i]]; } return a.slice(0, k); };
const picked = { medium: draw(eligible.medium, 60), large: draw(eligible.large, 60) };
const sample = [...picked.medium, ...picked.large];
for (let i = 0; i < sample.length - 1; i++) { const j = i + Math.floor(rng() * (sample.length - i)); [sample[i], sample[j]] = [sample[j], sample[i]]; }
const T = readFileSync(join(R4, "data/packets/T.md"), "utf8");
const head = T.slice(T.indexOf("# Triage packet"), T.indexOf("\n## Case 1") + 1);
const caseText = (r: any, i: number) => "## Case " + (i + 1) + "\n\n### Before\n\n" + r.shownBefore + "\n\n### After\n\n" + r.shownAfter + "\n";
const PK = join(R5, "data/packets");
for (let p = 1; p <= 4; p++) { const ms = T3MAP.filter((m) => m.packet === p).sort((a, b) => a.case - b.case);
  if (head + ms.map((m, i) => caseText(byId.get(id(m)), i)).join("\n") !== readFileSync(join(PK, "T3-" + p + ".md"), "utf8")) throw new Error("layout does not rebuild T3-" + p + ".md"); }
const N = 5, size = 24;
if (sample.length !== N * size) throw new Error("sample of " + sample.length + " cases, not " + N * size);
mkdirSync(PK, { recursive: true });
const map: any[] = [], packets: any[] = [];
for (let p = 0; p < N; p++) {
  const cs = sample.slice(p * size, (p + 1) * size);
  const body = cs.map((r, i) => { map.push({ packet: p + 1, case: i + 1, commit: r.commit, date: r.date, key: r.key, kind: r.kind, title: r.title, class: r.class, statementDiffers: r.statementDiffers, shownBytes: r.shownBytes });
    return caseText(r, i); }).join("\n");
  const f = join(PK, "T4-" + (p + 1) + ".md"), text = head + body; writeFileSync(f, text); packets.push({ file: "data/packets/T4-" + (p + 1) + ".md", cases: cs.length, bytes: bytes(text) });
}
writeFileSync(join(PK, "T4.map.json"), JSON.stringify(map, null, 1) + "\n");
console.log(JSON.stringify({ repoHead: all.repoHead, shownBytesLimit: LIMIT, inT3: inT3.size, eligible: { medium: eligible.medium.length, large: eligible.large.length },
  sampleByClass: { medium: picked.medium.length, large: picked.large.length }, sampleTotal: sample.length, packets,
  method: "t3-all.json parts in list order; medium and large parts not in T3.map.json (commit and key) with shownBytes <= 5000; mulberry32(seed 6), one generator: medium then large drawn by partial Fisher-Yates (i = 0..k-1, j = i + floor(rng() * (n - i)), swap, take first k); the 120 (medium then large in drawn order) shuffled by forward Fisher-Yates with the same generator; 5 packets of 24 cases in shuffled order; head and case layout of t3.ts" }));
