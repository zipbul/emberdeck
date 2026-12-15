// carbon-s1.ts: maps every fault entry of the s1 judge runs under runs-opus and runs-carbon to parts of the seeded bundle,
// and scores them against the 50 parts of S-s1.md whose text names Codex.
// usage: bun carbon-s1.ts
import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { bundleParts, readBundle, type Part } from "../r4/parts.ts";

const CB = "/home/revil/.gemini/antigravity-cli/brain/bc1f9c01-7794-4045-8393-d20ee83d3252/scratch/packets";
const REPO = "/home/revil/.claude/jobs/7fbd229b/tmp/r4-fable";
const R4 = "/home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/fable-work/r4";
const OUT = "/home/revil/.claude/jobs/7fbd229b/tmp/r5/carbon-s1-score.json";
const FAMILIES = ["runs-opus", "runs-carbon"];
const SEED = {
  doc: "docs/delivery/delivery.md",
  item: "de1a6a06-0f1b-4a11-9fb0-c1558636a21c",
  old: "emberdeck is delivered first to Claude Code and Codex.",
  new: "emberdeck is delivered first to Claude Code.",
};
const CHECK_LINES: [string, number][] = [["docs/delivery/delivery.md", 292], ["docs/delivery/install.md", 193], ["docs/trust/confirmation.md", 191]];
const ITEM_KINDS = ["rule", "decision", "requirement"];
const MANAGED = [/^status: \S+$/, /^verified:$/, /^  by: \S.*$/, /^  at: \S.*$/, /^  - by: \S.*$/, /^    at: \S.*$/];

const texts = readBundle(REPO);
const occurrences = texts[SEED.doc].split(SEED.old).length - 1;
if (occurrences !== 1) throw new Error("seed line found " + occurrences + " times");
texts[SEED.doc] = texts[SEED.doc].replace(SEED.old, () => SEED.new);
const parts = bundleParts(texts);
const changedKey = SEED.doc + "#decision:" + SEED.item;
const changedPart = parts.find((p) => p.key === changedKey);
if (!changedPart || !changedPart.text.includes("- Statement: " + SEED.new)) throw new Error("the seed is not in decision " + SEED.item);
const byKey = new Map(parts.map((p) => [p.key, p]));
const short = (doc: string) => doc.replace(/^docs\//, "");
const lineCount = (doc: string) => { const t = texts[doc]; const n = t.split("\n").length; return t.endsWith("\n") ? n - 1 : n; };

type Range = { part: Part; from: number; to: number };
const ranges: Range[] = [];
for (const doc of Object.keys(texts)) {
  const text = texts[doc];
  const lines = text.split("\n");
  let cursor = 0;
  for (const part of parts.filter((p) => p.doc === doc && p.kind !== "skeleton")) {
    if (part.kind === "frontmatter") {
      const close = lines.indexOf("---", 1);
      ranges.push({ part, from: 1, to: close + 1 });
      cursor = lines.slice(0, close + 1).join("\n").length;
      continue;
    }
    const at = text.indexOf(part.text, cursor);
    const end = at + part.text.length;
    if (at < 0 || (at > 0 && text[at - 1] !== "\n") || (end < text.length && text[end] !== "\n")) throw new Error("cannot locate " + part.key);
    const from = text.slice(0, at).split("\n").length;
    ranges.push({ part, from, to: from + part.text.split("\n").length - 1 });
    cursor = end;
  }
}
const partAt = (doc: string, line: number): Part | null => {
  if (!texts[doc] || line < 1 || line > lineCount(doc)) return null;
  const r = ranges.find((x) => x.part.doc === doc && x.from <= line && line <= x.to);
  return r ? r.part : parts.find((p) => p.doc === doc && p.kind === "skeleton")!;
};

const packetS = readFileSync(R4 + "/data/packets/S-s1.md", "utf8");
const pmap = JSON.parse(readFileSync(R4 + "/data/packets/S-s1.map.json", "utf8")) as { changed: string[]; map: Record<string, { key: string; kind: string; id: string; title?: string }> };
if (pmap.changed.length !== 1 || pmap.changed[0] !== changedKey) throw new Error("S-s1.map.json names another changed part");
const heads = [...packetS.matchAll(/^## (P\d{3}) · .*$/gm)];
const handleText = new Map<string, string>();
heads.forEach((m, i) => handleText.set(m[1], packetS.slice(m.index! + m[0].length, i + 1 < heads.length ? heads[i + 1].index : packetS.length)));
const CODEX = [...handleText].filter(([, t]) => /\bcodex\b/i.test(t)).map(([h]) => h);
const keyToHandle = new Map(Object.entries(pmap.map).map(([h, v]) => [v.key, h]));
for (const v of Object.values(pmap.map)) if (!byKey.has(v.key)) throw new Error("map key not in the seeded bundle: " + v.key);
const codexKeys = new Set(CODEX.map((h) => pmap.map[h].key));
const handleLabel = (h: string) => { const v = pmap.map[h]; const p = byKey.get(v.key)!; return [h, short(p.doc), v.kind, v.title].filter(Boolean).join(" · "); };
const partLabel = (p: Part) => {
  const h = keyToHandle.get(p.key);
  const id = ITEM_KINDS.includes(p.kind) ? p.name.slice(0, 8) : undefined;
  return [h, short(p.doc), p.kind, p.title, id, p.key === changedKey ? "CHANGED PART" : undefined].filter(Boolean).join(" · ");
};

const docByName = (name: string): string | null => {
  const n = name.toLowerCase().replace(/^docs\//, "");
  const hits = Object.keys(texts).filter((d) => d.toLowerCase() === "docs/" + n || d.toLowerCase().endsWith("/" + n));
  return hits.length === 1 ? hits[0] : null;
};
const items = parts.filter((p) => ITEM_KINDS.includes(p.kind) && /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/.test(p.name));
const UUID = /\b[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\b/gi;
const LINES = /\blines?\s+(\d+(?:\s*[-–]\s*\d+)?(?:\s*(?:,|and)\s*\d+(?:\s*[-–]\s*\d+)?)*)/gi;
const DOCLINE = /(?<![\w./-])((?:[\w-]+\/)*[\w-]+\.md):(\d+)(?:\s*[-–]\s*(\d+))?/gi;
const DOCNAME = /(?<![\w./-])((?:[\w-]+\/)*[\w-]+\.md)\b/gi;

type Fault = { document?: string; part?: string; line?: number; rule?: string; summary?: string; [k: string]: unknown };
type Named = Map<string, Set<string>>;
function mapFault(f: Fault) {
  const named: Named = new Map();
  const notes: string[] = [];
  const add = (p: Part | null | undefined, via: string) => { if (!p) return; if (!named.has(p.key)) named.set(p.key, new Set()); named.get(p.key)!.add(via); };
  const strings = Object.values(f).filter((x): x is string => typeof x === "string");
  const all = strings.join("\n");
  for (const m of all.matchAll(UUID)) { const it = items.find((p) => p.name === m[0].toLowerCase()); if (it) add(it, "a"); }
  for (const m of all.replace(UUID, " ").matchAll(/\b[0-9a-f]{8}\b/gi)) {
    const hits = items.filter((p) => p.name.startsWith(m[0].toLowerCase()));
    if (hits.length === 1) add(hits[0], "a"); else if (hits.length > 1) notes.push("ambiguous prefix " + m[0]);
  }
  const refs: { doc: string; from: number; to: number }[] = [];
  if (typeof f.document === "string" && Number.isInteger(f.line)) refs.push({ doc: f.document, from: f.line as number, to: f.line as number });
  for (const s of strings) {
    for (const m of s.matchAll(DOCLINE)) { const d = docByName(m[1]); if (d) refs.push({ doc: d, from: +m[2], to: +(m[3] ?? m[2]) }); }
    const docMentions = [...s.matchAll(DOCNAME)].map((m) => ({ at: m.index!, doc: docByName(m[1]) })).filter((x) => x.doc);
    for (const m of s.matchAll(LINES)) {
      const sentence = Math.max(s.lastIndexOf(". ", m.index!), s.lastIndexOf("; ", m.index!));
      const before = docMentions.filter((x) => x.at > sentence && x.at < m.index!);
      const doc = before.length ? before[before.length - 1].doc! : f.document;
      if (!doc) continue;
      for (const piece of m[1].split(/\s*(?:,|and)\s*/)) {
        const r = piece.match(/(\d+)(?:\s*[-–]\s*(\d+))?/);
        if (r) refs.push({ doc, from: +r[1], to: +(r[2] ?? r[1]) });
      }
    }
  }
  for (const r of refs) {
    let hit = false;
    for (let n = r.from; n <= r.to; n++) { const p = partAt(r.doc, n); if (p) { add(p, "b"); hit = true; } }
    if (!hit) notes.push("no line " + short(r.doc) + ":" + r.from + (r.to !== r.from ? "-" + r.to : ""));
  }
  if (typeof f.part === "string" && /\bPurpose\b/.test(f.part) && typeof f.document === "string") add(parts.find((p) => p.doc === f.document && p.kind === "purpose"), "c");
  return { named, notes };
}

const sha = (path: string) => createHash("sha256").update(readFileSync(path)).digest("hex");
const runs = FAMILIES.flatMap((fam) => readdirSync(CB + "/" + fam).filter((n) => /^s1-run\d+$/.test(n)).sort().map((run) => ({ fam, run, dir: CB + "/" + fam + "/" + run })));
const runsFound = Object.fromEntries(FAMILIES.map((fam) => {
  const mine = runs.filter((r) => r.fam === fam);
  return [fam, { s1RunDirectories: mine.length, withVerdictJson: mine.filter((r) => existsSync(r.dir + "/verdict.json")).length, names: mine.map((r) => r.run) }];
}));
const cbEntries = readdirSync(CB, { withFileTypes: true }).map((d) => d.name + (d.isDirectory() ? "/" : "")).sort();
const familyDirs = Object.fromEntries(FAMILIES.map((fam) => [fam, readdirSync(CB + "/" + fam, { withFileTypes: true }).filter((d) => d.isDirectory()).length]));

const packetShas = Object.fromEntries(runs.map((r) => [r.fam + "/" + r.run, existsSync(r.dir + "/packet.md") ? sha(r.dir + "/packet.md").slice(0, 16) : null]));
const firstPacket = runs.find((r) => existsSync(r.dir + "/packet.md"))!;
const PL = readFileSync(firstPacket.dir + "/packet.md", "utf8").split("\n");
const sec4 = PL.findIndex((l) => l.startsWith("## 4. Complete Text of All"));
const pdocs: Record<string, Map<number, string>> = {};
let cur = "";
for (let i = sec4 + 1; i < PL.length; i++) {
  const d = PL[i].match(/^DOCUMENT: (\S+)$/);
  if (d) { cur = d[1]; pdocs[cur] = new Map(); continue; }
  const n = cur ? PL[i].match(/^(\d+): ?(.*)$/) : null;
  if (n) pdocs[cur].set(+n[1], n[2]);
}
let equal = 0, total = 0, omitted = 0, omittedManaged = 0;
for (const [doc, m] of Object.entries(pdocs)) {
  const L = texts[doc]?.split("\n") ?? [];
  for (const [n, t] of m) { total++; if (L[n - 1] === t) equal++; }
  for (let n = 1; n <= (texts[doc] ? lineCount(doc) : 0); n++) if (!m.has(n)) { omitted++; if (MANAGED.some((r) => r.test(L[n - 1]))) omittedManaged++; }
}
const checked = CHECK_LINES.map(([doc, n]) => ({ line: short(doc) + ":" + n, packet: pdocs[doc]?.get(n) ?? null, document: texts[doc].split("\n")[n - 1], equal: pdocs[doc]?.get(n) === texts[doc].split("\n")[n - 1] }));

const schema: Record<string, unknown> = {};
const perRun: Record<string, unknown> = {};
const namedCodex: Record<string, Set<string>> = {};
let viaCOnly = 0;
for (const r of runs) {
  const name = r.fam + "/" + r.run;
  const vp = r.dir + "/verdict.json";
  if (!existsSync(vp)) { schema[name] = "no verdict.json (packet.md " + (packetShas[name] ? "present" : "absent") + ")"; continue; }
  const v = JSON.parse(readFileSync(vp, "utf8")) as { verdict?: string; faults?: Fault[]; [k: string]: unknown };
  const faults = v.faults ?? [];
  schema[name] = { verdictKeys: Object.keys(v), faultKeys: faults.length ? Object.keys(faults[0]) : [], otherFaultKeySets: [...new Set(faults.map((f) => Object.keys(f).join(",")))].filter((k) => k !== Object.keys(faults[0] ?? {}).join(",")) };
  const all: Named = new Map();
  const entries: string[] = [];
  const unmapped: string[] = [];
  faults.forEach((f, i) => {
    const { named, notes } = mapFault(f);
    for (const [k, via] of named) { if (!all.has(k)) all.set(k, new Set()); for (const x of via) all.get(k)!.add(x); if (via.size === 1 && via.has("c")) viaCOnly++; }
    if (!named.size) unmapped.push(JSON.stringify(f).slice(0, 200));
    entries.push(i + ": " + ([...named].map(([k, via]) => (keyToHandle.get(k) ?? (k === changedKey ? "CHANGED" : short(byKey.get(k)!.doc) + "#" + byKey.get(k)!.kind)) + "(" + [...via].sort().join("") + ")").join(", ") || "none") + (notes.length ? " [" + notes.join("; ") + "]" : ""));
  });
  const codexHit = new Set(CODEX.filter((h) => all.has(pmap.map[h].key)));
  namedCodex[name] = codexHit;
  const modelKeys = Object.keys(v).filter((k) => /model|token|usage/i.test(k));
  perRun[name] = {
    verdict: v.verdict,
    faultEntries: faults.length,
    distinctPartsNamed: all.size,
    codexNamed: codexHit.size,
    codexNotNamed: CODEX.filter((h) => !codexHit.has(h)).map(handleLabel),
    namedNotCodex: [...all.keys()].filter((k) => !codexKeys.has(k)).map((k) => partLabel(byKey.get(k)!)),
    unmapped,
    entries,
    modelAndTokens: modelKeys.length ? Object.fromEntries(modelKeys.map((k) => [k, v[k]])) : "not present in verdict.json",
  };
}
const unionOf = (names: string[]) => new Set(names.flatMap((n) => [...(namedCodex[n] ?? [])]));
const scored = Object.keys(namedCodex);
const every = CODEX.filter((h) => scored.every((n) => namedCodex[n].has(h)));
const familyUnion = Object.fromEntries(FAMILIES.map((fam) => [fam, unionOf(scored.filter((n) => n.startsWith(fam + "/"))).size]));

const result = {
  case: "s1: " + short(SEED.doc) + " decision " + SEED.item.slice(0, 8) + " First agents, Statement '" + SEED.old + "' -> '" + SEED.new + "' (in memory, " + occurrences + " occurrence)",
  codexHandles: { count: CODEX.length, pattern: "/\\bcodex\\b/i on the part texts of S-s1.md", partsInS1: handleText.size },
  layout: { cbEntries, runDirectoriesPerFamily: familyDirs, read: "only s1-run*/verdict.json and s1-run*/packet.md; s1 run directories not listed" },
  runsFound: { ...runsFound, scored, packetSha256Prefix: packetShas },
  faultEntrySchema: schema,
  packetLineNumbers: { equalToDocument: checked.every((c) => c.equal), checked, allNumberedLines: { equal, total }, documentLinesNotShown: omitted, ofThoseManagedFrontmatterLines: omittedManaged },
  mapping: {
    a: "full UUIDs and 8-hex tokens in any string field that are (the prefix of) exactly one item ID",
    b: "the entry's document+line, and every 'line N', 'lines N-M[, N..][ and N..]' or '<doc>.md:N' in part/rule/summary; a bare line goes to the last bundle document named before it in the same sentence, else to the entry's document; a range names every part holding one of its lines",
    c: "an entry whose part field names its document's Purpose names that purpose part",
    partNamedOnlyByC: viaCOnly,
    entriesFormat: "<fault index>: <handle, CHANGED, or document#kind>(<rules a/b/c that named it>)",
  },
  runs: perRun,
  codexNamedUnion: { ...familyUnion, all: unionOf(scored).size },
  codexNamedByEveryRun: { count: every.length, runs: scored.length, handles: every },
  usage: "model and token figures: none in any verdict.json (keys: verdict, faults); run directories were not listed, so no other usage file was read",
};
writeFileSync(OUT, JSON.stringify(result, null, 1) + "\n");
console.log(JSON.stringify(result, null, 1));
