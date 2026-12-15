// today.ts: what emberdeck 0.5.1 demands after one word is inserted at the start of each Statement, alone.
// usage: bun today.ts <repo> <out.json>   (edits and restores each document of the given copy)
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { walk } from "./parts.ts";
const [repo, out] = Bun.argv.slice(2);
const rows: any[] = [];
for (const doc of walk(repo)) {
  const path = join(repo, doc); const orig = readFileSync(path, "utf8"); const lines = orig.split("\n");
  for (let i = 0; i < lines.length; i++) {
    const m = lines[i].match(/^- ID: ([0-9a-f-]{36})$/); if (!m) continue;
    let k = i + 1; while (k < lines.length && !lines[k].startsWith("- Statement: ") && !lines[k].startsWith("## ")) k++;
    if (k >= lines.length || !lines[k].startsWith("- Statement: ")) continue;
    const edited = [...lines]; edited[k] = edited[k].replace("- Statement: ", "- Statement: Indeed ");
    writeFileSync(path, edited.join("\n"));
    try {
      const r = Bun.spawnSync(["emberdeck", "status", "--bundle", "docs"], { cwd: repo });
      const c = Bun.spawnSync(["emberdeck", "check", "--bundle", "docs"], { cwd: repo });
      const ls = new TextDecoder().decode(r.stdout).trim().split("\n").map((l) => JSON.parse(l));
      const docs = ls.filter((l) => l.path && "confirmed" in l);
      rows.push({ doc, id: m[1], notConfirmed: docs.filter((d) => !d.confirmed).length, notBuildable: docs.filter((d) => !d.buildable).length,
        flaggedDocs: docs.filter((d) => d.flagged).map((d) => d.path), files: ls.filter((l) => l.path && l.reviewed === false).map((l) => l.path),
        checkFindings: new TextDecoder().decode(c.stdout).trim().split("\n").filter(Boolean).length });
    } finally { writeFileSync(path, orig); }
  }
}
writeFileSync(out, JSON.stringify(rows));
console.log(rows.length);
