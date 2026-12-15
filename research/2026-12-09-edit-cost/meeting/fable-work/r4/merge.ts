// merge.ts: two branches, one edit each, merged: what the round 4 store asks for after the merge, and whether git conflicts.
// usage: bun merge.ts <repo> <codelinks.json> <scratch dir>
import { readFileSync, writeFileSync, mkdirSync, rmSync } from "node:fs";
import { join, dirname } from "node:path";
import { readBundle, hash } from "./parts.ts";
import { state } from "./model.ts";
const [repo, , scratch] = Bun.argv.slice(2);
const main = readBundle(repo);
const edit = (t: Record<string, string>, id: string, word: string) => { const s = state(t); const p = s.item.get([...s.item.keys()].find((k) => k.startsWith(id))!)!; return { ...t, [p.doc]: t[p.doc].replace(p.statement!, p.statement!.replace("- Statement: ", "- Statement: " + word + " ")) }; };
const pairsOf = (s: ReturnType<typeof state>, centres: string[]) => { const o = new Set<string>(); for (const c of centres) { const p = s.byKey.get(c)!; for (const q of s.sem) if (q.key !== p.key) o.add([p.key + "=" + p.norm, q.key + "=" + q.norm].sort().join("||")); } return o; };
const allPairs = (s: ReturnType<typeof state>) => pairsOf(s, s.sem.map((p) => p.key));
const run = (name: string, A: string, B: string) => {
  const base = state(main); const ta = edit(main, A, "Indeed"), tb = edit(main, B, "Indeed"); const tm = edit(ta, B, "Indeed");
  const sa = state(ta), sb = state(tb), sm = state(tm);
  const store = new Set(base.keys.keys()); const covered = allPairs(base);
  const changedIn = (s: ReturnType<typeof state>) => s.sem.filter((p) => base.norms.get(p.key) !== p.norm).map((p) => p.key);
  const na = [...sa.keys.keys()].filter((k) => !store.has(k)), nb = [...sb.keys.keys()].filter((k) => !store.has(k));
  const storeM = new Set([...store, ...na, ...nb]); const coveredM = new Set([...covered, ...pairsOf(sa, changedIn(sa)), ...pairsOf(sb, changedIn(sb))]);
  const nm = [...sm.keys.entries()].filter(([k]) => !storeM.has(k)); const pm = [...allPairs(sm)].filter((k) => !coveredM.has(k));
  const kinds = (ks: string[]) => ks.reduce((a: any, k) => ((a[k[0]] = (a[k[0]] || 0) + 1), a), {});
  // git: documents without managed lines, one file per judgment, named by its key
  const dir = join(scratch, name); rmSync(dir, { recursive: true, force: true }); mkdirSync(dir, { recursive: true });
  const sh = (...c: string[]) => { const r = Bun.spawnSync(c, { cwd: dir }); return new TextDecoder().decode(r.stdout) + new TextDecoder().decode(r.stderr); };
  const strip = (t: string) => t.split("\n").filter((l) => !/^(status: \S+|verified:|  by: \S.*|  at: \S.*)$/.test(l)).join("\n");
  const put = (t: Record<string, string>, keys: string[]) => { for (const [d, x] of Object.entries(t)) { mkdirSync(dirname(join(dir, d)), { recursive: true }); writeFileSync(join(dir, d), strip(x)); } for (const k of keys) { const f = join(dir, "docs/.emberdeck/judgments", hash(k).slice(0, 2), hash(k + "full") + hash(k) + ".json"); mkdirSync(dirname(f), { recursive: true }); writeFileSync(f, JSON.stringify({ kind: k[0], verdict: "holds", by: "x/y" }) + "\n"); } };
  sh("git", "init", "-q", "-b", "main"); sh("git", "config", "user.email", "a@b"); sh("git", "config", "user.name", "t");
  put(main, [...store]); sh("git", "add", "-A"); sh("git", "commit", "-qm", "base");
  sh("git", "checkout", "-qb", "a"); put(ta, na); sh("git", "add", "-A"); sh("git", "commit", "-qm", "a");
  sh("git", "checkout", "-q", "main"); sh("git", "checkout", "-qb", "b"); put(tb, nb); sh("git", "add", "-A"); sh("git", "commit", "-qm", "b");
  sh("git", "checkout", "-q", "a"); const mo = sh("git", "merge", "--no-edit", "b"); const conflicts = sh("git", "diff", "--name-only", "--diff-filter=U").trim().split("\n").filter(Boolean);
  return { name, A, B, branchA: { judgments: kinds(na), pairs: sa.sem.length - 1 }, branchB: { judgments: kinds(nb), pairs: sb.sem.length - 1 },
    afterMerge: { judgments: kinds(nm.map(([k]) => k)), subjects: nm.map(([, v]) => v.kind + " " + v.subject.replace("docs/", "")), bytes: nm.reduce((a, [, v]) => a + v.bytes, 0), pairs: pm.length, pairList: pm.map((k) => k.split("||").map((x) => x.split("=")[0].replace("docs/", "")).join("  +  ")) },
    git: { conflictedFiles: conflicts.length, merge: mo.trim().split("\n").slice(-1)[0] } };
};
// A and B are both referenced by bf185aa7 "Record a code review" (three documents)
console.log(JSON.stringify(run("linked", "cef27c49", "552a6ebb"), null, 1));
// A and B that no third part references together: de1a6a06 "First agents" and dd46ac72 "Fail on an unreadable scan"
console.log(JSON.stringify(run("unlinked", "de1a6a06", "dd46ac72"), null, 1));
