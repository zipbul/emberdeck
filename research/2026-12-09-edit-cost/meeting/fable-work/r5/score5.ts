// score5.ts: round 5 scoring of the judge answers to T2 and T3.  usage: bun score5.ts
import { readFileSync, writeFileSync } from "node:fs";

const R5 = "/home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/fable-work/r5", D = R5 + "/data";
const notes: string[] = [];
const cut = (s: string, n: number) => (s.length <= n ? s : s.slice(0, n - 1) + "…");
const read = (f: string) => readFileSync(D + "/" + f, "utf8");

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

function cutPair(a: string, b: string, n: number): [string, string] {
  if (a.length <= n && b.length <= n) return [a, b];
  let p = 0; while (p < a.length && p < b.length && a[p] === b[p]) p++;
  const st = p < n - 60 ? 0 : p - 60;
  const w = (s: string) => { const pre = st > 0 ? "…" : "", body = s.slice(st), room = n - pre.length; return pre + (body.length <= room ? body : body.slice(0, room - 1) + "…"); };
  return [w(a), w(b)];
}

const t2map: any[] = JSON.parse(read("packets/T2.map.json"));
const t2cases = t2map.map((m) => m.case);
const J2 = [1, 2, 3].map((k) => answers("T2-opus-" + k, t2cases));
const t2rows = t2map.map((m) => {
  const a = J2.map((j) => j.get(m.case));
  return { case: m.case, type: m.type, expect: m.expect, verdicts: a.map((x) => x?.verdict ?? null), whatFull: a.map((x) => x?.what ?? ""), m };
});
const spread = (exp: string) => {
  const xs = t2rows.filter((r) => r.expect === exp), k = (n: number) => xs.filter((r) => r.verdicts.filter((v) => v === exp).length === n).length;
  return { cases: xs.length, all3: k(3), two: k(2), one: k(1), none: k(0) };
};
const T2 = {
  cases: t2rows.map((r) => ({ case: r.case, type: r.type, expect: r.expect, verdicts: r.verdicts, what: r.whatFull.map((w) => cut(w, 160)) })),
  totals: {
    answersEqualExpectation: t2rows.reduce((s, r) => s + r.verdicts.filter((v) => v === r.expect).length, 0),
    answers: t2rows.length * 3,
    expectChanged: spread("changed"),
    expectSame: spread("same"),
  },
  againstExpectation: t2rows.filter((r) => r.verdicts.some((v) => v !== r.expect)).map((r) => {
    const [before, after] = cutPair(r.m.before, r.m.after, 200);
    return { case: r.case, type: r.type, expect: r.expect, verdicts: r.verdicts, doc: r.m.doc, kind: r.m.kind, title: r.m.title, before, after, what: r.whatFull };
  }),
};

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

function tokenDiff(a: string, b: string) {
  if (a === b) return "Before and After identical as shown";
  const x = a.split(/\s+/).filter(Boolean), y = b.split(/\s+/).filter(Boolean);
  if (x.join(" ") === y.join(" ")) return "no token differs; white space only";
  let p = 0; while (p < x.length && p < y.length && x[p] === y[p]) p++;
  let q = 0; while (q < x.length - p && q < y.length - p && x[x.length - 1 - q] === y[y.length - 1 - q]) q++;
  const X = x.slice(p, x.length - q), Y = y.slice(p, y.length - q), m = X.length, n = Y.length;
  const L = Array.from({ length: m + 1 }, () => new Int32Array(n + 1));
  for (let i = m - 1; i >= 0; i--) for (let j = n - 1; j >= 0; j--) L[i][j] = X[i] === Y[j] ? L[i + 1][j + 1] + 1 : Math.max(L[i + 1][j], L[i][j + 1]);
  const hunks: { del: string[]; add: string[] }[] = []; let cur: { del: string[]; add: string[] } | null = null; let i = 0, j = 0, dn = 0, an = 0;
  while (i < m || j < n) {
    if (i < m && j < n && X[i] === Y[j]) { cur = null; i++; j++; }
    else if (j < n && (i >= m || L[i][j + 1] >= L[i + 1][j])) { if (!cur) hunks.push((cur = { del: [], add: [] })); cur.add.push(Y[j++]); an++; }
    else { if (!cur) hunks.push((cur = { del: [], add: [] })); cur.del.push(X[i++]); dn++; }
  }
  const h = hunks.map((k) => [k.del.length ? "-\"" + k.del.join(" ") + "\"" : "", k.add.length ? "+\"" + k.add.join(" ") + "\"" : ""].filter(Boolean).join(" ")).join("; ");
  return cut("removed " + dn + ", added " + an + " tokens: " + h, 200);
}

const t3map: any[] = JSON.parse(read("packets/T3.map.json"));
const all = JSON.parse(read("t3-all.json"));
const POP: Record<string, number> = all.byClass;
const CL = ["ws", "small", "medium", "large"];
const ITEM = ["rule", "decision", "requirement"];
const shown: Record<number, Map<number, { before: string; after: string }>> = {};
const J3: Record<number, Map<number, { verdict: string; what: string }>[]> = {};
for (const p of [1, 2, 3, 4]) {
  shown[p] = packetCases(read("packets/T3-" + p + ".md"), "T3-" + p);
  const cs = t3map.filter((m) => m.packet === p).map((m) => m.case);
  if (shown[p].size !== cs.length || cs.some((c) => !shown[p].has(c))) throw new Error("T3-" + p + " cases differ from the key");
  J3[p] = [1, 2].map((k) => answers("T3-" + p + "-opus-" + k, cs));
}
const t3rows = t3map.map((m) => {
  const a = J3[m.packet].map((j) => j.get(m.case));
  const v = a.map((x) => x?.verdict ?? null);
  const res = v.includes(null) ? "missing" : v[0] === v[1] ? (v[0] === "same" ? "bothSame" : "bothChanged") : "split";
  return { m, v, w: a.map((x) => x?.what ?? ""), res };
});
const table = (rows: typeof t3rows) => {
  const row = (xs: typeof t3rows) => { const o: any = { cases: xs.length, bothSame: 0, bothChanged: 0, split: 0 }; for (const r of xs) o[r.res] = (o[r.res] ?? 0) + 1; return o; };
  return { ...Object.fromEntries(CL.map((c) => [c, row(rows.filter((r) => r.m.class === c))])), all: row(rows) };
};
const byClass = table(t3rows);
const items = t3rows.filter((r) => ITEM.includes(r.m.kind)), others = t3rows.filter((r) => !ITEM.includes(r.m.kind));
const equal = t3rows.filter((r) => r.res === "bothSame" || r.res === "bothChanged").length;
for (const c of CL) if (c === "ws" || c === "small") { if (byClass[c].cases !== POP[c]) notes.push("T3 " + c + ": sample " + byClass[c].cases + " differs from population " + POP[c]); }
const est = (f: (o: any) => number) => {
  const num = f(byClass.ws) + f(byClass.small) + (POP.medium * f(byClass.medium)) / byClass.medium.cases + (POP.large * f(byClass.large)) / byClass.large.cases;
  const tot = POP.ws + POP.small + POP.medium + POP.large;
  return { parts: Math.round(num * 1000) / 1000, of: tot, share: Math.round((num / tot) * 10000) / 10000 };
};
const T3 = {
  cases: t3rows.map((r) => ({ packet: r.m.packet, case: r.m.case, class: r.m.class, verdicts: r.v })),
  byClass,
  byKindGroup: { items: table(items), others: table(others) },
  itemsByStatementDiffers: { true: table(items.filter((r) => r.m.statementDiffers === true)), false: table(items.filter((r) => r.m.statementDiffers === false)) },
  agreement: { equal, cases: t3rows.length, share: Math.round((equal / t3rows.length) * 10000) / 10000 },
  estimate: {
    population: { ws: POP.ws, small: POP.small, medium: POP.medium, large: POP.large },
    bothSame: est((o) => o.bothSame),
    atLeastOneSame: est((o) => o.bothSame + o.split),
  },
  sameOrSplit: t3rows.filter((r) => r.res === "bothSame" || r.res === "split").map((r) => {
    const s = shown[r.m.packet].get(r.m.case)!;
    return { packet: r.m.packet, case: r.m.case, class: r.m.class, kind: r.m.kind, key: r.m.key, title: r.m.title, shownBytes: r.m.shownBytes, verdicts: r.v, what: r.w.map((w) => cut(w, 200)), diff: tokenDiff(s.before, s.after) };
  }),
};
if (!notes.length) notes.push("every answer file is a bare JSON array; every case answered once with same or changed");
const out = {
  method: {
    t2: "expectation from T2.map.json; what cut to 160 characters in cases; before/after from the key cut to 200 characters, the window moved to the first difference when that lies past character 140",
    t3: "result per case from the two verdicts; estimate = (ws + small + 182 x medium/medium cases + 237 x large/large cases) / 481 with the population counts of t3-all.json; diff = LCS over white-space tokens of Before and After as shown in the packet, hunks as -\"removed\" +\"added\", cut to 200 characters",
  },
  notes, T2, T3,
};
writeFileSync(D + "/score5.json", JSON.stringify(out, null, 1) + "\n");
console.log(JSON.stringify(out));
