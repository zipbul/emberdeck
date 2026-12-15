// census2.ts: round 5 census figures b1-b2 over the bundle of REPO.  usage: bun census2.ts
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { readBundle, bundleParts } from "/home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/fable-work/r4/parts.ts";

const REPO = "/home/revil/.claude/jobs/7fbd229b/tmp/r4-fable", R4 = "/home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/fable-work/r4", R5 = "/home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/fable-work/r5";
const P = bundleParts(readBundle(REPO));
const ITEM = ["rule", "decision", "requirement"];
const items = P.filter((p) => ITEM.includes(p.kind));
const byId = new Map(items.map((p) => [p.name, p]));
if (byId.size !== items.length) throw new Error("duplicate item IDs");
const { codeLinks } = JSON.parse(readFileSync(R4 + "/data/codelinks.json", "utf8"));
const today: any[] = JSON.parse(readFileSync(R4 + "/data/today.json", "utf8"));
const id8 = (s: string) => s.slice(0, 8);
const inc = (o: Record<string, number>, k: string, n = 1) => { o[k] = (o[k] ?? 0) + n; };

const stats = (a: number[], zero = true) => {
  const s = [...a].sort((x, y) => x - y), n = s.length;
  const o: any = { median: n % 2 ? s[(n - 1) / 2] : (s[n / 2 - 1] + s[n / 2]) / 2, mean: +(a.reduce((x, y) => x + y, 0) / n).toFixed(3), p90: s[Math.ceil(0.9 * n) - 1], max: s[n - 1] };
  if (zero) o.zero = a.filter((x) => x === 0).length;
  return o;
};

const referrers = new Map<string, Set<string>>();
for (const y of items) for (const x of y.items) if (byId.has(x) && x !== y.name) { if (!referrers.has(x)) referrers.set(x, new Set()); referrers.get(x)!.add(y.name); }
const step = (S: Set<string>) => { const o = new Set(S); for (const x of S) for (const y of referrers.get(x) ?? []) o.add(y); return o; };
const closure = (x: string) => { const o = new Set([x]), q = [x]; while (q.length) { const k = q.pop()!; for (const y of referrers.get(k) ?? []) if (!o.has(y)) { o.add(y); q.push(y); } } return o; };

const filesOf = new Map<string, string[]>();
let totalLinks = 0; const linkKinds: Record<string, number> = {};
for (const [f, ls] of Object.entries<any[]>(codeLinks)) for (const l of ls) {
  totalLinks++; inc(linkKinds, byId.get(l.id)?.kind ?? "notInBundle");
  if (!filesOf.has(l.id)) filesOf.set(l.id, []); filesOf.get(l.id)!.push(f);
}
const measure = (S: Set<string>) => { let links = 0; const files = new Set<string>(); for (const x of S) for (const f of filesOf.get(x) ?? []) { links++; files.add(f); } return { links, files: files.size }; };

const todayById = new Map(today.map((r) => [r.id, r]));
const rows = items.map((x) => {
  const S0 = new Set([x.name]), S1 = step(S0), S2 = step(S1), Sall = closure(x.name);
  const t = todayById.get(x.name); if (!t) throw new Error("no today row " + x.name);
  return { id: x.name, kind: x.kind, sets: { S0, S1, S2, Sall }, m: { S0: measure(S0), S1: measure(S1), S2: measure(S2), Sall: measure(Sall) }, todayFiles: new Set<string>(t.files).size };
});
const L = ["S0", "S1", "S2", "Sall"] as const;
const b1 = {
  items: rows.length, codeLinks: totalLinks, codeLinkRequirementKinds: linkKinds, codeFiles: Object.keys(codeLinks).length,
  links: Object.fromEntries(L.map((k) => [k, stats(rows.map((r) => r.m[k].links))])),
  files: Object.fromEntries(L.map((k) => [k, stats(rows.map((r) => r.m[k].files))])),
  todayFiles: stats(rows.map((r) => r.todayFiles)),
  setSize: Object.fromEntries((["S1", "S2", "Sall"] as const).map((k) => [k, stats(rows.map((r) => r.sets[k].size), false)])),
  method: "a code link is one (file, requirement) entry of codelinks.json; sets count X itself; links between items are the item-ID links of an item's text; p90 nearest rank",
};

const namers = new Map<string, Set<string>>(), itemNamers = new Map<string, Set<string>>();
const otherKinds: Record<string, number> = {}; let unknownTargets = 0;
for (const p of P) {
  const ids = new Set(p.kind === "issue" ? [...p.items, ...p.affects] : p.items);
  for (const x of ids) {
    if (!byId.has(x)) { unknownTargets++; continue; }
    if (![...ITEM, "usecase", "issue"].includes(p.kind)) { inc(otherKinds, p.kind); continue; }
    if (ITEM.includes(p.kind) && x === p.name) continue;
    if (!namers.has(x)) namers.set(x, new Set()); namers.get(x)!.add(p.key);
    if (ITEM.includes(p.kind)) { if (!itemNamers.has(x)) itemNamers.set(x, new Set()); itemNamers.get(x)!.add(p.key); }
  }
}
const per = (pred: (x: typeof items[number]) => boolean) => Object.fromEntries(ITEM.map((k) => [k, items.filter((x) => x.kind === k && pred(x)).length]));
const unnamed = (k: string) => items.filter((x) => x.kind === k && !namers.get(x.name)?.size).sort((a, b) => a.doc.localeCompare(b.doc) || (a.title ?? "").localeCompare(b.title ?? "")).map((x) => id8(x.name) + " " + x.doc + " " + x.title);
const b2 = {
  itemsPerKind: per(() => true),
  namedByNoOtherPart: per((x) => !namers.get(x.name)?.size),
  decisionsNamedByNoOtherPart: unnamed("decision"),
  rulesNamedByNoOtherPart: unnamed("rule"),
  namedByNoOtherItem: per((x) => !itemNamers.get(x.name)?.size),
  method: { partsCounted: "other items' text links, use case links, Open issues bullet text links and Affects; a part counts once", notCountedLinksFromOtherKinds: otherKinds, linksToIdsNotInBundle: unknownTargets },
};

mkdirSync(R5 + "/data", { recursive: true });
writeFileSync(R5 + "/data/census2.json", JSON.stringify({ b1, b2 }, null, 1) + "\n");
console.log(JSON.stringify({ b1, b2 }));
