import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { applyEdits, assign, base, bundleParts, byKey, bytesOf, changeSet, csKeys, isItem, isSem, LAYOUTS, lineMap, pins, show, trimBlank, units } from "./lib.ts";
import type { Edit, Part } from "./lib.ts";
const args = Bun.argv.slice(2); const pos: string[] = []; const opt: Record<string, string | true> = {};
for (let i = 0; i < args.length; i++) { const a = args[i]; if (a === "--nopin") opt.nopin = true; else if (a === "--only" || a === "--layouts") opt[a.slice(2)] = args[++i]; else pos.push(a); }
if (pos.length !== 3) { console.error("usage: bun build-scan.ts <cases.json> <packets dir> <maps dir> [--only id,id] [--layouts S11,S4,SD,S1] [--nopin]"); process.exit(2); }
const [casesPath, packDir, mapDir] = pos;
const only = typeof opt.only === "string" ? opt.only.split(",") : null;
const layouts = typeof opt.layouts === "string" ? opt.layouts.split(",") : ["S11"];
for (const l of layouts) if (!LAYOUTS.includes(l)) throw new Error("unknown layout " + l);
mkdirSync(packDir, { recursive: true }); mkdirSync(mapDir, { recursive: true });
const B0 = base();
const r2 = B0.parts.find((p) => isItem(p) && p.name.startsWith("1cffc6ad"));
if (r2 && !/\bsetting\b/.test(r2.text)) throw new Error("R2: item 1cffc6ad does not hold the word setting");
const duty = (withPins: boolean) => [
  "# Scan packet", "",
  "You are one of several independent judges. Your whole input is this packet; use nothing else (no files, no tools, no memory of the product).", "",
  "The packet holds one change to a specification (each changed part before and after), and then other parts of the same specification, each under a handle such as P012. The specification has more parts than this packet shows; other judges read the rest.", "",
  "Duty: read every part, and report each part that the change bears on, in exactly one of these relations:",
  "- conflict: the part, as it reads, and a changed part, as it now reads, state or oblige incompatible things for some case, alone or together with other parts (name them);",
  "- stale: the part says something that held of the old text of a changed part and does not hold of the new text: a restatement, a summary, an example, a count, a step, a definition, a reason;",
  "- exception: the part and a changed part, as it now reads, apply to one case with different outcomes, and neither excludes the other's case;",
  "- depends: the part does not refer to a changed part, no changed part refers to it, and yet the change makes the part wrong, incomplete or misleading.",
  'Report under "uncovered" each case that the old text covered and that, as far as this packet shows, no part covers now.',
  "Do not report a part because it refers to a changed part or shares words with it; report it only when one of the relations holds, and only for what this change causes. A fault that was there before the change, and that the change does not make worse, is not your duty.",
  ...(withPins ? ['Candidates. The tool has marked some parts: [link] the part refers to a changed part or a changed part refers to it; [word: w] the part holds the word w, which the change adds or drops. A mark is not a finding: a marked part is reported only when one of the relations holds. Give an explicit answer for every marked part under "candidates".'] : []),
  "Reply with one JSON object and nothing else:",
  '{"reports":[{"handle":"P012","relation":"conflict|stale|exception|depends","quote":"<words copied from the part>","why":"<one sentence>"}],' + (withPins ? '"candidates":[{"handle":"P012","touched":true}],' : "") + '"uncovered":["<one sentence each>"],"read":"<the handle of the last part you read>"}', "",
  "# Recorded rulings", "",
  "These points were settled before this change. Do not report what they cover.",
  "- R1. Where two requirements can apply to one run of a command with different exit statuses and neither excludes the other's case, that is a known open point of the specification as it stood before the change. Report such a pair only if this change creates the overlap or removes an exclusion that covered it.",
  ...(r2 ? ['- R2. The word "setting" in the requirement "' + r2.title + '" (1cffc6ad) is accepted as it stands.'] : []),
].join("\n");
const mark = (ps: string[] | undefined) => {
  if (!ps) return ""; const w = ps.filter((x) => x.startsWith("word:")).map((x) => x.slice(5));
  return (ps.includes("link") ? " · [link]" : "") + (w.length ? " · [word: " + w.join(", ") + "]" : "");
};
type C = { id: string; edits: Edit[]; base?: Edit[] };
const cases: C[] = JSON.parse(readFileSync(casesPath, "utf8"));
const summary: any[] = [];
for (const c of cases) {
  if (only && !only.includes(c.id)) continue;
  const pre = c.base ? applyEdits(B0.texts, c.base) : { texts: B0.texts, sources: {} };
  const post = applyEdits(pre.texts, c.edits, pre.sources);
  const bp = c.base ? bundleParts(pre.texts) : B0.parts; const ap = bundleParts(post.texts);
  const cs = changeSet(bp, ap); const ks = csKeys(cs); const pin = pins(bp, ap, cs);
  const bk = byKey(bp), ak = byKey(ap); const lb = lineMap(pre.texts, bp), la = lineMap(post.texts, ap);
  const order = [...ks].map((k) => { const p = (ak.get(k) ?? bk.get(k))!; return { k, doc: p.doc, line: ak.has(k) ? la.get(k)! : lb.get(k)! }; })
    .sort((x, y) => (x.doc < y.doc ? -1 : x.doc > y.doc ? 1 : x.line - y.line));
  let change = "# The change\n\n";
  for (const { k } of order) { const b = bk.get(k), a = ak.get(k); change += "## Changed part: " + show((a ?? b)!) + "\n\n### Before\n\n" + (b ? trimBlank(b.text) : "(new part)") + "\n\n### After\n\n" + (a ? trimBlank(a.text) : "(removed)") + "\n\n"; }
  const afterSem = ap.filter(isSem); const rest = afterSem.filter((p) => !ks.has(p.key));
  const map: any = { ...cs, sources: Object.keys(post.sources), units: {} };
  const sum: any = { id: c.id, changed: cs.changed.length, added: cs.added.length, removed: cs.removed.length, other: cs.other.length, outside: rest.length, pinned: pin.size, layouts: {} };
  if (ks.size === 0) sum.warning = "no semantic part changed";
  for (const l of layouts) {
    const at = assign(l, afterSem); const n = units(l).length; const groups: Part[][] = Array.from({ length: n }, () => []);
    for (const p of rest) groups[at.get(p.key)!].push(p);
    const sizes: number[] = []; let covered = 0;
    groups.forEach((g, i) => {
      if (!g.length) return; covered += g.length;
      const uid = c.id + "." + l + "." + String(i + 1).padStart(2, "0");
      const handles: Record<string, any> = {}; const pinsOf: Record<string, string[]> = {};
      const body = (withPins: boolean) => "# Parts (" + g.length + ")\n\n" + g.map((p, j) => {
        const h = "P" + String(j + 1).padStart(3, "0");
        return "## " + h + " · " + show(p) + (withPins ? mark(pin.get(p.key)) : "") + "\n\n" + trimBlank(p.text) + "\n";
      }).join("\n");
      g.forEach((p, j) => { const h = "P" + String(j + 1).padStart(3, "0"); handles[h] = { key: p.key, kind: p.kind, title: p.title ?? "" }; if (pin.has(p.key)) pinsOf[h] = pin.get(p.key)!; });
      const pt = duty(true) + "\n\n" + change + body(true);
      writeFileSync(packDir + "/" + uid + ".pin.md", pt);
      const entry: any = { handles, pins: pinsOf, bytes: bytesOf(pt), parts: g.length };
      if (opt.nopin) { const nt = duty(false) + "\n\n" + change + body(false); writeFileSync(packDir + "/" + uid + ".nopin.md", nt); entry.bytesNopin = bytesOf(nt); }
      map.units[uid] = entry; sizes.push(entry.bytes);
    });
    if (covered !== rest.length) throw new Error(c.id + " " + l + ": " + covered + " of " + rest.length + " parts placed");
    sum.layouts[l] = { units: sizes.length, min: Math.min(...sizes), max: Math.max(...sizes) };
  }
  writeFileSync(mapDir + "/" + c.id + ".json", JSON.stringify(map, null, 1));
  summary.push(sum);
}
console.log(JSON.stringify(summary, null, 1));
