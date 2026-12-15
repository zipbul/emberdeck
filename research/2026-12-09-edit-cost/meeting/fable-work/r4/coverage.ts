// coverage.ts: what each confirmer of the reproduction was shown: per concept document, the bytes of its lines whose text occurs in the session's REPL results.
// usage: bun coverage.ts <repro dir>   (reads <repro dir>/transcripts/*.jsonl and <repro dir>/repro1/docs, <repro dir>/repro2/docs)
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
const [repro] = Bun.argv.slice(2);
const norm = (s: string) => s.replaceAll("&lt;", "<").replaceAll("&gt;", ">").replaceAll("&amp;", "&").replaceAll("\\n", "\n").replace(/[^\p{L}\p{N}]/gu, "").toLowerCase();
const walk = (root: string, d = ""): string[] => readdirSync(join(root, d)).flatMap((n) => {
  const p = d ? d + "/" + n : n;
  if (n === ".emberdeck") return [];
  if (statSync(join(root, p)).isDirectory()) return walk(root, p);
  return n.endsWith(".md") && n !== "index.md" && n !== "log.md" ? [p] : [];
}).sort();
const median = (a: number[]) => { const s = [...a].sort((x, y) => x - y); return s.length ? s[Math.floor(0.5 * s.length)] : null; };
const midpoint = (a: number[]) => { const s = [...a].sort((x, y) => x - y); const n = s.length; return n ? (n % 2 ? s[(n - 1) / 2] : (s[n / 2 - 1] + s[n / 2]) / 2) : null; };
const pct = (x: number) => +(100 * x).toFixed(1);
const sessions = readdirSync(join(repro, "transcripts")).filter((n) => n.endsWith(".jsonl")).sort();
for (const name of sessions) {
  const copy = name.includes("repro1") ? "repro1" : name.includes("repro2") ? "repro2" : null;
  if (!copy) throw new Error("no copy for " + name);
  const entries = readFileSync(join(repro, "transcripts", name), "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l));
  const repl = new Set<string>(); const other: Record<string, number> = {};
  for (const e of entries) if (e.type === "assistant" && Array.isArray(e.message?.content)) for (const b of e.message.content) if (b.type === "tool_use") { if (b.name === "REPL") repl.add(b.id); else other[b.name] = (other[b.name] || 0) + 1; }
  const shown: string[] = [];
  for (const e of entries) if (e.type === "user" && Array.isArray(e.message?.content)) for (const b of e.message.content) if (b.type === "tool_result" && repl.has(b.tool_use_id)) shown.push(typeof b.content === "string" ? b.content : (b.content || []).map((x: any) => x.text ?? "").join("\n"));
  const hay = norm(shown.join("\n"));
  const root = join(repro, copy, "docs"); const docs = walk(root);
  if (docs.length !== 15) throw new Error(copy + " has " + docs.length + " documents");
  let allShown = 0, allTotal = 0; const coverage: Record<string, number> = {}; const ratios: number[] = [];
  for (const d of docs) {
    let s = 0, t = 0;
    for (const line of readFileSync(join(root, d), "utf8").split("\n")) {
      const cs = [...norm(line)]; if (cs.length < 30) continue;
      const b = Buffer.byteLength(line); t += b; if (hay.includes(cs.slice(0, 60).join(""))) s += b;
    }
    allShown += s; allTotal += t; coverage[d] = pct(s / t); ratios.push(s / t);
  }
  const below = ratios.filter((r) => r < 0.95);
  console.log(JSON.stringify({ session: name, copy, replToolUses: repl.size, otherToolUses: Object.values(other).reduce((a, n) => a + n, 0), otherByName: other, replResults: shown.length,
    coveragePct: coverage, shownBytes: allShown, countedBytes: allTotal, sharePct: pct(allShown / allTotal), docsAtOrAbove95: ratios.length - below.length, docsBelow95: below.length,
    medianBelow95Pct: below.length ? pct(median(below)!) : null, midpointMedianBelow95Pct: below.length ? pct(midpoint(below)!) : null }));
}
