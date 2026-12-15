#!/usr/bin/env bun
// usage: bun seedrun.ts <base repo copy> <emberdeck binary> <seeds.json> <tmp dir> <patch dir>
// For each seed: copies the base, applies the exact edits, writes <patch dir>/<id>.patch, and reports what the
// binary says about the copy (findings by check, documents not confirmed, flagged, flags, files not reviewed) and
// the parts that changed (partdiff.ts). The base copy is not touched.
import { cpSync, rmSync, readFileSync, writeFileSync, mkdirSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { diffDoc } from "./partdiff.ts";
const [base, bin, specPath, tmp, patchDir] = Bun.argv.slice(2);
const seeds = JSON.parse(readFileSync(specPath, "utf8"));
mkdirSync(tmp, { recursive: true }); mkdirSync(patchDir, { recursive: true });
const sh = (cwd: string, argv: string[]) => { const r = Bun.spawnSync(argv, { cwd }); return { code: r.exitCode, out: new TextDecoder().decode(r.stdout), err: new TextDecoder().decode(r.stderr) }; };
const docsOf = (root: string) => { const out: string[] = []; const walk = (d: string) => { for (const n of readdirSync(join(root, d))) { if (n.startsWith(".")) continue; const p = join(d, n); if (statSync(join(root, p)).isDirectory()) walk(p); else if (n.endsWith(".md") && n !== "index.md" && n !== "log.md") out.push(p); } }; walk("docs"); return out.sort(); };
for (const s of seeds) {
  const dir = join(tmp, s.id); rmSync(dir, { recursive: true, force: true });
  cpSync(base, dir, { recursive: true });
  const touched = new Set<string>();
  for (const e of s.edits) { const p = join(dir, e.file); const t = readFileSync(p, "utf8"); if (t.split(e.old).length !== 2) throw new Error(s.id + ": edit does not apply exactly once in " + e.file); writeFileSync(p, t.replace(e.old, () => e.new)); touched.add(e.file); }
  let patch = "";
  for (const f of [...touched].sort()) { const r = sh(tmp, ["diff", "-u", "--label", "a/" + f, "--label", "b/" + f, join(base, f), join(dir, f)]); patch += r.out; }
  writeFileSync(join(patchDir, s.id + ".patch"), patch);
  const check = sh(dir, [bin, "check", "--bundle", "docs"]);
  const byCheck: Record<string, number> = {};
  for (const l of check.out.split("\n").filter(Boolean)) { try { const j = JSON.parse(l); byCheck[j.check] = (byCheck[j.check] || 0) + 1; } catch { byCheck["(unparsed)"] = (byCheck["(unparsed)"] || 0) + 1; } }
  const st = sh(dir, [bin, "status", "--bundle", "docs"]);
  const lines = st.out.split("\n").filter(Boolean).map((l) => JSON.parse(l));
  const docLines = lines.filter((l) => "confirmed" in l); const fileLines = lines.filter((l) => "reviewed" in l && !("documents" in l));
  const docs = docsOf(dir); let flags = 0; const flaggedDocs: string[] = []; const a2: Record<string, number> = {};
  for (const d of docs) { const r = sh(dir, [bin, "status", d, "--bundle", "docs"]); const j = JSON.parse(r.out.split("\n")[0]); const n = (j.flags || []).length; flags += n; if (n) flaggedDocs.push(d.replace(/^docs\//, "") + " " + n); for (const f of j.failed || []) if (f.condition === "A2") a2[f.message] = (a2[f.message] || 0) + 1; }
  const parts: any[] = [];
  for (const f of [...touched].filter((f) => f.startsWith("docs/"))) { const x = diffDoc(readFileSync(join(base, f), "utf8"), readFileSync(join(dir, f), "utf8")); parts.push({ path: f.replace(/^docs\//, ""), ...x }); }
  console.log(JSON.stringify({ id: s.id, patchLines: patch.split("\n").length, checkExit: check.code, byCheck, summary: lines[0], notConfirmed: docLines.filter((l) => !l.confirmed).length, listedDocs: docLines.length, filesListed: fileLines.length, flags, flaggedDocs, a2, parts }));
  rmSync(dir, { recursive: true, force: true });
}
