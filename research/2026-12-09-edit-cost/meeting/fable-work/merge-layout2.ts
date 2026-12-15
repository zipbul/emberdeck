#!/usr/bin/env bun
// usage: bun merge-layout2.ts <dir> <doc-list-json>
// Two branches from one base, one edited document each (A on branch a, B on branch b), every review recorded on its
// branch, then b merged into a. For each record layout: the conflicted files, and for each way of resolving them the
// state of every document: whole review needed, follow-up needed and which changed documents it can be told.
// Layouts:
//  today  one record per document (own + closure), fields follow the record
//  one    one record file, two events (own event; closure event), fields follow the own event        (Carbon r2)
//  two    record (own only) + surroundings record (own + closure), a whole review writes both         (Fable r2)
//  twoB   record as today (own + the closure the whole review saw) + follow-up record written only by
//         a follow-up review (own it was made for + closure); a whole review leaves it alone          (Fable r3)
import { mkdirSync, writeFileSync, readFileSync, rmSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";
const [root, docsJson] = Bun.argv.slice(2);
const docs: string[] = JSON.parse(docsJson);
const git = (dir: string, args: string[]) => { const r = Bun.spawnSync(["git", "-c", "user.name=trial", "-c", "user.email=trial@example.invalid", "-c", "init.defaultBranch=main", ...args], { cwd: dir }); return { code: r.exitCode, out: new TextDecoder().decode(r.stdout) + new TextDecoder().decode(r.stderr) }; };
const put = (p: string, s: string) => { mkdirSync(dirname(p), { recursive: true }); writeFileSync(p, s); };
const fp = (d: string, v: number) => d + "@v" + v;
const others = (d: string) => docs.filter((x) => x !== d);
const stateOf = (ver: Record<string, number>, d: string) => Object.fromEntries(others(d).map((x) => [x, fp(x, ver[x])]));
const J = (o: any) => JSON.stringify(o) + "\n";
const out: any = {};
for (const layout of ["today", "one", "two", "twoB"]) {
  const dir = join(root, layout); rmSync(dir, { recursive: true, force: true }); mkdirSync(dir, { recursive: true });
  const rec = (d: string) => join(dir, "docs/.emberdeck/record", d + ".json");
  const fol = (d: string) => join(dir, "docs/.emberdeck/follow", d + ".json");
  const doc = (d: string) => join(dir, "docs", d);
  const putDoc = (d: string, v: number, by: string, at: string) => put(doc(d), "---\nstatus: stable\nverified:\n  by: " + by + "\n  at: " + at + "\n---\nbody " + fp(d, v) + "\n");
  const ver0 = Object.fromEntries(docs.map((d) => [d, 0]));
  // base: every document whole-reviewed at T0
  for (const d of docs) {
    putDoc(d, 0, "agent/base", "T0");
    if (layout === "today" || layout === "twoB") put(rec(d), J({ path: d, own: fp(d, 0), closure: stateOf(ver0, d), by: "agent/base", at: "T0" }));
    if (layout === "one") put(rec(d), J({ path: d, own: fp(d, 0), own_by: "agent/base", own_at: "T0", closure: stateOf(ver0, d), by: "agent/base", at: "T0" }));
    if (layout === "two") { put(rec(d), J({ path: d, own: fp(d, 0), by: "agent/base", at: "T0" })); put(fol(d), J({ path: d, own: fp(d, 0), closure: stateOf(ver0, d), by: "agent/base", at: "T0" })); }
  }
  git(dir, ["init", "-q"]); git(dir, ["add", "-A"]); git(dir, ["commit", "-q", "-m", "base"]);
  const editOn = (branch: string, X: string, by: string, at: string) => {
    git(dir, ["checkout", "-q", "-b", branch, "main"]);
    const ver = { ...ver0, [X]: 1 };
    for (const d of docs) {
      const whole = d === X; const own = fp(d, ver[d]); const closure = stateOf(ver, d);
      if (layout === "today") { putDoc(d, ver[d], by, at); put(rec(d), J({ path: d, own, closure, by, at })); }
      if (layout === "one") { if (whole) putDoc(d, 1, by, at); put(rec(d), J({ path: d, own, own_by: whole ? by : "agent/base", own_at: whole ? at : "T0", closure, by, at })); }
      if (layout === "two") { if (whole) { putDoc(d, 1, by, at); put(rec(d), J({ path: d, own, by, at })); } put(fol(d), J({ path: d, own, closure, by, at })); }
      if (layout === "twoB") { if (whole) { putDoc(d, 1, by, at); put(rec(d), J({ path: d, own, closure, by, at })); } else put(fol(d), J({ path: d, own, closure, by, at })); }
    }
    git(dir, ["add", "-A"]); git(dir, ["commit", "-q", "-m", branch]);
  };
  const DA = docs[3], DB = docs[9];
  editOn("a", DA, "agent/a", "TA"); editOn("b", DB, "agent/b", "TB");
  git(dir, ["checkout", "-q", "a"]);
  const m = git(dir, ["merge", "b", "-m", "merge"]);
  const st = git(dir, ["status", "--porcelain"]).out.trim().split("\n").filter(Boolean);
  const conflicted = st.filter((l) => /^(UU|AA|DU|UD|AU|UA|DD) /.test(l)).map((l) => l.slice(3));
  const cur: Record<string, string> = Object.fromEntries(docs.map((d) => [d, fp(d, d === DA || d === DB ? 1 : 0)]));
  const read = (p: string) => (existsSync(p) ? readFileSync(p, "utf8") : null);
  const stage = (f: string, n: number) => { const r = git(dir, ["show", ":" + n + ":" + f]); return r.code === 0 ? r.out : null; };
  const evalSide = (side: "ours" | "theirs" | "match") => {
    for (const f of conflicted) {
      let pick = side === "theirs" ? 3 : 2;
      if (side === "match" && f.endsWith(".json")) {
        // the mechanical rule: take the side whose "own" equals the merged document; where both do, ours
        const d = f.replace(/^docs\/\.emberdeck\/(record|follow)\//, "").replace(/\.json$/, "");
        const o = stage(f, 2), t = stage(f, 3);
        const oOk = o && JSON.parse(o).own === cur[d], tOk = t && JSON.parse(t).own === cur[d];
        pick = oOk ? 2 : tOk ? 3 : 2;
      }
      const body = stage(f, pick);
      if (f.endsWith(".md")) {
        // a conflicted document: the merged body, with the managed fields of the chosen side
        const d = f.replace(/^docs\//, ""); const by = ((body || "").match(/  by: (\S+)/) || [])[1], at = ((body || "").match(/  at: (\S+)/) || [])[1];
        writeFileSync(join(dir, f), "---\nstatus: stable\nverified:\n  by: " + by + "\n  at: " + at + "\n---\nbody " + cur[d] + "\n");
      } else if (body !== null) writeFileSync(join(dir, f), body);
    }
    const res = { confirmed: 0, whole: [] as string[], lostEvents: [] as string[], follow: 0, noBaseline: [] as string[], toldOne: 0, toldTwo: 0, toldA: [] as string[], toldB: [] as string[] };
    for (const d of docs) {
      const t = readFileSync(doc(d), "utf8"); const body = (t.match(/body (\S+)/) || [])[1]; const fby = (t.match(/  by: (\S+)/) || [])[1], fat = (t.match(/  at: (\S+)/) || [])[1];
      if (body !== cur[d]) throw new Error("document " + d + " is not the merged content: " + body);
      const r = JSON.parse(read(rec(d))!); const f = read(fol(d)) ? JSON.parse(read(fol(d))!) : null;
      const diff = (c: Record<string, string>) => others(d).filter((x) => c[x] !== cur[x]);
      if (layout === "today") { if (r.own === cur[d] && diff(r.closure).length === 0 && fby === r.by && fat === r.at) res.confirmed++; else res.whole.push(d); continue; }
      const ownBy = layout === "one" ? r.own_by : r.by, ownAt = layout === "one" ? r.own_at : r.at;
      const ownOk = r.own === cur[d] && fby === ownBy && fat === ownAt;
      if (!ownOk) { res.whole.push(d); if (cur[d].endsWith("@v1")) res.lostEvents.push(d); continue; }
      res.confirmed++;
      let named: string[] | null;
      if (layout === "one") named = diff(r.closure);
      else if (layout === "two") named = f && f.own === cur[d] ? diff(f.closure) : null;
      else named = f && f.own === cur[d] ? diff(f.closure) : diff(r.closure);
      if (named === null) { res.follow++; res.noBaseline.push(d); continue; }
      if (named.length > 0) { res.follow++; if (named.length === 1) res.toldOne++; else res.toldTwo++; if (named.includes(DA)) res.toldA.push(d); if (named.includes(DB)) res.toldB.push(d); }
    }
    // put the conflict state back
    for (const f of conflicted) git(dir, ["checkout", "-m", "--", f]);
    return { confirmed: res.confirmed, wholeNeeded: res.whole, wholeReviewEventLost: res.lostEvents, followNeeded: res.follow, noBaseline: res.noBaseline, toldOneChange: res.toldOne, toldBothChanges: res.toldTwo, nToldA: res.toldA.length, nToldB: res.toldB.length };
  };
  const kinds = { documents: conflicted.filter((f) => f.endsWith(".md")).length, record: conflicted.filter((f) => f.includes("/record/")).length, follow: conflicted.filter((f) => f.includes("/follow/")).length };
  out[layout] = { A: DA, B: DB, mergeExit: m.code, conflicted: conflicted.length, kinds, ours: evalSide("ours"), theirs: evalSide("theirs"), match: evalSide("match") };
}
console.log(JSON.stringify(out, null, 1));
