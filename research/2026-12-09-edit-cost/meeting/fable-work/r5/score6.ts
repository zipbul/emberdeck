// score6.ts: round 6 scoring of the T4 judge answers, pooled with T3, and the estimate for the 481 changed parts.  usage: bun score6.ts
import { readFileSync, writeFileSync } from "node:fs";

const R5 = "/home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/fable-work/r5", D = R5 + "/data";
const notes: string[] = [];
const cut = (s: string, n: number) => (s.length <= n ? s : s.slice(0, n - 1) + "…");
const read = (f: string) => readFileSync(D + "/" + f, "utf8");
const bytes = (s: string) => new TextEncoder().encode(s).length;
const r6 = (x: number) => Math.round(x * 1e6) / 1e6, r3 = (x: number) => Math.round(x * 1e3) / 1e3;

function answers(name: string, cases: number[]) {
  const t = read("judge-out/" + name + ".json");
  let arr: any;
  try { arr = JSON.parse(t); } catch { const s = t.indexOf("["), e = t.lastIndexOf("]"); arr = JSON.parse(t.slice(s, e + 1)); notes.push(name + ": text around the array; the array was taken"); }
  if (!Array.isArray(arr)) throw new Error(name + " is not an array");
  const m = new Map<number, { verdict: string; what: string }>();
  for (const a of arr) {
    if (m.has(a.case)) notes.push(name + ": case " + a.case + " answered twice; first kept");
    else m.set(a.case, { verdict: a.verdict, what: a.what ?? "" });
    if (a.verdict !== "same" && a.verdict !== "changed") notes.push(name + ": case " + a.case + " verdict " + JSON.stringify(a.verdict));
    if (!cases.includes(a.case)) notes.push(name + ": case " + a.case + " not in the packet");
  }
  for (const c of cases) if (!m.has(c)) notes.push(name + ": case " + c + " unanswered");
  return m;
}

function packetCases(md: string, name: string) {
  const out = new Map<number, { before: string; after: string }>();
  const s = md.split(/^## Case (\d+)\n/m);
  for (let i = 1; i < s.length; i += 2) {
    const n = +s[i], body = s[i + 1];
    if (!body.startsWith("\n### Before\n\n")) throw new Error(name + " case " + n + " no Before");
    const hits = body.split("\n### After\n").length - 1;
    if (hits !== 1) throw new Error(name + " case " + n + " After headings " + hits);
    const a = body.indexOf("\n\n### After\n\n");
    out.set(n, { before: body.slice("\n### Before\n\n".length, a), after: body.slice(a + "\n\n### After\n\n".length).replace(/\n+$/, "") });
  }
  return out;
}

function tokenDiff(a: string, b: string, n: number) {
  if (a === b) return "Before and After identical as shown";
  const x = a.split(/\s+/).filter(Boolean), y = b.split(/\s+/).filter(Boolean);
  if (x.join(" ") === y.join(" ")) return "no token differs; white space only";
  let p = 0; while (p < x.length && p < y.length && x[p] === y[p]) p++;
  let q = 0; while (q < x.length - p && q < y.length - p && x[x.length - 1 - q] === y[y.length - 1 - q]) q++;
  const X = x.slice(p, x.length - q), Y = y.slice(p, y.length - q), m = X.length, k = Y.length;
  const L = Array.from({ length: m + 1 }, () => new Int32Array(k + 1));
  for (let i = m - 1; i >= 0; i--) for (let j = k - 1; j >= 0; j--) L[i][j] = X[i] === Y[j] ? L[i + 1][j + 1] + 1 : Math.max(L[i + 1][j], L[i][j + 1]);
  const hunks: { del: string[]; add: string[] }[] = []; let cur: { del: string[]; add: string[] } | null = null; let i = 0, j = 0, dn = 0, an = 0;
  while (i < m || j < k) {
    if (i < m && j < k && X[i] === Y[j]) { cur = null; i++; j++; }
    else if (j < k && (i >= m || L[i][j + 1] >= L[i + 1][j])) { if (!cur) hunks.push((cur = { del: [], add: [] })); cur.add.push(Y[j++]); an++; }
    else { if (!cur) hunks.push((cur = { del: [], add: [] })); cur.del.push(X[i++]); dn++; }
  }
  const h = hunks.map((z) => [z.del.length ? "-\"" + z.del.join(" ") + "\"" : "", z.add.length ? "+\"" + z.add.join(" ") + "\"" : ""].filter(Boolean).join(" ")).join("; ");
  return cut("removed " + dn + ", added " + an + " tokens: " + h, n);
}

function binomCdf(x: number, n: number, p: number) {
  if (p <= 0) return 1;
  if (p >= 1) return x >= n ? 1 : 0;
  let s = 0, lc = 0;
  for (let k = 0; k <= x; k++) { if (k > 0) lc += Math.log(n - k + 1) - Math.log(k); s += Math.exp(lc + k * Math.log(p) + (n - k) * Math.log1p(-p)); }
  return s;
}
function upper95(x: number, n: number) {
  if (x >= n) return 1;
  if (x === 0) return 1 - Math.pow(0.05, 1 / n);
  let lo = x / n, hi = 1;
  for (let it = 0; it < 200; it++) { const mid = (lo + hi) / 2; if (binomCdf(x, n, mid) > 0.05) lo = mid; else hi = mid; }
  return (lo + hi) / 2;
}

const t4map: any[] = JSON.parse(read("packets/T4.map.json"));
const t3map: any[] = JSON.parse(read("packets/T3.map.json"));
const id = (m: any) => m.commit + "\t" + m.key;
const t3ids = new Set(t3map.map(id));
const overlap = t4map.filter((m) => t3ids.has(id(m)));
if (overlap.length) notes.push("T4 cases also in T3: " + overlap.map((m) => m.packet + "/" + m.case).join(", "));
if (new Set(t4map.map(id)).size !== t4map.length) notes.push("T4.map.json names a part twice");
const shown: Record<number, Map<number, { before: string; after: string }>> = {};
const J4: Record<number, Map<number, { verdict: string; what: string }>> = {};
const packets = [...new Set(t4map.map((m) => m.packet))].sort((a, b) => a - b);
for (const p of packets) {
  shown[p] = packetCases(read("packets/T4-" + p + ".md"), "T4-" + p);
  const cs = t4map.filter((m) => m.packet === p).map((m) => m.case);
  if (shown[p].size !== cs.length || cs.some((c) => !shown[p].has(c))) throw new Error("T4-" + p + " cases differ from the key");
  for (const m of t4map.filter((z) => z.packet === p)) { const s = shown[p].get(m.case)!; if (bytes(s.before) + bytes(s.after) !== m.shownBytes) notes.push("T4-" + p + " case " + m.case + ": shown bytes " + (bytes(s.before) + bytes(s.after)) + " differ from key " + m.shownBytes); }
  J4[p] = answers("T4-" + p + "-opus-1", cs);
}
const t4rows = t4map.map((m) => { const a = J4[m.packet].get(m.case); return { m, verdict: a?.verdict ?? null, what: a?.what ?? "" }; });
const T4CL = ["medium", "large"];
for (const r of t4rows) if (!T4CL.includes(r.m.class)) notes.push("T4 case " + r.m.packet + "/" + r.m.case + " of class " + r.m.class);
const t4by = Object.fromEntries(T4CL.map((c) => { const xs = t4rows.filter((r) => r.m.class === c); return [c, { cases: xs.length, same: xs.filter((r) => r.verdict === "same").length, changed: xs.filter((r) => r.verdict === "changed").length }]; }));
const t4same = t4rows.filter((r) => r.verdict === "same").map((r) => {
  const s = shown[r.m.packet].get(r.m.case)!;
  return { packet: r.m.packet, case: r.m.case, class: r.m.class, kind: r.m.kind, key: r.m.key, title: r.m.title, shownBytes: r.m.shownBytes, what: r.what, diff: tokenDiff(s.before, s.after, 300) };
});

const s5 = JSON.parse(read("score5.json"));
const t3by = s5.T3.byClass;
const all = JSON.parse(read("t3-all.json"));
const POP: Record<string, number> = all.byClass;
const CL = ["ws", "small", "medium", "large"];
const popAll = Object.values(POP).reduce((a, b) => a + b, 0);
if (popAll !== 481 || CL.reduce((a, c) => a + POP[c], 0) !== 481) notes.push("population counts do not sum to 481 over ws, small, medium, large");
const FULL = ["ws", "small"];
for (const c of FULL) if (t3by[c].cases !== POP[c]) notes.push("T3 " + c + ": judged " + t3by[c].cases + " differs from population " + POP[c]);
const pooled: Record<string, any> = {};
for (const c of CL) {
  const t3 = { cases: t3by[c].cases, same: t3by[c].bothSame }, t4 = t4by[c] ? { cases: t4by[c].cases, same: t4by[c].same } : { cases: 0, same: 0 };
  const cases = t3.cases + t4.cases, same = t3.same + t4.same;
  pooled[c] = { cases, same, share: r6(same / cases), t3, t4, upper95: FULL.includes(c) ? null : r6(upper95(same, cases)), ...(FULL.includes(c) ? { fullyCounted: true } : {}) };
  pooled[c]._u = FULL.includes(c) ? same / cases : upper95(same, cases);
}
const estimate = (withWs: boolean) => {
  const of = (withWs ? POP.ws : 0) + POP.small + POP.medium + POP.large;
  const base = (withWs ? pooled.ws.same : 0) + pooled.small.same;
  const point = base + POP.medium * (pooled.medium.same / pooled.medium.cases) + POP.large * (pooled.large.same / pooled.large.cases);
  const up = base + POP.medium * pooled.medium._u + POP.large * pooled.large._u;
  return { of, point: { parts: r3(point), share: r6(point / of) }, upper: { parts: r3(up), share: r6(up / of) } };
};
const est = { population: { ws: POP.ws, small: POP.small, medium: POP.medium, large: POP.large, all: popAll }, withWs: estimate(true), withoutWs: estimate(false) };
for (const c of CL) delete pooled[c]._u;
if (!notes.length) notes.push("every T4 answer file is a bare JSON array; every case answered once with same or changed; no T4 case is in T3; shown bytes of every T4 case equal the key");
const out = {
  method: {
    t4: "one judge per packet; verdict per case from judge-out/T4-<packet>-opus-1.json; diff = LCS over white-space tokens of Before and After as shown in the packet, hunks as -\"removed\" +\"added\", cut to 300 characters",
    pooled: "T3 same = both judges same (score5.json T3.byClass.bothSame); pooled cases and same = T3 + T4 per class; upper95 = exact one-sided 95% Clopper-Pearson upper bound (0 of n: 1 - 0.05^(1/n); else p with P(X <= x | n, p) = 0.05 by bisection); ws and small fully counted, no bound",
    estimate: "point = (ws same + small same + 182 x medium share + 237 x large share) / 481; upper = the same with the medium and large upper95; withoutWs drops ws from both numerator and total (476); population counts of t3-all.json byClass",
    rounding: "shares and bounds to 6 decimals, parts to 3",
  },
  notes,
  T4: { byClass: t4by, same: t4same },
  pooled,
  estimate: est,
};
writeFileSync(D + "/score6.json", JSON.stringify(out, null, 1) + "\n");
console.log(JSON.stringify(out));
