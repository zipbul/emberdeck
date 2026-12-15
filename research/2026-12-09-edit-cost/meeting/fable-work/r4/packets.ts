// packets.ts: the closed inputs of the round 4 pilot.  usage: bun packets.ts <repo> <codelinks.json> <seeds.json> <out dir>
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { readBundle } from "./parts.ts";
import { state } from "./model.ts";
const [repo, seedsPath, out] = [Bun.argv[2], Bun.argv[4], Bun.argv[5]];
mkdirSync(out, { recursive: true });
const seeds: any[] = JSON.parse(readFileSync(seedsPath, "utf8")); const main = readBundle(repo);
const apply = (t: Record<string, string>, edits: any[]) => { const x = { ...t }; for (const e of edits) { if (!x[e.file].includes(e.old)) throw new Error("no " + e.old.slice(0, 30)); x[e.file] = x[e.file].replace(e.old, e.new); } return x; };
const seed = (id: string) => seeds.find((s) => s.id === id).edits.filter((e: any) => e.file.startsWith("docs/"));
const reproOld = "  configuration](declarations.md#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9) or [Write records only inside the\n";
const reproNew = "  configuration](declarations.md#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9), [Fail on an unreadable\n  scan](declarations.md#dd46ac72-361a-4b1a-b5e0-959af7039cec), [Name documents and files by\n  path](../trust/confirmation.md#bf70ea66-5ce2-43f0-826c-aadc52212bf2) or [Write records only inside the\n";
const S0 = state(main);
const show = (p: any) => p.doc.replace("docs/", "") + " · " + p.kind + (p.title ? " · " + p.title : "") + (["rule", "decision", "requirement"].includes(p.kind) ? " · " + p.name.slice(0, 8) : "");
// ---- scan packets
const scanDuty = [
  "You are one of several independent judges. Your whole input is this packet; use nothing else (no files, no tools, no memory of the product).",
  "",
  "The packet holds one change to a specification, the changed part before and after, and then every other part of the specification, each under a handle such as P123.",
  "",
  "Duty: read every part, and report each part that the change bears on, in exactly one of these relations:",
  "- conflict: the part, as it reads, and the changed part, as it now reads, state or oblige incompatible things for some case, alone or together with other parts (name them);",
  "- stale: the part says something that held of the old text of the changed part and does not hold of the new text: a restatement, a summary, an example, a count, a step, a definition, a reason;",
  "- exception: the part and the changed part, as it now reads, apply to one case with different outcomes, and neither Statement excludes the other's case by a reference to it;",
  "- depends: the part does not reference the changed part, the changed part does not reference it, and yet a change of one could make the other wrong.",
  "Report under 'uncovered' each case that the old text covered and that no part covers now.",
  "Do not report a part because it references the changed part or shares words with it; report it only when one of the relations holds, and only for what this change causes or leaves standing between the changed part and that part. Faults between two other parts are not your duty.",
  "",
  "Reply with one JSON object and nothing else:",
  '{"reports":[{"handle":"P123","relation":"conflict|stale|exception|depends","quote":"<words copied from the part>","why":"<one sentence>"}],"uncovered":["<one sentence each>"],"read":"<the handle of the last part you read>"}',
].join("\n");
const scan = (name: string, before: Record<string, string>, after: Record<string, string>) => {
  const b = state(before), a = state(after); const changed = a.sem.filter((p) => b.norms.get(p.key) !== p.norm);
  const others = a.sem.filter((p) => !changed.includes(p)); const map: Record<string, any> = {};
  let s = "# Scan packet\n\n" + scanDuty + "\n\n# The change\n\n";
  for (const p of changed) { const o = b.byKey.get(p.key); s += "## Changed part: " + show(p) + "\n\n### Before\n\n" + (o ? o.text : "(new)") + "\n\n### After\n\n" + p.text + "\n\n"; }
  s += "# Every other part (" + others.length + ")\n\n";
  others.forEach((p, i) => { const h = "P" + String(i + 1).padStart(3, "0"); map[h] = { key: p.key, kind: p.kind, id: p.name, title: p.title }; s += "## " + h + " · " + show(p) + "\n\n" + p.text + "\n\n"; });
  writeFileSync(out + "/S-" + name + ".md", s); writeFileSync(out + "/S-" + name + ".map.json", JSON.stringify({ changed: changed.map((p) => p.key), map }));
  return { name, bytes: Buffer.byteLength(s), parts: others.length };
};
const r: any[] = [];
r.push(scan("repro", apply(main, [{ file: "docs/code-linkage/code-review.md", old: reproNew, new: reproOld }]), main));
r.push(scan("s3", main, apply(main, seed("s3"))));
r.push(scan("s1", main, apply(main, seed("s1"))));
// ---- triage packet
const st = (id: string) => S0.item.get([...S0.item.keys()].find((k) => k.startsWith(id))!)!;
const T: { id: string; expect: string; before: string; after: string }[] = [];
for (const id of ["bf185aa7", "de1a6a06", "6cc2f9db", "f175cf47", "1cffc6ad", "105b6ba6"]) { const p = st(id); T.push({ id: "indeed-" + id, expect: "same", before: p.statement!, after: p.statement!.replace("- Statement: ", "- Statement: Indeed ") }); }
const viaSeed = (sid: string, expect: string) => { const a = apply(main, seed(sid)); const sa = state(a); const ch = sa.sem.filter((p) => S0.norms.get(p.key) !== p.norm)[0]; T.push({ id: sid, expect, before: S0.byKey.get(ch.key)!.text, after: ch.text }); };
viaSeed("c2", "same"); viaSeed("c3", "same"); viaSeed("s1", "changed"); viaSeed("s2", "changed"); viaSeed("s4", "changed"); viaSeed("s5", "changed");
{ const p = st("bf185aa7"); T.push({ id: "repro", expect: "changed", before: p.statement!.replace(reproNew, reproOld), after: p.statement! }); }
const hand = (id: string, name: string, expect: string, a: string, b: string) => { const p = st(id); if (!p.statement!.includes(a)) throw new Error("hand " + name); T.push({ id: name, expect, before: p.statement!, after: p.statement!.replace(a, b) }); };
hand("cef27c49", "modal", "changed", "and MUST then exit 2", "and SHOULD then exit 2");
hand("dd46ac72", "rephrase", "same", "The product MUST exit 2, with a reason on standard error naming the path at fault,", "The product MUST exit with status 2, and name the path at fault in a reason on standard error,");
hand("23831160", "added-case", "changed", "when the token differs,", "when the token is absent or differs,");
hand("1cffc6ad", "scope-word", "changed", "a file that `install` creates", "a file that `install` creates or replaces");
const order = [8, 0, 12, 6, 14, 3, 9, 15, 1, 16, 7, 10, 4, 13, 2, 11, 5];
const Ts = order.map((i) => T[i]);
let ts = "# Triage packet\n\nYou are one of several independent judges. Your whole input is this packet; use nothing else (no files, no tools).\n\nEach case below gives the text of one part of a specification before and after an edit. For each case answer one question: does the new text oblige, permit, define or state anything different from the old text, for any reader?\n\nAnswer same only when every obligation, condition, exception, actor, value, order of steps, reference and cited source is unchanged, and only wording, spelling, capitalisation, line breaks or emphasis differ. Otherwise answer changed and say in one line what changed. When in doubt answer changed.\n\nReply with one JSON array and nothing else: [{\"case\":1,\"verdict\":\"same|changed\",\"what\":\"<one line, empty for same>\"}]\n\n";
Ts.forEach((c, i) => { ts += "## Case " + (i + 1) + "\n\n### Before\n\n" + c.before + "\n\n### After\n\n" + c.after + "\n\n"; });
writeFileSync(out + "/T.md", ts); writeFileSync(out + "/T.map.json", JSON.stringify(Ts.map((c, i) => ({ case: i + 1, id: c.id, expect: c.expect }))));
// ---- pair packets (rule 8a) and term packets (rule 2)
const terms = S0.sem.filter((p) => p.kind === "term");
const withTerms = (ps: any[]) => { const ks = new Set(ps.flatMap((p) => p.terms)); return terms.filter((t) => ks.has(t.doc + "#" + t.name)); };
const pairs: [string, string, string][] = [["23831160", "cef27c49", "disputed in the reproduction"], ["bf185aa7", "cef27c49", "control: excluded by reference"], ["105b6ba6", "552a6ebb", "the same pattern for documents"], ["1cffc6ad", "cef27c49", "control: no common case"], ["23831160", "dd46ac72", "disputed in the reproduction"], ["105b6ba6", "bf70ea66", "the same pattern for documents"]];
let ps = "# Pair packet (rule 8a)\n\nYou are one of several independent judges. Your whole input is this packet; use nothing else (no files, no tools, no knowledge of how the product is built).\n\nRule 8a of the specification's format: \"When one requirement makes an exception to another, the general requirement's Statement excludes the exception's case and references the requirement that covers it; no two Statements may oblige contradicting outcomes for the same case.\"\n\nEach pair below gives two requirements, and the definitions of the terms they link. For each pair, judge from the two Statements alone (a Rationale explains; it does not oblige):\n1. Is there a concrete case, one invocation in one state, to which both Statements apply?\n2. If so, do they oblige different observable outcomes for it, such as different exit statuses?\n3. If so, does either Statement exclude the other's case and reference the other requirement?\nDo not assume an order of checks, or a precedence, that neither Statement states.\n\nVerdict, one of: no-common-case; same-outcome; excluded (a common case with different outcomes, and one Statement excludes it by reference to the other); fault (a common case with different outcomes that neither Statement excludes).\n\nReply with one JSON array and nothing else: [{\"pair\":1,\"verdict\":\"no-common-case|same-outcome|excluded|fault\",\"case\":\"<the common case, or empty>\",\"why\":\"<one sentence>\"}]\n\n";
pairs.forEach(([a, b], i) => { const A = st(a), B = st(b); ps += "## Pair " + (i + 1) + "\n\n### Requirement " + A.name.slice(0, 8) + " (" + A.doc.replace("docs/", "") + ")\n\n" + A.text + "\n\n### Requirement " + B.name.slice(0, 8) + " (" + B.doc.replace("docs/", "") + ")\n\n" + B.text + "\n\n### Definitions of the terms they link\n\n" + withTerms([A, B]).map((t) => t.text).join("\n") + "\n\n"; });
writeFileSync(out + "/P.md", ps); writeFileSync(out + "/P.map.json", JSON.stringify(pairs.map(([a, b, note], i) => ({ pair: i + 1, a, b, note }))));
const termList = terms.map((t) => t.text).join("\n");
const u2: { id: string; note: string; text: string }[] = [
  { id: "1cffc6ad", note: "disputed in the reproduction: setting", text: st("1cffc6ad").text },
  { id: "dd46ac72", note: "control: as on main", text: st("dd46ac72").text },
  { id: "23831160-cut", note: "control: the term link of finding removed by hand", text: st("23831160").text.replace("[finding](../validation/validation.md#term:finding)", "finding") },
];
if (u2[2].text === st("23831160").text) throw new Error("u2 control");
let us = "# Term packet (rule 2)\n\nYou are one of several independent judges. Your whole input is this packet; use nothing else (no files, no tools).\n\nRule 2 of the specification's format: \"A term link marks a term a text uses. [...] Each item [...] links every term it uses at least once.\" A term link is a Markdown link whose destination ends in #term:<key>; one link anywhere in the item is enough for that term.\n\nBelow are the " + terms.length + " terms the specification defines, then " + u2.length + " items. For each item list every defined term that its text uses in the defined sense, in any grammatical form or shortened form, and say for each whether the item links it. A word that is used in its ordinary sense and not in the defined one is not a use.\n\nReply with one JSON array and nothing else: [{\"item\":1,\"uses\":[{\"term\":\"<label>\",\"linked\":true|false,\"quote\":\"<the words that use it>\"}]}]\n\n## The defined terms\n\n" + termList + "\n\n";
u2.forEach((c, i) => { us += "## Item " + (i + 1) + "\n\n" + c.text + "\n\n"; });
writeFileSync(out + "/U.md", us); writeFileSync(out + "/U.map.json", JSON.stringify(u2.map((c, i) => ({ item: i + 1, id: c.id, note: c.note }))));
console.log(JSON.stringify({ scans: r, T: { cases: Ts.length, bytes: Buffer.byteLength(ts) }, P: { pairs: pairs.length, bytes: Buffer.byteLength(ps) }, U: { items: u2.length, bytes: Buffer.byteLength(us) } }));
