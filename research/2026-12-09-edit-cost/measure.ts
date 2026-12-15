#!/usr/bin/env bun
// usage: bun measure.ts <repo dir> [emberdeck binary] [out.json]
import { readdirSync, readFileSync, writeFileSync, statSync } from "node:fs";
import { join } from "node:path";
const [repo, bin = "emberdeck", out = ""] = Bun.argv.slice(2);
const docs: string[] = [];
const walk = (d: string) => { for (const n of readdirSync(join(repo, d))) { const p = join(d, n); if (n.startsWith(".")) continue; if (statSync(join(repo, p)).isDirectory()) walk(p); else if (n.endsWith(".md") && n !== "index.md" && n !== "log.md") docs.push(p); } };
walk("docs");
const rows: any[] = [];
for (const doc of docs.sort()) {
  const path = join(repo, doc);
  const orig = readFileSync(path, "utf8");
  const lines = orig.split("\n");
  lines.forEach((l, i) => {
    const m = l.match(/^- ID: ([0-9a-f-]{36})$/);
    if (!m) return;
    let k = i + 1;
    while (k < lines.length && !lines[k].startsWith("- Statement: ") && !lines[k].startsWith("## ")) k++;
    if (k >= lines.length || !lines[k].startsWith("- Statement: ")) return;
    const edited = [...lines]; edited[k] = edited[k].replace("- Statement: ", "- Statement: Indeed ");
    writeFileSync(path, edited.join("\n"));
    const r = Bun.spawnSync([bin, "status", "--bundle", "docs"], { cwd: repo });
    writeFileSync(path, orig);
    const first = JSON.parse(new TextDecoder().decode(r.stdout).split("\n")[0]);
    rows.push({ doc, id: m[1], docsReopened: first.documents.total - first.documents.confirmed, docsFlagged: first.documents.flagged, filesReopened: first.files.total - first.files.reviewed });
  });
}
const stats = (a: number[]) => { const s = [...a].sort((x, y) => x - y); const q = (p: number) => s[Math.min(s.length - 1, Math.floor(p * s.length))]; return { median: q(0.5), mean: +(a.reduce((x, y) => x + y, 0) / a.length).toFixed(1), p90: q(0.9), max: s[s.length - 1], min: s[0] }; };
const summary = { items: rows.length, docsReopened: stats(rows.map(r => r.docsReopened)), docsFlagged: stats(rows.map(r => r.docsFlagged)), filesReopened: stats(rows.map(r => r.filesReopened)) };
if (out) writeFileSync(out, JSON.stringify({ summary, rows }, null, 1));
console.log(JSON.stringify(summary));
