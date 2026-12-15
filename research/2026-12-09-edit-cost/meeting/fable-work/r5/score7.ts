// score7.ts: JE judge answers scored against the key and the classes fixed before any answer was read.  usage: bun score7.ts
import { readFileSync, writeFileSync, readdirSync } from "node:fs";

const R5 = "/home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/fable-work/r5", D = R5 + "/data";
const notes: string[] = [];
const read = (f: string) => readFileSync(D + "/" + f, "utf8");

const key: any[] = JSON.parse(read("packets/JE.map.json"));
const keyCases: number[] = key.map((k) => k.case);
const byCase = new Map<number, any>(key.map((k) => [k.case, k]));
const packetCases = [...read("packets/JE.md").matchAll(/^## Case (\d+)$/gm)].map((m) => +m[1]);
if (packetCases.join(",") !== keyCases.join(",")) notes.push("packet cases " + packetCases.join(",") + " differ from key cases " + keyCases.join(","));

const CLASS: Record<string, number[]> = { clearE: [1, 2, 4, 7, 9, 10, 11], clearN: [3, 6, 12, 13, 14, 15, 16], arguable: [5, 8] };
const classOf = (c: number) => Object.keys(CLASS).find((k) => CLASS[k].includes(c)) ?? null;
for (const c of keyCases) if (!classOf(c)) notes.push("case " + c + " in no class");
for (const k of Object.keys(CLASS)) for (const c of CLASS[k]) if (!byCase.has(c)) notes.push(k + " case " + c + " not in the key");
for (const c of CLASS.clearE) if (byCase.get(c)?.expect !== "changed") notes.push("clearE case " + c + " expects " + byCase.get(c)?.expect);
for (const c of CLASS.clearN) if (byCase.get(c)?.expect !== "unchanged") notes.push("clearN case " + c + " expects " + byCase.get(c)?.expect);

const files = readdirSync(D + "/judge-out").filter((f) => /^JE-opus-.*\.json$/.test(f)).sort();
const judges = files.map((f) => f.replace(/^JE-/, "").replace(/\.json$/, ""));

function answers(f: string) {
  const t = read("judge-out/" + f);
  let arr: any;
  try { arr = JSON.parse(t); } catch { const s = t.indexOf("["), e = t.lastIndexOf("]"); arr = JSON.parse(t.slice(s, e + 1)); notes.push(f + ": text around the array; the array was taken"); }
  if (!Array.isArray(arr)) throw new Error(f + " is not an array");
  const m = new Map<number, { effect: string; what: string }>();
  for (const a of arr) {
    if (m.has(a.case)) notes.push(f + ": case " + a.case + " answered twice; first kept");
    else m.set(a.case, { effect: a.effect, what: a.what ?? "" });
    if (a.effect !== "unchanged" && a.effect !== "changed") notes.push(f + ": case " + a.case + " effect " + JSON.stringify(a.effect));
    if (!byCase.has(a.case)) notes.push(f + ": case " + a.case + " not in the key");
  }
  for (const c of keyCases) if (!m.has(c)) notes.push(f + ": case " + c + " unanswered");
  return m;
}
const A: Record<string, Map<number, { effect: string; what: string }>> = Object.fromEntries(files.map((f, i) => [judges[i], answers(f)]));
const effects = (c: number) => judges.map((j) => A[j].get(c)?.effect ?? "missing");
const every = (c: number, e: string) => effects(c).every((x) => x === e);
const some = (c: number, e: string) => effects(c).some((x) => x === e);
const list = (cs: number[]) => ({ count: cs.length, cases: cs });

const cases = key.map((k) => ({
  case: k.case, type: k.type, expect: k.expect, class: classOf(k.case),
  answers: Object.fromEntries(judges.map((j) => [j, A[j].get(k.case) ?? null])),
}));

const E = CLASS.clearE, N = CLASS.clearN;
const clearE = {
  cases: list(E),
  everyChanged: list(E.filter((c) => every(c, "changed"))),
  someUnchanged: list(E.filter((c) => some(c, "unchanged"))),
  everyUnchanged: list(E.filter((c) => every(c, "unchanged"))),
};
const someChangedN = N.filter((c) => some(c, "changed"));
const clearN = {
  cases: list(N),
  everyUnchanged: list(N.filter((c) => every(c, "unchanged"))),
  someChanged: {
    count: someChangedN.length,
    cases: someChangedN.map((c) => ({ case: c, what: Object.fromEntries(judges.filter((j) => A[j].get(c)?.effect === "changed").map((j) => [j, A[j].get(c)!.what])) })),
  },
  everyChanged: list(N.filter((c) => every(c, "changed"))),
};
const arguable = CLASS.arguable.map((c) => ({ case: c, type: byCase.get(c).type, expect: byCase.get(c).expect, effects: Object.fromEntries(judges.map((j, i) => [j, effects(c)[i]])) }));

const equalCases = keyCases.filter((c) => new Set(effects(c)).size === 1);
const agreement = { cases: keyCases.length, equal: equalCases.length, differ: keyCases.filter((c) => !equalCases.includes(c)) };

function score(cs: number[]) {
  let answersN = 0, equal = 0;
  for (const c of cs) for (const j of judges) { const a = A[j].get(c); if (!a) continue; answersN++; if (a.effect === byCase.get(c).expect) equal++; }
  return { cases: cs, answers: answersN, equal };
}
const types = ["E1", "E2", "E3", "E4", "N1", "N2", "N3", "N4"];
for (const k of key) if (!types.includes(k.type)) notes.push("case " + k.case + " type " + k.type + " not in E1..E4, N1..N4");
const perType = Object.fromEntries(types.map((t) => {
  const all = keyCases.filter((c) => byCase.get(c).type === t);
  const scored = all.filter((c) => !CLASS.arguable.includes(c));
  const r: any = score(scored);
  if (scored.length !== all.length) r.withArguable = score(all);
  return [t, r];
}));

if (!notes.length) notes.push("every JE answer file is a bare JSON array; every key case answered once with unchanged or changed; packet JE.md cases equal the key cases");

const out = {
  method: {
    files: "every data/judge-out/JE-opus-*.json; judge = file name without JE- and .json",
    classes: "clearE 1,2,4,7,9,10,11; clearN 3,6,12,13,14,15,16; arguable 5,8 (reported, not scored); fixed before any answer was read",
    agreement: "cases where every judge gives the same effect, over all key cases",
    perType: "answers whose effect equals the key's expect, over every judge's answer to each case of the type; arguable cases left out, withArguable adds them",
  },
  files: { found: files, judges },
  notes,
  cases,
  clearE,
  clearN,
  arguable,
  agreement,
  perType,
};
writeFileSync(D + "/score7.json", JSON.stringify(out, null, 1) + "\n");
console.log(JSON.stringify(out, null, 1));
