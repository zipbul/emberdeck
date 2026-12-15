// t3.ts: round 5 triage packets T3 from the changed parts of census a5.  usage: bun t3.ts
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { partsOf, normalise, type Part } from "/home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/fable-work/r4/parts.ts";

const REPO = "/home/revil/.claude/jobs/7fbd229b/tmp/r4-fable", R4 = "/home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/fable-work/r4", R5 = "/home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/fable-work/r5";
const id8 = (s: string) => s.slice(0, 8);
const ITEM = ["rule", "decision", "requirement"];
const inc = (o: Record<string, number>, k: string, n = 1) => { o[k] = (o[k] ?? 0) + n; };
const git = (args: string[], must = true) => { const r = Bun.spawnSync(["git", "-C", REPO, ...args], { stdout: "pipe", stderr: "pipe" }); if (r.exitCode !== 0) { if (must) throw new Error("git " + args.join(" ") + ": " + r.stderr.toString()); return null; } return r.stdout.toString(); };
const tokens = (s: string) => (s.match(/[\p{L}\p{N}_]+/gu) ?? []).map((t) => t.toLowerCase());
function lev(a: string[], b: string[]) {
  if (a.length < b.length) [a, b] = [b, a];
  let prev = Array.from({ length: b.length + 1 }, (_, j) => j), cur = new Array(b.length + 1);
  for (let i = 1; i <= a.length; i++) { cur[0] = i; for (let j = 1; j <= b.length; j++) cur[j] = Math.min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (a[i - 1] === b[j - 1] ? 0 : 1)); [prev, cur] = [cur, prev]; }
  return prev[b.length];
}
function classOf(a: string, b: string) {
  if (normalise(a) === normalise(b)) return "ws";
  const ta = tokens(a), tb = tokens(b);
  if (ta.join(" ") === tb.join(" ")) return "case-punct";
  if ([...ta].sort().join(" ") === [...tb].sort().join(" ")) return "reorder";
  const d = lev(ta, tb);
  return d <= 3 ? "small" : d <= 10 ? "medium" : "large";
}
const KINDS = ["rule", "decision", "requirement", "term", "usecase", "purpose"];
const CLASSES = ["ws", "case-punct", "reorder", "small", "medium", "large"];
const median = (xs: number[]) => { const s = [...xs].sort((a, b) => a - b), m = s.length >> 1; return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2; };
const mean = (xs: number[]) => Math.round((xs.reduce((a, b) => a + b, 0) / xs.length) * 1000) / 1000;

const bytes = (s: string) => new TextEncoder().encode(s).length;
const trimEnd = (s: string) => s.replace(/\s+$/, "");

function changedParts() {
  const log = git(["log", "--first-parent", "--format=%H%x09%cI%x09%s", "--", "docs"])!.trim().split("\n").map((l) => { const [h, d, ...s] = l.split("\t"); return { h, d, s: s.join("\t") }; });
  const rows: any[] = []; let skipped = 0;
  for (const c of log) {
    const parent = git(["rev-parse", "--verify", "--quiet", c.h + "^1"], false)?.trim() || null;
    const out = git(["diff-tree", "-r", "--no-renames", "--name-status", "-z", ...(parent ? [parent, c.h] : ["--root", c.h]), "--", "docs"])!;
    const t = out.split("\0").filter((x) => x !== ""), files: { st: string; path: string }[] = [];
    for (let i = 0; i + 1 < t.length; i += 2) files.push({ st: t[i], path: t[i + 1] });
    for (const f of files) {
      const base = f.path.split("/").pop()!;
      if (!f.path.startsWith("docs/") || !f.path.endsWith(".md") || base === "index.md" || base === "log.md" || f.path.startsWith("docs/.emberdeck/")) continue;
      const doc = f.path.slice(5), show = (rev: string | null) => (rev ? git(["show", rev + ":" + f.path], false) : null);
      let A: Part[], B: Part[];
      try { const ta = show(parent), tb = show(c.h); A = ta === null ? [] : partsOf(doc, ta); B = tb === null ? [] : partsOf(doc, tb); } catch { skipped++; continue; }
      const group = (ps: Part[], kinds: string[]) => { const m = new Map<string, Part[]>(); for (const p of ps) if (kinds.includes(p.kind)) { if (!m.has(p.key)) m.set(p.key, []); m.get(p.key)!.push(p); } return m; };
      const ga = group(A, KINDS), gb = group(B, KINDS);
      for (const k of new Set([...ga.keys(), ...gb.keys()])) { const as = ga.get(k) ?? [], bs = gb.get(k) ?? [];
        for (let i = 0; i < Math.max(as.length, bs.length); i++) { const a = as[i], b = bs[i];
          if (a && b && a.text !== b.text) rows.push({ commit: id8(c.h), date: c.d, key: k, kind: a.kind, title: b.title ?? a.title ?? null, class: classOf(a.text, b.text),
            statementDiffers: ITEM.includes(a.kind) ? normalise(a.statement ?? "") !== normalise(b.statement ?? "") : null, before: a.text, after: b.text }); } }
    }
  }
  return { rows, skipped };
}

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

const { rows, skipped } = changedParts();
for (const r of rows) { const s = shownOf(r); r.shownBefore = s.before; r.shownAfter = s.after; r.shownMode = s.mode; r.shownBytes = bytes(s.before) + bytes(s.after); }
const LIMIT = 5000;
const byClass: Record<string, number> = Object.fromEntries(CLASSES.map((c) => [c, 0])), overLimit: Record<string, number> = Object.fromEntries(CLASSES.map((c) => [c, 0]));
for (const r of rows) { inc(byClass, r.class); if (r.shownBytes > LIMIT) inc(overLimit, r.class); }
const shownStats = Object.fromEntries(CLASSES.filter((c) => byClass[c] > 0).map((c) => { const xs = rows.filter((r) => r.class === c).map((r) => r.shownBytes); return [c, { median: median(xs), mean: mean(xs) }]; }));
const rng = mulberry32(5);
const draw = (xs: any[], k: number) => { const a = [...xs]; for (let i = 0; i < Math.min(k, a.length); i++) { const j = i + Math.floor(rng() * (a.length - i)); [a[i], a[j]] = [a[j], a[i]]; } return a.slice(0, k); };
const of = (c: string) => rows.filter((r) => r.class === c);
const eligible = { medium: of("medium").filter((r) => r.shownBytes <= LIMIT), large: of("large").filter((r) => r.shownBytes <= LIMIT) };
const picked = { ws: of("ws"), "case-punct": of("case-punct"), reorder: of("reorder"), small: of("small"), medium: draw(eligible.medium, 20), large: draw(eligible.large, 10) };
const sample = [...picked.ws, ...picked["case-punct"], ...picked.reorder, ...picked.small, ...picked.medium, ...picked.large];
for (let i = 0; i < sample.length - 1; i++) { const j = i + Math.floor(rng() * (sample.length - i)); [sample[i], sample[j]] = [sample[j], sample[i]]; }
const T = readFileSync(join(R4, "data/packets/T.md"), "utf8");
const head = T.slice(T.indexOf("# Triage packet"), T.indexOf("\n## Case 1") + 1);
const size = Math.ceil(sample.length / 4), PK = join(R5, "data/packets"); mkdirSync(PK, { recursive: true });
const map: any[] = [], packets: any[] = [];
for (let p = 0; p < 4; p++) {
  const cs = sample.slice(p * size, (p + 1) * size);
  const body = cs.map((r, i) => { map.push({ packet: p + 1, case: i + 1, commit: r.commit, date: r.date, key: r.key, kind: r.kind, title: r.title, class: r.class, statementDiffers: r.statementDiffers, shownBytes: r.shownBytes });
    return "## Case " + (i + 1) + "\n\n### Before\n\n" + r.shownBefore + "\n\n### After\n\n" + r.shownAfter + "\n"; }).join("\n");
  const f = join(PK, "T3-" + (p + 1) + ".md"), text = head + body; writeFileSync(f, text); packets.push({ file: "data/packets/T3-" + (p + 1) + ".md", cases: cs.length, bytes: bytes(text) });
}
writeFileSync(join(PK, "T3.map.json"), JSON.stringify(map, null, 1) + "\n");
const sampleByClass = Object.fromEntries(Object.entries(picked).map(([c, xs]) => [c, xs.length]));
const all = {
  repoHead: git(["rev-parse", "HEAD"])!.trim(), changedParts: rows.length, filesSkippedPartsOfThrew: skipped, byClass, shownBytesByClass: shownStats,
  shownBytesLimit: LIMIT, overLimitByClass: overLimit, eligibleUnderLimit: { medium: eligible.medium.length, large: eligible.large.length },
  sampleByClass, sampleTotal: sample.length, packets, anomalies,
  method: {
    listOrder: "census a5 order: git log --first-parent -- docs (newest first), files in diff-tree order, part keys in order of first appearance (before, then after)",
    shown: "rule/decision/requirement: heading line, blank line, then the field blocks ('- Name: ' line plus continuation lines up to the next '- ' line, trailing blank lines dropped) whose collapsed-white-space text differs, matched by field name and occurrence, in each side's document order; class ws and other kinds: whole part; each side trimmed at the end; shownBytes = UTF-8 bytes before + after",
    draw: "mulberry32(seed 5), one generator: medium then large drawn by partial Fisher-Yates over the eligible list in list order (i = 0..k-1, j = i + floor(rng() * (n - i)), swap, take first k); then the sample (ws, small in list order, medium, large in drawn order) shuffled by forward Fisher-Yates with the same generator; packets of ceil(N/4) cases in shuffled order",
  },
  parts: rows.map((r) => ({ commit: r.commit, date: r.date, key: r.key, kind: r.kind, title: r.title, class: r.class, statementDiffers: r.statementDiffers, shownMode: r.shownMode, shownBytes: r.shownBytes, before: r.before, after: r.after })),
};
writeFileSync(join(R5, "data/t3-all.json"), JSON.stringify(all, null, 1) + "\n");
const { parts: _p, ...summary } = all;
console.log(JSON.stringify(summary));
