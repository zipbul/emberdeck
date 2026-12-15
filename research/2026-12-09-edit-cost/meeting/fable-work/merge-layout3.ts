#!/usr/bin/env bun
// usage: bun merge-layout3.ts <dir> <doc-list-json> [rounds-on-a]
// As merge-layout2.ts, with tracked part lists named by document version and removed when no record names them.
// Counts, after the merge, the follow-up reviews whose baseline list is gone (the changed document is then named
// without its parts). rounds-on-a: how many times A is edited and fully reviewed on branch a (default 1).
import { mkdirSync, writeFileSync, readFileSync, rmSync, existsSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
const [root, docsJson, roundsArg] = Bun.argv.slice(2);
const rounds = Number(roundsArg || 1);
const docs: string[] = JSON.parse(docsJson);
const git = (dir: string, args: string[]) => { const r = Bun.spawnSync(["git", "-c", "user.name=trial", "-c", "user.email=trial@example.invalid", "-c", "init.defaultBranch=main", ...args], { cwd: dir }); return { code: r.exitCode, out: new TextDecoder().decode(r.stdout) + new TextDecoder().decode(r.stderr) }; };
const put = (p: string, s: string) => { mkdirSync(dirname(p), { recursive: true }); writeFileSync(p, s); };
const fp = (d: string, v: number) => d + "@v" + v;
const others = (d: string) => docs.filter((x) => x !== d);
const stateOf = (ver: Record<string, number>, d: string) => Object.fromEntries(others(d).map((x) => [x, fp(x, ver[x])]));
const J = (o: any) => JSON.stringify(o) + "\n";
const out: any = {};
for (const layout of ["one", "two", "twoB"]) {
  const dir = join(root, layout); rmSync(dir, { recursive: true, force: true }); mkdirSync(dir, { recursive: true });
  const rec = (d: string) => join(dir, "docs/.emberdeck/record", d + ".json");
  const fol = (d: string) => join(dir, "docs/.emberdeck/follow", d + ".json");
  const listDir = join(dir, "docs/.emberdeck/part");
  const list = (f: string) => join(listDir, f.replace(/\//g, "__") + ".json");
  const doc = (d: string) => join(dir, "docs", d);
  const putDoc = (d: string, v: number, by: string, at: string) => put(doc(d), "---\nstatus: stable\nverified:\n  by: " + by + "\n  at: " + at + "\n---\nbody " + fp(d, v) + "\n");
  const named = () => { const s = new Set<string>(); for (const d of docs) for (const p of [rec(d), fol(d)]) if (existsSync(p)) { const r = JSON.parse(readFileSync(p, "utf8")); s.add(r.own); for (const v of Object.values(r.closure || {})) s.add(v as string); } return s; };
  const gc = () => { const s = named(); for (const n of readdirSync(listDir)) { const f = n.replace(/\.json$/, "").replace(/__/g, "/"); if (!s.has(f)) rmSync(join(listDir, n)); } };
  const ver0 = Object.fromEntries(docs.map((d) => [d, 0]));
  for (const d of docs) {
    putDoc(d, 0, "agent/base", "T0"); put(list(fp(d, 0)), J({ parts: fp(d, 0) }));
    if (layout === "twoB") put(rec(d), J({ path: d, own: fp(d, 0), closure: stateOf(ver0, d), by: "agent/base", at: "T0" }));
    if (layout === "one") put(rec(d), J({ path: d, own: fp(d, 0), own_by: "agent/base", own_at: "T0", closure: stateOf(ver0, d), by: "agent/base", at: "T0" }));
    if (layout === "two") { put(rec(d), J({ path: d, own: fp(d, 0), by: "agent/base", at: "T0" })); put(fol(d), J({ path: d, own: fp(d, 0), closure: stateOf(ver0, d), by: "agent/base", at: "T0" })); }
  }
  git(dir, ["init", "-q"]); git(dir, ["add", "-A"]); git(dir, ["commit", "-q", "-m", "base"]);
  const editOn = (branch: string, X: string, by: string, n: number) => {
    git(dir, ["checkout", "-q", "-b", branch, "main"]);
    for (let k = 1; k <= n; k++) {
      const ver = { ...ver0, [X]: k }; const at = "T" + branch + k;
      put(list(fp(X, k)), J({ parts: fp(X, k) }));
      for (const d of docs) {
        const whole = d === X; const own = fp(d, ver[d]); const closure = stateOf(ver, d);
        if (layout === "one") { if (whole) putDoc(d, k, by, at); const prev = JSON.parse(readFileSync(rec(d), "utf8")); put(rec(d), J({ path: d, own, own_by: whole ? by : prev.own_by, own_at: whole ? at : prev.own_at, closure, by, at })); }
        if (layout === "two") { if (whole) { putDoc(d, k, by, at); put(rec(d), J({ path: d, own, by, at })); } put(fol(d), J({ path: d, own, closure, by, at })); }
        if (layout === "twoB") { if (whole) { putDoc(d, k, by, at); put(rec(d), J({ path: d, own, closure, by, at })); } else put(fol(d), J({ path: d, own, closure, by, at })); }
      }
      gc(); git(dir, ["add", "-A"]); git(dir, ["commit", "-q", "-m", branch + k]);
    }
  };
  const DA = docs[3], DB = docs[9];
  editOn("a", DA, "agent/a", rounds); editOn("b", DB, "agent/b", 1);
  git(dir, ["checkout", "-q", "a"]);
  const m = git(dir, ["merge", "b", "-m", "merge"]);
  const st = git(dir, ["status", "--porcelain"]).out.trim().split("\n").filter(Boolean);
  const conflicted = st.filter((l) => /^(UU|AA|DU|UD|AU|UA|DD) /.test(l)).map((l) => l.slice(3));
  const cur: Record<string, string> = Object.fromEntries(docs.map((d) => [d, fp(d, d === DA ? rounds : d === DB ? 1 : 0)]));
  const stage = (f: string, n: number) => { const r = git(dir, ["show", ":" + n + ":" + f]); return r.code === 0 ? r.out : null; };
  const evalSide = (side: "ours" | "theirs" | "match") => {
    for (const f of conflicted) {
      let pick = side === "theirs" ? 3 : 2;
      if (side === "match") { const d = f.replace(/^docs\/\.emberdeck\/(record|follow)\//, "").replace(/\.json$/, ""); const o = stage(f, 2), t = stage(f, 3); const oOk = o && JSON.parse(o).own === cur[d], tOk = t && JSON.parse(t).own === cur[d]; pick = oOk ? 2 : tOk ? 3 : 2; }
      const body = stage(f, pick); if (body !== null) writeFileSync(join(dir, f), body);
    }
    let whole = 0, follow = 0, noPartsFor = 0, withParts = 0; const missing = new Set<string>();
    for (const d of docs) {
      const r = JSON.parse(readFileSync(rec(d), "utf8")); const f = existsSync(fol(d)) ? JSON.parse(readFileSync(fol(d), "utf8")) : null;
      if (r.own !== cur[d]) { whole++; continue; }
      let base: Record<string, string> | null;
      if (layout === "one") base = r.closure; else if (layout === "two") base = f && f.own === cur[d] ? f.closure : null; else base = f && f.own === cur[d] ? f.closure : r.closure;
      if (base === null) { follow++; noPartsFor++; continue; }
      const changed = others(d).filter((x) => base![x] !== cur[x]);
      if (changed.length === 0) continue;
      follow++;
      const gone = changed.filter((x) => !existsSync(list(base![x])));
      if (gone.length > 0) { noPartsFor++; gone.forEach((x) => missing.add(base![x])); } else withParts++;
    }
    for (const f of conflicted) git(dir, ["checkout", "-m", "--", f]);
    return { wholeNeeded: whole, followNeeded: follow, followWithPartsNamed: withParts, followWithoutParts: noPartsFor, baselineListsGone: [...missing] };
  };
  const listsAfterMerge = readdirSync(listDir).length;
  out[layout] = { conflicted: conflicted.length, conflictedLists: conflicted.filter((f) => f.includes("/part/")).length, listsAfterMerge, ours: evalSide("ours"), theirs: evalSide("theirs"), match: evalSide("match") };
}
console.log(JSON.stringify(out));
