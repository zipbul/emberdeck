// census.ts: round 5 census figures a1-a5 over the bundle of REPO and its history.  usage: bun census.ts
import { readFileSync, writeFileSync, readdirSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { readBundle, bundleParts, partsOf, normalise, type Part } from "/home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/fable-work/r4/parts.ts";

const REPO = "/home/revil/.claude/jobs/7fbd229b/tmp/r4-fable", R4 = "/home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/fable-work/r4", R5 = "/home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/fable-work/r5";
const P = bundleParts(readBundle(REPO));
const id8 = (s: string) => s.slice(0, 8);
const W = "[\\p{L}\\p{N}_]";
const UUIDRE = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;
const BT = "`";
const CODE = new RegExp("(" + BT + "+)([\\s\\S]*?[^" + BT + "])\\1(?!" + BT + ")", "g");
const ITEM = ["rule", "decision", "requirement"];
const reqs = P.filter((p) => p.kind === "requirement");
const sameSet = (a: string[], b: string[]) => a.length === b.length && a.every((x) => b.includes(x));
const inc = (o: Record<string, number>, k: string, n = 1) => { o[k] = (o[k] ?? 0) + n; };
const sortCount = (o: Record<string, number>) => Object.fromEntries(Object.entries(o).sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0])));

function codeSpans(s: string): string[] {
  const out: string[] = [];
  for (const m of s.matchAll(CODE)) { let c = m[2].replace(/\r?\n/g, " "); if (c.length > 1 && c.startsWith(" ") && c.endsWith(" ") && c.trim()) c = c.slice(1, -1); out.push(c); }
  return out;
}
const CMD = new RegExp("^emberdeck ([a-z]+)(?![\\p{L}\\p{N}_-])", "u");
const commandsOf = (st: string) => [...new Set(codeSpans(st).map((c) => c.match(CMD)).filter(Boolean).map((m) => m![1]))].sort();
const exitsOf = (st: string, flags = "gu") => [...new Set([...st.matchAll(new RegExp("(?<!" + W + ")(?:exit|exits|exited|exiting)\\s+(?:(?:with|status|code)\\s+)?(\\d+)(?!" + W + ")", flags))].map((m) => m[1]))].sort();
const stmtItems = (st: string) => { const o = new Set<string>(); for (const mm of st.matchAll(/\]\(([^)\s]+)\)/g)) { const t = mm[1]; if (/^[a-z]+:\/\//.test(t)) continue; const h = t.indexOf("#"); if (h >= 0 && UUIDRE.test(t.slice(h + 1))) o.add(t.slice(h + 1)); } return [...o]; };

function a1() {
  const R = reqs.map((r) => ({ r, cmd: commandsOf(r.statement!), ex: exitsOf(r.statement!), exCI: exitsOf(r.statement!, "giu"), refs: stmtItems(r.statement!) }));
  const commands: Record<string, number> = {};
  for (const x of R) for (const c of x.cmd) inc(commands, c);
  const form = (f: string) => new RegExp("(?<!" + W + ")(?:exit|exits|exited|exiting)(?!" + W + ")", f);
  const noDigit = R.filter((x) => x.ex.length === 0 && form("u").test(x.r.statement!));
  const classify = (A: any, B: any, ek: "ex" | "exCI") => {
    if (!A.cmd.length || !B.cmd.length) return { cls: "iii" } as any;
    const shared = A.cmd.filter((c: string) => B.cmd.includes(c));
    if (!shared.length) return { cls: "i" } as any;
    const ab = A.refs.includes(B.r.name), ba = B.refs.includes(A.r.name);
    return { cls: "ii", shared, exitSetsDiffer: A[ek].length > 0 && B[ek].length > 0 && !sameSet(A[ek], B[ek]), reference: ab && ba ? "bothDirections" : ab || ba ? "oneDirection" : "noReference" };
  };
  const run = (ek: "ex" | "exCI") => {
    const pairs = { total: 0, i_bothNameCommandsShareNone: 0, ii_shareAtLeastOne: 0, iii_atLeastOneNamesNoCommand: 0 };
    const differ: Record<string, number> = { total: 0, noReference: 0, oneDirection: 0, bothDirections: 0 };
    const per: Record<string, Record<string, number>> = {}; const confirmNoRef: string[] = [];
    for (let i = 0; i < R.length; i++) for (let j = i + 1; j < R.length; j++) {
      const A = R[i], B = R[j], k = classify(A, B, ek); pairs.total++;
      if (k.cls === "iii") { pairs.iii_atLeastOneNamesNoCommand++; continue; }
      if (k.cls === "i") { pairs.i_bothNameCommandsShareNone++; continue; }
      pairs.ii_shareAtLeastOne++;
      for (const c of k.shared) { per[c] ??= { pairsSharing: 0, exitSetsDiffer: 0, noReference: 0, oneDirection: 0, bothDirections: 0 }; per[c].pairsSharing++; }
      if (!k.exitSetsDiffer) continue;
      differ.total++; differ[k.reference]++;
      for (const c of k.shared) { per[c].exitSetsDiffer++; per[c][k.reference]++; }
      if (k.shared.includes("confirm") && k.reference === "noReference") confirmNoRef.push(id8(A.r.name) + " " + A.r.title + " {" + A[ek].join(",") + "} / " + id8(B.r.name) + " " + B.r.title + " {" + B[ek].join(",") + "}");
    }
    return { pairs, differ, per: Object.fromEntries(Object.entries(per).sort((a, b) => b[1].pairsSharing - a[1].pairsSharing || a[0].localeCompare(b[0]))), confirmNoRef };
  };
  const main = run("ex"), ci = run("exCI");
  const find = (p: string) => R.find((x) => x.r.name.startsWith(p))!;
  const askedPairs = [["23831160", "cef27c49"], ["23831160", "dd46ac72"], ["105b6ba6", "552a6ebb"], ["105b6ba6", "bf70ea66"]].map(([a, b]) => {
    const A = find(a), B = find(b), k = classify(A, B, "ex");
    return { pair: a + " " + b, class: k.cls, a: { title: A.r.title, commands: A.cmd, exits: A.ex }, b: { title: B.r.title, commands: B.cmd, exits: B.ex },
      ...(k.cls === "ii" ? { shared: k.shared, exitSetsDiffer: k.exitSetsDiffer, reference: k.reference } : {}) };
  });
  return {
    requirements: R.length,
    requirementsNamingCommand: sortCount(commands),
    withCommand: R.filter((x) => x.cmd.length).length, withExitDigit: R.filter((x) => x.ex.length).length, withBoth: R.filter((x) => x.cmd.length && x.ex.length).length,
    exitWordNoDigit: { count: noDigit.length, statements: noDigit.map((x) => id8(x.r.name) + " " + x.r.title) },
    pairs: main.pairs,
    ii_bothHaveExitDigitsSetsDiffer: main.differ,
    perSharedCommand: main.per,
    confirmExitSetsDifferNoReference: main.confirmNoRef,
    askedPairs,
    method: {
      exitMatch: "case-sensitive lower-case exit|exits|exited|exiting, then optional one of with|status|code, then digits; whole words",
      exitWordNoDigitVariants: { exactWordExit: R.filter((x) => x.ex.length === 0 && new RegExp("(?<!" + W + ")exit(?!" + W + ")", "u").test(x.r.statement!)).length, anyFormCaseInsensitive: R.filter((x) => x.ex.length === 0 && form("iu").test(x.r.statement!)).length },
      caseInsensitiveVariant: { exitSetsChange: R.filter((x) => !sameSet(x.ex, x.exCI)).map((x) => id8(x.r.name) + " {" + x.ex.join(",") + "} -> {" + x.exCI.join(",") + "}"), ii_bothHaveExitDigitsSetsDiffer: ci.differ, confirm: ci.per.confirm },
    },
  };
}

function a2() {
  const re = new RegExp("(?<!" + W + ")(MUST\\s+NOT|SHALL\\s+NOT|SHOULD\\s+NOT|MUST|SHALL|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL)(?!" + W + ")", "gu");
  const hist: Record<string, number> = { "0": 0, "1": 0, "2": 0, "3+": 0 };
  for (const r of reqs) { const n = [...r.statement!.matchAll(re)].length; inc(hist, n >= 3 ? "3+" : String(n)); }
  return { statements: reqs.length, keywordsPerStatement: hist };
}

const esc = (s: string) => s.replace(/[.*+?^$\{\}()|[\]\\]/g, "\\$&");
function termPairs(dropFootnoteRefs: boolean) {
  const terms = P.filter((p) => p.kind === "term");
  const obliged = P.filter((p) => ["rule", "decision", "requirement", "issue", "term"].includes(p.kind));
  const T = terms.map((t) => { const words = t.title!.split(/\s+/); return { t, label: t.title!, key: t.doc + "#" + t.title!.toLowerCase(), multi: words.length > 1,
    reLabel: new RegExp("(?<!" + W + ")" + words.map(esc).join("\\s+") + "(?:s|es)?(?!" + W + ")", "iu"),
    reHead: new RegExp("(?<!" + W + ")" + esc(words[words.length - 1]) + "(?:s|es)?(?!" + W + ")", "iu") }; });
  const counts = { pairs: 0, linked: 0, label: 0, head: 0, none: 0 };
  const perTerm: Record<string, Record<string, number>> = Object.fromEntries(T.map((x) => [x.label, { label: 0, head: 0 }]));
  const pl = new Set<string>(), ph = new Set<string>(), cls = new Map<string, string>();
  for (const p of obliged) {
    let s = p.text.replace(CODE, " ").replace(/\]\([^)]*\)/g, "]");
    if (dropFootnoteRefs) s = s.replace(/\[\^[^\]]+\]/g, " ");
    for (const x of T) {
      if (p.key === x.t.key) continue;
      counts.pairs++;
      const c = p.terms.includes(x.key) ? "linked" : x.reLabel.test(s) ? "label" : x.multi && x.reHead.test(s) ? "head" : "none";
      (counts as any)[c]++;
      if (c === "label") { pl.add(p.key); perTerm[x.label].label++; }
      if (c === "head") { ph.add(p.key); perTerm[x.label].head++; }
      cls.set(p.key + "|" + x.label, c);
    }
  }
  const top = (k: string) => { const all = Object.entries(perTerm).filter(([, v]) => v[k] > 0).sort((a, b) => b[1][k] - a[1][k] || a[0].localeCompare(b[0])); const tenth = all[9]?.[1][k];
    return { top10: all.slice(0, 10).map(([t, v]) => t + " " + v[k]), tiedWithTenthBeyond10: all.slice(10).filter(([, v]) => v[k] === tenth).map(([t, v]) => t + " " + v[k]) }; };
  const asked = (idp: string, label: string) => { const p = obliged.find((q) => q.name.startsWith(idp))!; return { part: idp + " " + p.kind + " " + p.title, term: label, class: cls.get(p.key + "|" + label) }; };
  return { terms: terms.length, obligedParts: obliged.length, ...counts, partsWithLabelPair: pl.size, partsWithHeadPair: ph.size, mostLabelPairs: top("label"), mostHeadPairs: top("head"),
    asked: [asked("1cffc6ad", "recommended settings"), asked("23831160", "token")] };
}
function a3() {
  const v = termPairs(true);
  return { ...termPairs(false), variantFootnoteReferencesAlsoRemoved: { linked: v.linked, label: v.label, head: v.head, none: v.none, partsWithLabelPair: v.partsWithLabelPair, partsWithHeadPair: v.partsWithHeadPair } };
}

function a4() {
  const byName = new Map<string, Part>(); for (const p of P) if (ITEM.includes(p.kind)) byName.set(p.name, p);
  const termByRef = new Map<string, Part>(); for (const t of P.filter((p) => p.kind === "term")) termByRef.set(t.doc + "#" + t.name, t);
  const byKey = new Map(P.map((p) => [p.key, p]));
  const names = new Map<string, string[]>();
  for (const p of P) { const o = new Set<string>(); for (const id of [...p.items, ...p.affects]) { const q = byName.get(id); if (q) o.add(q.key); } for (const t of p.terms) { const q = termByRef.get(t); if (q) o.add(q.key); } names.set(p.key, [...o]); }
  const rev = new Map<string, string[]>(); for (const [a, bs] of names) for (const b of bs) { if (!rev.has(b)) rev.set(b, []); rev.get(b)!.push(a); }
  const label = (p: Part) => (ITEM.includes(p.kind) ? id8(p.name) : p.kind + ":" + p.name);
  const OUT = join(R4, "data/scan-out"), PK = join(R4, "data/packets");
  const files = readdirSync(OUT).filter((f) => f.endsWith(".json")).sort().map((f) => { const m = f.match(/^S-(s3|repro|s1)-(?:(.+)-)?opus-(\d+)\.json$/)!; return { f, scan: m[1], judge: +m[3], data: JSON.parse(readFileSync(join(OUT, f), "utf8")) }; });
  const res: any = {};
  for (const scan of ["s3", "repro", "s1"]) {
    const map = JSON.parse(readFileSync(join(PK, "S-" + scan + ".map.json"), "utf8"));
    const X = byKey.get(map.changed[0])!;
    const dist = new Map<string, number>([[X.key, 0]]), next = new Map<string, string>(), q = [X.key];
    while (q.length) { const b = q.shift()!; for (const a of rev.get(b) ?? []) if (!dist.has(a)) { dist.set(a, dist.get(b)! + 1); next.set(a, b); q.push(a); } }
    const fs = files.filter((x) => x.scan === scan).sort((a, b) => a.judge - b.judge || a.f.localeCompare(b.f));
    const rel = new Map<string, string>(), relsAll = new Map<string, Set<string>>();
    for (const x of fs) for (const r of x.data.reports) { if (!rel.has(r.handle)) rel.set(r.handle, r.relation); if (!relsAll.has(r.handle)) relsAll.set(r.handle, new Set()); relsAll.get(r.handle)!.add(r.relation); }
    const counts: Record<string, number> = { direct: 0, chain: 0, unmarked: 0 }, byRelation: Record<string, Record<string, number>> = {};
    const direct: string[] = [], chain: string[] = [], missing: string[] = [];
    for (const h of [...rel.keys()].sort()) {
      const Q = map.map[h] ? byKey.get(map.map[h].key) : undefined;
      if (!Q) { missing.push(h); continue; }
      const c = Q.key === X.key ? "self" : names.get(Q.key)!.includes(X.key) || names.get(X.key)!.includes(Q.key) ? "direct" : dist.has(Q.key) ? "chain" : "unmarked";
      inc(counts, c); const r = rel.get(h)!; byRelation[r] ??= { direct: 0, chain: 0, unmarked: 0 }; inc(byRelation[r], c);
      if (c === "direct") direct.push(h + " " + label(Q) + " " + (Q.title ?? ""));
      if (c === "chain") { const path: string[] = []; let k = Q.key; while (k !== X.key) { k = next.get(k)!; path.push(label(byKey.get(k)!)); } chain.push(h + " " + label(Q) + " " + (Q.title ?? "") + " (via " + path.join(" > ") + ")"); }
    }
    res[scan] = { changed: label(X) + " " + X.title, judgeFiles: fs.length, reported: rel.size, notFoundInRepo: missing, handlesWithDifferingRelations: [...relsAll.values()].filter((s) => s.size > 1).length,
      ...counts, byRelation: Object.fromEntries(Object.entries(byRelation).sort((a, b) => a[0].localeCompare(b[0]))), directParts: direct, chainParts: chain };
  }
  return res;
}

const git = (args: string[], must = true) => { const r = Bun.spawnSync(["git", "-C", REPO, ...args], { stdout: "pipe", stderr: "pipe" }); if (r.exitCode !== 0) { if (must) throw new Error("git " + args.join(" ") + ": " + r.stderr.toString()); return null; } return r.stdout.toString(); };
const tokens = (s: string) => (s.match(/[\p{L}\p{N}_]+/gu) ?? []).map((t) => t.toLowerCase());
function lev(a: string[], b: string[]) {
  if (a.length < b.length) [a, b] = [b, a];
  let prev = Array.from({ length: b.length + 1 }, (_, j) => j), cur = new Array(b.length + 1);
  for (let i = 1; i <= a.length; i++) { cur[0] = i; for (let j = 1; j <= b.length; j++) cur[j] = Math.min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (a[i - 1] === b[j - 1] ? 0 : 1)); [prev, cur] = [cur, prev]; }
  return prev[b.length];
}
function classOf(a: string, b: string) {
  if (normalise(a) === normalise(b)) return "ws";
  const ta = tokens(a), tb = tokens(b);
  if (ta.join(" ") === tb.join(" ")) return "case-punct";
  if ([...ta].sort().join(" ") === [...tb].sort().join(" ")) return "reorder";
  const d = lev(ta, tb);
  return d <= 3 ? "small" : d <= 10 ? "medium" : "large";
}
const KINDS = ["rule", "decision", "requirement", "term", "usecase", "purpose"];
const CLASSES = ["ws", "case-punct", "reorder", "small", "medium", "large"];
const median = (xs: number[]) => { const s = [...xs].sort((a, b) => a - b), m = s.length >> 1; return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2; };
const p90 = (xs: number[]) => [...xs].sort((a, b) => a - b)[Math.ceil(0.9 * xs.length) - 1];
const mean = (xs: number[]) => Math.round((xs.reduce((a, b) => a + b, 0) / xs.length) * 1000) / 1000;
const stats = (xs: number[]) => ({ median: median(xs), mean: mean(xs), p90: p90(xs), max: Math.max(...xs) });
function a5() {
  const log = git(["log", "--first-parent", "--format=%H%x09%cI%x09%s", "--", "docs"])!.trim().split("\n").map((l) => { const [h, d, ...s] = l.split("\t"); return { h, d, s: s.join("\t") }; });
  const commits: any[] = []; const statuses: Record<string, number> = {};
  let skipped = 0, dupKeys = 0, filesDiffed = 0;
  for (const c of log) {
    const parent = git(["rev-parse", "--verify", "--quiet", c.h + "^1"], false)?.trim() || null;
    const out = git(["diff-tree", "-r", "--no-renames", "--name-status", "-z", ...(parent ? [parent, c.h] : ["--root", c.h]), "--", "docs"])!;
    const t = out.split("\0").filter((x) => x !== ""), files: { st: string; path: string }[] = [];
    for (let i = 0; i + 1 < t.length; i += 2) files.push({ st: t[i], path: t[i + 1] });
    const rec = { h: c.h, d: c.d, files: 0, changed: 0, added: 0, removed: 0, issuesAdded: 0, issuesRemoved: 0, changes: [] as any[], addedKinds: [] as string[], removedKinds: [] as string[] };
    for (const f of files) {
      const base = f.path.split("/").pop()!;
      if (!f.path.startsWith("docs/") || !f.path.endsWith(".md") || base === "index.md" || base === "log.md" || f.path.startsWith("docs/.emberdeck/")) continue;
      inc(statuses, f.st[0]);
      const doc = f.path.slice(5), show = (rev: string | null) => (rev ? git(["show", rev + ":" + f.path], false) : null);
      let A: Part[], B: Part[];
      try { const ta = show(parent), tb = show(c.h); A = ta === null ? [] : partsOf(doc, ta); B = tb === null ? [] : partsOf(doc, tb); } catch { skipped++; continue; }
      filesDiffed++; rec.files++;
      const group = (ps: Part[], kinds: string[]) => { const m = new Map<string, Part[]>(); for (const p of ps) if (kinds.includes(p.kind)) { if (!m.has(p.key)) m.set(p.key, []); m.get(p.key)!.push(p); } return m; };
      const ga = group(A, KINDS), gb = group(B, KINDS);
      for (const g of [ga, gb]) for (const v of g.values()) if (v.length > 1) dupKeys++;
      for (const k of new Set([...ga.keys(), ...gb.keys()])) { const as = ga.get(k) ?? [], bs = gb.get(k) ?? [];
        for (let i = 0; i < Math.max(as.length, bs.length); i++) { const a = as[i], b = bs[i];
          if (a && b) { if (a.text !== b.text) { rec.changed++; rec.changes.push({ key: k, kind: a.kind, cls: classOf(a.text, b.text), stmtDiffers: ITEM.includes(a.kind) ? normalise(a.statement ?? "") !== normalise(b.statement ?? "") : null }); } }
          else if (a) { rec.removed++; rec.removedKinds.push(a.kind); } else { rec.added++; rec.addedKinds.push(b!.kind); } } }
      const ia = group(A, ["issue"]), ib = group(B, ["issue"]);
      for (const [k, as] of ia) rec.issuesRemoved += Math.max(0, as.length - (ib.get(k)?.length ?? 0));
      for (const [k, bs] of ib) rec.issuesAdded += Math.max(0, bs.length - (ia.get(k)?.length ?? 0));
    }
    commits.push(rec);
  }
  const used = commits.filter((c) => c.files > 0);
  const row = () => Object.fromEntries([...CLASSES.map((c) => [c, 0]), ["total", 0]]);
  const table = (cs: any[]) => {
    const byKind: Record<string, any> = Object.fromEntries(KINDS.map((k) => [k, row()])), all = row(), items = { statementDiffers: row(), statementSame: row() };
    for (const c of cs) for (const x of c.changes) { byKind[x.kind][x.cls]++; byKind[x.kind].total++; all[x.cls]++; all.total++;
      if (x.stmtDiffers !== null) { const t = x.stmtDiffers ? items.statementDiffers : items.statementSame; t[x.cls]++; t.total++; } }
    return { changedByKindAndClass: byKind, changedAllKinds: all, itemsByStatementDiffers: items };
  };
  const addRem = (cs: any[]) => { const added: Record<string, number> = {}, removed: Record<string, number> = {};
    for (const c of cs) { for (const k of c.addedKinds) inc(added, k); for (const k of c.removedKinds) inc(removed, k); }
    return { addedByKind: added, removedByKind: removed, openIssueBulletsAdded: cs.reduce((a, c) => a + c.issuesAdded, 0), openIssueBulletsRemoved: cs.reduce((a, c) => a + c.issuesRemoved, 0) }; };
  const perCommit = (cs: any[]) => ({ commits: cs.length, changed: stats(cs.map((c) => c.changed)), added: stats(cs.map((c) => c.added)), removed: stats(cs.map((c) => c.removed)),
    exactlyOneChangedNothingAddedOrRemoved: cs.filter((c) => c.changed === 1 && c.added === 0 && c.removed === 0).length });
  const itemCommits = new Map<string, number>();
  for (const c of used) for (const k of new Set<string>(c.changes.filter((x: any) => ITEM.includes(x.kind)).map((x: any) => x.key))) itemCommits.set(k, (itemCommits.get(k) ?? 0) + 1);
  const v = [...itemCommits.values()], changes = v.reduce((a, b) => a + b, 0);
  const since = used.filter((c) => c.d.slice(0, 10) >= "2026-11-01");
  const dates = commits.map((c) => c.d).sort();
  return {
    repoHead: git(["rev-parse", "HEAD"])!.trim(),
    commitsRead: commits.length, commitsUsed: used.length, commitsNotUsed: commits.filter((c) => c.files === 0).map((c) => id8(c.h) + " " + c.d),
    firstCommitDate: dates[0], lastCommitDate: dates[dates.length - 1],
    filesDiffed, fileStatuses: statuses, filesSkippedPartsOfThrew: skipped, duplicateKeyGroups: dupKeys,
    ...table(used), ...addRem(used),
    perCommit: { ...perCommit(used), p90: "nearest rank" },
    itemChangeCommits: { itemsChanged: itemCommits.size, itemChanges: changes, in1: v.filter((x) => x === 1).length, in2: v.filter((x) => x === 2).length, in3to4: v.filter((x) => x >= 3 && x <= 4).length, in5plus: v.filter((x) => x >= 5).length,
      max: Math.max(...v), shareNotFirstChange: Math.round(((changes - itemCommits.size) / changes) * 10000) / 10000 },
    since20261101: { commitsRead: commits.filter((c) => c.d.slice(0, 10) >= "2026-11-01").length, commitsUsed: since.length, firstCommitDate: since.map((c) => c.d).sort()[0], ...table(since), ...addRem(since), perCommit: perCommit(since) },
    perCommitRows: used.map((c) => id8(c.h) + " " + c.d.slice(0, 10) + " files " + c.files + " changed " + c.changed + " added " + c.added + " removed " + c.removed + " issues +" + c.issuesAdded + " -" + c.issuesRemoved),
  };
}

const result = { a1: a1(), a2: a2(), a3: a3(), a4: a4(), a5: a5() };
mkdirSync(join(R5, "data"), { recursive: true });
writeFileSync(join(R5, "data/census.json"), JSON.stringify(result, null, 1) + "\n");
console.log(JSON.stringify(result));
