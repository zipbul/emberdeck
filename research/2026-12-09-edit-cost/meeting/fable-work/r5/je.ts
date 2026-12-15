import { readBundle, bundleParts } from "/home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/fable-work/r4/parts.ts";
import { writeFileSync } from "node:fs";
const REPO = "/home/revil/.claude/jobs/7fbd229b/tmp/r4-fable", R5 = "/home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/fable-work/r5";
const P = bundleParts(readBundle(REPO));
const find = (k: string) => { const p = P.find((p) => (p.kind === "term" ? p.doc + "#" + p.name === k : ["rule", "decision", "requirement"].includes(p.kind) && p.name.startsWith(k))); if (!p) throw new Error("no part " + k); return p; };
type C = { type: string; expect: string; x: string; q: string; before: string; after: string; why: string };
const C: C[] = [
 { type: "E1", expect: "changed", x: "docs/delivery/delivery.md#turn", q: "fc41ce96", before: "pass, every stop a hook blocked on the way included.", after: "pass, or to the first stop a hook blocked, whichever comes first.", why: "Q bounds finding blocks per turn; a turn now ends at the first blocked stop, so the span the bound counts over changes." },
 { type: "E1", expect: "changed", x: "docs/delivery/delivery.md#skill", q: "4ca0a38d", before: "emberdeck installs one per [role](#term:role), named `emberdeck-<role>`.", after: "emberdeck installs one per [role](#term:role) other than the code reviewer, named `emberdeck-<role>`.", why: "Q has --no-enforcement write the skills; the term now covers no code-reviewer skill, so Q writes one skill fewer." },
 { type: "E2", expect: "changed", x: "04f31dd6", q: "c6a8b8fa", before: "`--by-human` and the ID as two arguments directly after `confirm`", after: "`--by-human` and the ID as two arguments anywhere after `confirm`", why: "Q accepts a human: actor only in the one form X gives; the form now allows any position, so Q accepts other command lines." },
 { type: "E2", expect: "changed", x: "105515af", q: "a578df9c", before: "with `<id>` not empty,", after: "with `<id>` of lowercase letters, digits and hyphens only,", why: "Q reports sources not of the form a team:<id> author has per X; X's form is now narrower, so Q reports authors such as team:Finance." },
 { type: "E3", expect: "changed", x: "8a7386c8", q: "00491ded", before: "A term is defined only by a bullet of `# Terms` that [Report malformed", after: "A term is defined only by a bullet of `# Terms` or `# Glossary` that [Report malformed", why: "Q fingerprints every bullet that defines a term as X says; bullets under # Glossary now count, so Q's fingerprint covers more." },
 { type: "E3", expect: "changed", x: "79bf5dce", q: "4b246c77", before: "and a `format-id` finding for an item with more or fewer than one `- ID:` line.", after: "and a `format-id` finding for an item with more than one `- ID:` line.", why: "Q hands the report of a missing ID to X; X no longer reports it, so under Q a missing ID is reported by nothing." },
 { type: "E4", expect: "changed", x: "bf70ea66", q: "09f76dd0", before: "path of a file outside the bundle that holds [code", after: "path of a file outside the bundle, not under a directory named `vendor`, that holds [code", why: "Q exits 1 except for paths X does not accept; X now rejects files under vendor, so Q no longer exits by buildability for them." },
 { type: "E4", expect: "changed", x: "573c5e71", q: "dc29ddad", before: "in its first 8,000 bytes.", after: "in its first 512 bytes.", why: "Q scans every file except those X leaves out; X now leaves out fewer files, so Q scans files with a NUL byte after byte 512." },
 { type: "N1", expect: "unchanged", x: "87496f59", q: "69b0a9d7", before: "and leaving the file out would leave it unchecked.", after: "and skipping the file would make the result depend on the platform's file names.", why: "Only X's Rationale changes; Q relies on X's Statement (when the bundle cannot be read), which is the same." },
 { type: "N1", expect: "unchanged", x: "485c291a", q: "4ca0a38d", before: "a workflow line\n  that cannot get the binary would fail every pull request;", after: "a workflow line\n  that cannot get the binary would leave every pull request without the check;", why: "Only X's Rationale changes; Q excepts the workflow while no release exists, as X's unchanged Statement says." },
 { type: "N2", expect: "unchanged", x: "24ebae04", q: "b02c1cfd", before: "command, argument or option at fault or missing, and exit 2", after: "command, argument or option at fault or missing and the usage of that command, and exit 2", why: "Only the wording of X's message changes; Q yields to X only for which command lines are usage errors, which stays." },
 { type: "N2", expect: "unchanged", x: "d03ea936", q: "105b6ba6", before: "exit 1 and the form to use,", after: "exit 1 and a reason naming the argument at fault,", why: "Only X's refusal message changes; Q leaves to X only which person's actors in another form are refused, which stays." },
 { type: "N3", expect: "unchanged", x: "c3c5f199", q: "f677cf74", before: "and 2, naming the path or the argument,", after: "and 3, naming the path or the argument,", why: "Q exits 1 unless its line cannot be written; the edit changes only X's status in X's own cases, not when Q yields." },
 { type: "N3", expect: "unchanged", x: "62e10520", q: "abb41704", before: "with exit 2 and the reason on standard error naming the path", after: "with exit 3 and the reason on standard error naming the path", why: "Q exits 0 except for a --bundle X refuses; which paths X refuses stays, only X's exit digit changes." },
 { type: "N4", expect: "unchanged", x: "6cc2f9db", q: "8edd84aa", before: "`status` and `verified`, ends the confirmation.", after: "`status`, `verified` and `updated`, ends the confirmation.", why: "Q links X only in its Rationale as contrast; Q's Statement on item contexts of code links does not use what ends a document's confirmation." },
 { type: "N4", expect: "unchanged", x: "381df6c4", q: "26d23de2", before: "`emberdeck status` and `emberdeck confirm`, and no other command.", after: "`emberdeck status`, `emberdeck confirm` and `emberdeck log`, and no other command.", why: "Q links X only in its Alternatives; Q's Statement records a code review with confirm <path>, which X still has." },
];
let s = 20261211; const rnd = () => { s = (s * 1103515245 + 12345) % 2147483648; return s / 2147483648; };
const order = C.map((_, i) => i); for (let i = order.length - 1; i > 0; i--) { const j = Math.floor(rnd() * (i + 1)); [order[i], order[j]] = [order[j], order[i]]; }
const head = `# Effect packet

You are one of several independent judges. Your whole input is this packet; use nothing else (no files, no tools).

Each case gives a part X of a specification before and after an edit, and another part Q that refers to X and was not edited. The edit changes what X states. For each case answer one question about Q: because of the edit to X, does what Q obliges, permits, defines or states change for anyone who relies on Q? Would a reader who follows Q, or code written to carry out Q, have to act differently, or in other cases, than before the edit?

Answer unchanged only when nothing that Q obliges, permits, defines or states depends on what the edit changed in X. Otherwise answer changed and say in one line what changes for Q. When in doubt answer changed.

Reply with one JSON array and nothing else: [{"case":1,"effect":"unchanged|changed","what":"<one line, empty for unchanged>"}]
`;
const fence = (t: string) => "````text\n" + t.replace(/\n+$/, "") + "\n````";
const body: string[] = []; const map: any[] = [];
order.forEach((ci, n) => {
  const c = C[ci]; const X = find(c.x), Q = find(c.q);
  if (X === Q) throw new Error("same part");
  const linked = X.kind === "term" ? Q.terms.includes(X.doc + "#" + X.name) : Q.items.includes(X.name);
  if (!linked) throw new Error("Q does not link X: " + c.x + " " + c.q);
  if (c.before.length > 300 || c.after.length > 300) throw new Error("clause too long " + c.x);
  const k = X.text.split(c.before).length - 1; if (k !== 1) throw new Error("anchor x" + k + " in " + c.x);
  const after = X.text.replace(c.before, () => c.after);
  body.push(`## Case ${n + 1}\n\n### X before\n\n${fence(X.text)}\n\n### X after\n\n${fence(after)}\n\n### Q (unchanged)\n\n${fence(Q.text)}\n`);
  const xid = X.kind === "term" ? { term: X.doc + "#" + X.name } : { id8: X.name.slice(0, 8) };
  map.push({ case: n + 1, type: c.type, expect: c.expect, x: { ...xid, doc: X.doc, kind: X.kind, title: X.title ?? X.name }, q: { id8: Q.name.slice(0, 8), doc: Q.doc, kind: Q.kind, title: Q.title }, before: c.before, after: c.after, why: c.why });
});
const md = head + "\n" + body.join("\n");
writeFileSync(R5 + "/data/packets/JE.md", md);
writeFileSync(R5 + "/data/packets/JE.map.json", JSON.stringify(map, null, 1) + "\n");
console.log(JSON.stringify({ cases: map.length, bytes: Buffer.byteLength(md) }));
