// score.ts: scores the round 4 pilot outputs (tasks 1-7).  usage: bun score.ts [<data dir with packets/, scan-out/ and pilot-*.json>]
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";

const DATA = Bun.argv[2] ?? "/home/revil/.claude/jobs/7fbd229b/tmp/r4";
const PK = join(DATA, "packets"), OUT = join(DATA, "scan-out");
const readJSON = (p: string) => JSON.parse(readFileSync(p, "utf8"));
const ws = (s: string) => s.replace(/\s+/g, " ").trim();
const sum = (xs: number[]) => xs.reduce((a, b) => a + b, 0);
const median = (xs: number[]) => { if (!xs.length) return null; const s = [...xs].sort((a, b) => a - b); const m = s.length >> 1; return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2; };
const countBy = (xs: string[]) => xs.reduce((a: Record<string, number>, x) => ((a[x] = (a[x] ?? 0) + 1), a), {});
const MODELS = ["opus", "sonnet", "fable"];
const byJudge = (a: string, b: string) => { const p = (t: string) => { const m = t.match(/-(opus|sonnet|fable)-(\d+)$/)!; return [MODELS.indexOf(m[1]), +m[2]]; }; const [x, y] = [p(a), p(b)]; return x[0] - y[0] || x[1] - y[1]; };

const runs: Record<string, any> = {};
const ok = (v: any) => !!(v && v.res && !v.error && !v.res.error && Array.isArray(v.res.content));
for (const f of ["pilot-small.json", "pilot-all.json", "pilot-more.json"])
  for (const [tag, v] of Object.entries<any>(readJSON(join(DATA, f)))) if (!(tag in runs) || (!ok(runs[tag]) && ok(v))) runs[tag] = v;
const answer = (v: any): any[] => {
  const t = v.res.content.map((c: any) => c.text ?? "").join("\n");
  for (let i = t.indexOf("["); i >= 0; i = t.indexOf("[", i + 1))
    for (let e = t.lastIndexOf("]"); e > i; e = t.lastIndexOf("]", e - 1)) {
      try { const a = JSON.parse(t.slice(i, e + 1)); if (Array.isArray(a) && a.length && typeof a[0] === "object") return a; } catch {}
    }
  throw new Error("no JSON array");
};
const judgesOf = (fam: string) => Object.keys(runs).filter((t) => t.startsWith(fam + "-") && ok(runs[t])).sort(byJudge);
const label = (t: string) => t.replace(/^[A-Z]-/, "");

// task 1
const tmap: any[] = readJSON(join(PK, "T.map.json"));
const tJ = judgesOf("T");
const tAns = Object.fromEntries(tJ.map((t) => [t, Object.fromEntries(answer(runs[t]).map((x: any) => [x.case, x.verdict]))]));
const tv = (t: string, c: number) => tAns[t][c] ?? "-";
const task1 = {
  cases: tmap.length,
  perJudge: tJ.map((t) => ({ judge: label(t), equalsExpect: tmap.filter((c) => tv(t, c.case) === c.expect).length, notEqual: tmap.filter((c) => tv(t, c.case) !== c.expect).map((c) => c.case) })),
  casesAllJudgesSame: tmap.filter((c) => new Set(tJ.map((t) => tv(t, c.case))).size === 1).length,
  casesDiffering: tmap.filter((c) => new Set(tJ.map((t) => tv(t, c.case))).size > 1).map((c) => ({ case: c.case, id: c.id, expect: c.expect, ...Object.fromEntries(tJ.map((t) => [label(t), tv(t, c.case)])) })),
};

// task 2
const pmap: any[] = readJSON(join(PK, "P.map.json"));
const pJ = judgesOf("P");
const pAns = Object.fromEntries(pJ.map((t) => [t, Object.fromEntries(answer(runs[t]).map((x: any) => [x.pair, x.verdict]))]));
const task2 = pmap.map((p) => { const vs = pJ.map((t) => pAns[t][p.pair] ?? "-"); return { pair: p.pair, a: p.a, b: p.b, note: p.note, ...Object.fromEntries(pJ.map((t, i) => [label(t), vs[i]])), counts: countBy(vs) }; });

// task 3
const umap: any[] = readJSON(join(PK, "U.map.json"));
const uJ = judgesOf("U");
const uAns = Object.fromEntries(uJ.map((t) => [t, answer(runs[t])]));
const task3 = umap.map((u) => {
  const per = Object.fromEntries(uJ.map((t) => [label(t), [...new Set<string>((uAns[t].find((x: any) => x.item === u.item)?.uses ?? []).filter((x: any) => x.linked === false).map((x: any) => x.term))]]));
  const terms = [...new Set(Object.values(per).flat())];
  const every = terms.filter((x) => Object.values(per).every((l) => l.includes(x)));
  const some = terms.filter((x) => !every.includes(x)).map((x) => ({ term: x, judges: Object.keys(per).filter((j) => per[j].includes(x)) }));
  return { item: u.item, id: u.id, note: u.note, notLinkedPerJudge: per, notLinkedByEveryJudge: every, notLinkedBySomeOnly: some };
});

// scans
type Part = { heading: string; body: string };
const parseParts = (md: string) => {
  let i = md.search(/^# Every other part \(/m);
  if (i < 0) i = md.search(/^# The slice \(/m);
  if (i < 0) throw new Error("no parts");
  const body = md.slice(i), hs = [...body.matchAll(/^## (P\d{3}) · (.*)$/gm)], parts: Record<string, Part> = {};
  hs.forEach((h, j) => { const end = j + 1 < hs.length ? hs[j + 1].index! : body.length; parts[h[1]] = { heading: h[2], body: body.slice(h.index! + h[0].length, end) }; });
  return parts;
};
const SCANS = ["s3", "repro", "s1"];
const whole: Record<string, Record<string, Part>> = Object.fromEntries(SCANS.map((s) => [s, parseParts(readFileSync(join(PK, "S-" + s + ".md"), "utf8"))]));
const maps: Record<string, any> = Object.fromEntries(SCANS.map((s) => [s, readJSON(join(PK, "S-" + s + ".map.json")).map]));
const info = (scan: string, h: string) => { const m = maps[scan][h]; return m ? { document: m.key.split("#")[0].replace(/^docs\//, ""), kind: m.kind, title: m.title ?? "", id8: /^[0-9a-f]{8}/i.test(m.id ?? "") ? m.id.slice(0, 8) : "-" } : { document: "?", kind: "?", title: "?", id8: "?" }; };
const files = readdirSync(OUT).filter((f) => f.endsWith(".json")).sort();
const outs: { file: string; tag: string; scan: string; slice: string; judge: number; data: any }[] = files.map((f) => {
  const m = f.match(/^S-(s3|repro|s1)-(?:(.+)-)?opus-(\d+)\.json$/);
  if (!m) throw new Error("unexpected file " + f);
  return { file: f, tag: f.replace(/\.json$/, ""), scan: m[1], slice: m[2] ?? "whole", judge: +m[3], data: readJSON(join(OUT, f)) };
});
const slicePartsOf = (scan: string, slice: string) => Object.keys(slice === "whole" ? whole[scan] : parseParts(readFileSync(join(PK, "S-" + scan + "-" + slice + ".md"), "utf8")));
const sliceParts: Record<string, string[]> = {};
for (const o of outs) sliceParts[o.scan + "/" + o.slice] ??= slicePartsOf(o.scan, o.slice);
const outOfSlice = outs.flatMap((o) => o.data.reports.filter((r: any) => !sliceParts[o.scan + "/" + o.slice].includes(r.handle)).map((r: any) => ({ file: o.file, handle: r.handle })));
const SEVERE = ["conflict", "stale", "exception"];
const handles = (o: any, rels?: string[]) => [...new Set<string>(o.data.reports.filter((r: any) => !rels || rels.includes(r.relation)).map((r: any) => r.handle))].sort();
const relsOf = (o: any, h: string) => o.data.reports.filter((r: any) => r.handle === h).map((r: any) => r.relation).join("+") || "-";

// task 4
const task4: any = {};
for (const scan of SCANS) {
  const slices = [...new Set(outs.filter((o) => o.scan === scan).map((o) => o.slice))];
  const rows: any[] = [], tot = { both: 0, firstOnly: 0, secondOnly: 0 }, totSevere = { both: 0, firstOnly: 0, secondOnly: 0 };
  let judges: number[] = [];
  for (const slice of slices) {
    const os = outs.filter((o) => o.scan === scan && o.slice === slice).sort((a, b) => a.judge - b.judge);
    if (os.length < 2) continue;
    if (os.length > 2) throw new Error("more than two judges for " + scan + "/" + slice);
    const [A, B] = os; judges = [A.judge, B.judge];
    const add = (t: any, ha: string[], hb: string[]) => { t.both += ha.filter((h) => hb.includes(h)).length; t.firstOnly += ha.filter((h) => !hb.includes(h)).length; t.secondOnly += hb.filter((h) => !ha.includes(h)).length; };
    const ha = handles(A), hb = handles(B), union = [...new Set([...ha, ...hb])].sort();
    add(tot, ha, hb); add(totSevere, handles(A, SEVERE), handles(B, SEVERE));
    rows.push({ slice, judges: [A.judge, B.judge], ["handles" + A.judge]: ha, ["handles" + B.judge]: hb, intersection: ha.filter((h) => hb.includes(h)).length, union: union.length,
      parts: union.map((h) => ({ handle: h, ...info(scan, h), ["rel" + A.judge]: relsOf(A, h), ["rel" + B.judge]: relsOf(B, h) })) });
  }
  task4[scan] = { judges, slices: rows, totals: tot, totalsConflictStaleException: totSevere };
}

// task 5
const CODEX = Object.keys(whole.s1).filter((h) => /\bcodex\b/i.test(whole.s1[h].body));
const codexWithHeading = Object.keys(whole.s1).filter((h) => /\bcodex\b/i.test(whole.s1[h].heading + "\n" + whole.s1[h].body));
const s1 = (j: number) => outs.filter((o) => o.scan === "s1" && o.judge === j);
const wordTest = (os: any[], scope: string[]) => {
  const inScope = new Set(scope), C = CODEX.filter((h) => inScope.has(h));
  const R = [...new Set(os.flatMap((o) => handles(o)).filter((h) => inScope.has(h)))];
  return { slices: [...new Set(os.map((o) => o.slice))], partsInScope: scope.length, codexInScope: C.length, codexReported: C.filter((h) => R.includes(h)).length,
    codexMissed: C.filter((h) => !R.includes(h)).map((h) => { const i = info("s1", h); return { handle: h, document: i.document, kind: i.kind, title: i.title }; }),
    reportedOutsideCodex: R.filter((h) => !C.includes(h)).length, reportedOutsideCodexHandles: R.filter((h) => !C.includes(h)).sort() };
};
const j1 = s1(1), j2 = s1(2);
const bothSlices = j2.map((o) => o.slice).filter((sl) => j1.some((o) => o.slice === sl));
const scopeOf = (sls: string[]) => sls.flatMap((sl) => sliceParts["s1/" + sl]);
const j1b = j1.filter((o) => bothSlices.includes(o.slice)), j2b = j2.filter((o) => bothSlices.includes(o.slice));
const bothScope = new Set(scopeOf(bothSlices));
const R1 = new Set(j1b.flatMap((o) => handles(o)).filter((h) => bothScope.has(h))), R2 = new Set(j2b.flatMap((o) => handles(o)).filter((h) => bothScope.has(h)));
const outsideC = [...new Set([...R1, ...R2])].filter((h) => !CODEX.includes(h));
const task5 = {
  codexTotal: CODEX.length, codexHandles: CODEX, codexSameWithHeadingLine: JSON.stringify(codexWithHeading) === JSON.stringify(CODEX),
  judge1: wordTest(j1, scopeOf(j1.map((o) => o.slice))),
  judge2: wordTest(j2, scopeOf(j2.map((o) => o.slice))),
  union: { ...wordTest([...j1b, ...j2b], scopeOf(bothSlices)), outsideCodexByBoth: outsideC.filter((h) => R1.has(h) && R2.has(h)).length, outsideCodexByOneOnly: outsideC.filter((h) => R1.has(h) !== R2.has(h)).length,
    outsideCodexByJudge1Only: outsideC.filter((h) => R1.has(h) && !R2.has(h)).length, outsideCodexByJudge2Only: outsideC.filter((h) => !R1.has(h) && R2.has(h)).length },
};

// task 6
const quoteRows = outs.flatMap((o) => o.data.reports.map((r: any) => { const p = whole[o.scan][r.handle]; return { scan: o.scan, file: o.tag, handle: r.handle, quote: r.quote as string, verified: !!p && ws(p.body).includes(ws(r.quote)), verifiedWithHeading: !!p && ws(p.heading + "\n" + p.body).includes(ws(r.quote)) }; }));
const task6 = {
  perScan: Object.fromEntries(SCANS.map((s) => { const q = quoteRows.filter((x) => x.scan === s); return [s, { reports: q.length, verified: q.filter((x) => x.verified).length, notVerified: q.filter((x) => !x.verified).length }]; })),
  sameWhenHeadingLineIncluded: quoteRows.every((x) => x.verified === x.verifiedWithHeading),
  notVerified: quoteRows.filter((x) => !x.verified).slice(0, 10).map((x) => ({ file: x.file, handle: x.handle, quote80: ws(x.quote).slice(0, 80) })),
};

// task 7
const famOf = (t: string) => (t.match(/^(T|P|U|S-s3|S-repro|S-s1)-/) ?? [])[1] ?? "?";
const FAMS = ["T", "P", "U", "S-s3", "S-repro", "S-s1"];
const stat = (ts: string[]) => { const r = ts.map((t) => runs[t].res); const tok = r.map((x) => x.totalTokens), dur = r.map((x) => x.totalDurationMs);
  return { runsWithResult: ts.length, tokensSum: sum(tok), tokensMedian: median(tok), durationMsSum: sum(dur), durationMsMedian: median(dur), durationMsMax: Math.max(...dur), toolUsesSum: sum(r.map((x) => x.totalToolUseCount)) }; };
const task7 = {
  perFamilyModel: FAMS.flatMap((f) => MODELS.map((m) => { const all = Object.keys(runs).filter((t) => famOf(t) === f && runs[t].model === m); const good = all.filter((t) => ok(runs[t])); return all.length ? { family: f, model: m, resolvedModel: [...new Set(good.map((t) => runs[t].res.resolvedModel))].join(","), ...stat(good), runsWithoutResult: all.filter((t) => !ok(runs[t])) } : null; }).filter(Boolean)),
  outFileWithoutResult: outs.filter((o) => !ok(runs[o.tag])).map((o) => ({ tag: o.tag, inJson: o.tag in runs, error: runs[o.tag] ? String(runs[o.tag].error ?? runs[o.tag].res?.error ?? "").slice(0, 60) : "" })),
  judge1Sums: Object.fromEntries(["repro", "s1"].map((s) => { const ts = outs.filter((o) => o.scan === s && o.judge === 1).map((o) => o.tag).filter((t) => ok(runs[t])); return [s, { slices: ts.length, tokensSum: sum(ts.map((t) => runs[t].res.totalTokens)), durationMsSum: sum(ts.map((t) => runs[t].res.totalDurationMs)) }]; })),
};

console.log(JSON.stringify({ data: DATA, outFiles: files.length, outOfSliceReports: outOfSlice, task1, task2, task3, task4, task5, task6, task7 }, null, 1));
