// codelayer.ts: for each one-word edit, the code links and bytes of the files 0.5.1 re-opens and of the files that declare the changed item.
// usage: bun codelayer.ts <today.json> <codelinks.json>
import { readFileSync } from "node:fs";
type Link = { id: string; decl: number; lines: number[] };
const [todayPath, linksPath] = Bun.argv.slice(2);
const today: { id: string; files: string[] }[] = JSON.parse(readFileSync(todayPath, "utf8"));
const { codeLinks, fileSizes }: { codeLinks: Record<string, Link[]>; fileSizes: Record<string, number> } = JSON.parse(readFileSync(linksPath, "utf8"));
const linksOf = (f: string) => { const l = codeLinks[f]; if (!l) throw new Error("no code links for " + f); return l; };
const size = (f: string) => { const n = fileSizes[f]; if (n === undefined) throw new Error("no size for " + f); return n; };
const rows = today.map((r) => {
  const own = Object.entries(codeLinks).flatMap(([f, ls]) => ls.filter((l) => l.id === r.id).map(() => f));
  const declaring = [...new Set(own)];
  return {
    id: r.id,
    a_linksInReopened: r.files.reduce((s, f) => s + linksOf(f).length, 0),
    b_declsInReopened: r.files.reduce((s, f) => s + linksOf(f).reduce((t, l) => t + l.decl, 0), 0),
    c_ownLinks: own.length,
    d_declaringFiles: declaring.length,
    e_reopenedBytes: r.files.reduce((s, f) => s + size(f), 0),
    f_declaringBytes: declaring.reduce((s, f) => s + size(f), 0),
  };
});
const stats = (a: number[]) => { const s = [...a].sort((x, y) => x - y); const q = (p: number) => s[Math.floor(p * s.length)]; return { median: q(0.5), mean: +(a.reduce((x, y) => x + y, 0) / a.length).toFixed(2), p90: q(0.9), max: s[s.length - 1], min: s[0] }; };
const cols = ["a_linksInReopened", "b_declsInReopened", "c_ownLinks", "d_declaringFiles", "e_reopenedBytes", "f_declaringBytes"] as const;
console.log(JSON.stringify({ rows: rows.length, ...Object.fromEntries(cols.map((c) => [c, stats(rows.map((r) => r[c]))])), rowsWithNoOwnLinks: rows.filter((r) => r.c_ownLinks === 0).length }, null, 1));
