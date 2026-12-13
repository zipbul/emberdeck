# The cost of an edit: review exactly what an edit can make wrong

Blind answer, written 2026-12-13 from `docs/` and `src/` at 7ba61c8, without reading `research/`.

## Answer in short

Record a review as **judgments on parts**, each bound to the fingerprints of exactly what it read, in place of one
confirmation per document bound to the whole closure. After an edit, re-open only the judgments whose inputs changed,
and let the reviewer of a changed part say whether its **meaning** changed: when it did not, nothing behind it re-opens.
The documents get no new field; the method uses the references, term links, `Affects:` and `Parents` that format v16
already requires.

- One reworded sentence: 1 part reviewed (median 0.7 KB) instead of 15 documents (361 KB) and a median of 8 code files.
- One real change of an item: that part, its direct referrers (median 2), one read of the bundle's Statements for
  conflicts with that part only, and the files that declare it (median 3).
- "Exactly, no more and no less" is not reachable by any tool: which text an edit makes wrong is a question of meaning.
  The method is **safe** (misses nothing a whole review would find, under the assumptions below) and as **precise** as
  the declared links allow.

## How a review is recorded today

- One record per document (`.emberdeck/record/<doc>.json`), written by `emberdeck confirm`. It binds the fingerprint of
  the document, of every document of its closure and of the bundle's term definitions (decision `6cc2f9db`, condition
  A1/A2 in `docs/trust/trust-conditions.md`).
- Any changed byte in that content, other than the exact `status` and `verified` lines, ends the confirmation. In
  this bundle every document reaches every other, so one word ends all 15 (Open issue of `docs/trust/trust.md`).
- `emberdeck status` already names the changed parts and flags the items that reference a changed item, but "they point
  the review at the change and do not narrow it" (`docs/trust/change-impact.md`).
- A code review is already narrower: one record per file, bound to the item context of each declared requirement, at any
  depth (`docs/code-linkage/code-linkage.md`, decision `8edd84aa`). One word in a Statement still re-opens a median of
  8 and at most 46 of 66 files (`TODO.md`).

So the parts, their fingerprints and the reference graph exist. What is missing is a record finer than the document,
and a way to stop a change from travelling when it changed nothing.

## What other fields do

| Field | Mechanism | What it gives this problem | Source |
|---|---|---|---|
| Build systems | A task is re-run only if the hashes of the inputs it read differ from its recorded trace. **Early cutoff**: if a re-run task gives the same output, its dependents are not re-run. | Bind each judgment to what it read; stop when the result is unchanged. | Mokhov, Mitchell, Peyton Jones, *Build systems à la carte*, ICFP 2018, https://doi.org/10.1145/3236774 [a] |
| Incremental compilers | rustc's red-green algorithm: a query is green if all it read is green; if an input is red it is re-executed and still marked green when its result hash is unchanged. Salsa calls this backdating. | The same cutoff, proven at scale on a dependency graph recorded per result. | https://rustc-dev-guide.rust-lang.org/queries/incremental-compilation.html [f]; https://salsa-rs.github.io/salsa/reference/algorithm.html [f] |
| Separate compilation | Recompile a unit only if a declaration it actually uses changed, not when the file it imports changed. | Dependents bind the part they use, not the document that holds it. | Tichy, *Smart recompilation*, TOPLAS 1986, https://doi.org/10.1145/5956.5959 [a] |
| TypeScript | `assumeChangesOnlyAffectDirectDependencies`: recheck only changed files and their direct importers; documented as "fast & loose", needing an occasional full build. | One hop without a changed/unchanged signal is unsafe. One hop is safe only when each hop decides whether to continue. | https://www.typescriptlang.org/tsconfig/assumeChangesOnlyAffectDirectDependencies.html [f] |
| Regression test selection | A **safe** technique selects every test that can show a different result; safety is achievable, precision (selecting only those) is not in general. Ekstazi records per test the files it read and their checksums and wins by cheap, coarse dependencies. | The honest target is safe and cheap, not exact. Count the cost of finding the set, not only of reviewing it. | Rothermel, Harrold, TOSEM 1997, https://doi.org/10.1145/248233.248262 [a]; Gligoric, Eloussi, Marinov, ISSTA 2015, https://doi.org/10.1145/2771783.2771784 [a] |
| Requirements tools | DOORS marks a link **suspect** when the object at its other end changes; a person clears it after looking. Suspicion travels one link; it travels further only if the person then changes the linked object. | One-hop propagation plus a human cutoff is the industry norm for linked prose. | IBM DOORS 9.7.1, "Suspect links and changed objects", https://www.ibm.com/docs/en/engineering-lifecycle-management-suite/doors/9.7.1?topic=data-suspect-links-changed-objects [b] |
| Safety cases | A change is expressed as a challenge to elements of the argument; the damage is followed along the argument's links until an element is judged undamaged, then the argument is repaired. | The reviewer, not the tool, decides where damage stops; the structure only says where to look next. | Kelly, McDermid, *A Systematic Approach to Safety Case Maintenance*, SAFECOMP 1999, https://doi.org/10.1007/3-540-48249-0_2 [a] |
| Truth maintenance | Each belief stores its justification, the beliefs it rests on; a retraction revisits only the beliefs whose justification holds the retracted one. | Store the support set per judgment, not per document. | Doyle, *A Truth Maintenance System*, Artificial Intelligence 1979, https://doi.org/10.1016/0004-3702(79)90008-0 [a] |
| Code review | Gerrit copies a vote to a new patch set when the change kind cannot have made it wrong (`NO_CODE_CHANGE`, `TRIVIAL_REBASE`); other votes are outdated. | Classify an edit mechanically and keep approvals for the classes that cannot matter. | https://gerrit-review.googlesource.com/Documentation/config-labels.html [f] |

[f] page fetched and read on 2026-12-13. [a] the publisher's page refused the fetch; identity confirmed by search (and
for the first by Microsoft Research's page), content stated from my knowledge of the paper. [b] found by search; the
page body did not load, content stated from my knowledge of the product. Check [a] and [b] before citing them in a
document.

All of them reduce to four moves: small fingerprinted units; a recorded support set per result; a cutoff when a
re-examined unit is unchanged; safety chosen over exactness, with a full run kept as the backstop.

## Why the set is what it is

Everything a confirmation attests (`src/instructions/norm/confirmation.md`) is a property of one part, of two linked
parts, or of a part against the rest of the bundle. A property can turn false only if a part it reads changed meaning.
So after an edit the review owes exactly the properties whose support holds a part that changed meaning:

| Judgment | What it attests | Reads | Re-opens when |
|---|---|---|---|
| **Local** of part P | Rules 4, 5, 7, 8 on P; each cited claim is supported by its source | P, the footnote and link definitions it uses | P's bytes change |
| **Link** P→Q, one per reference, term link, `Affects:` name and parent; each part also links its document's Purpose | P agrees with Q: rules 6, 8a, 8b, 14, a use case step against its requirement, a term's use against its definition, scope | P and Q | P's bytes change, or Q's meaning changes |
| **Sweep** of P | P contradicts no part it does not link, references every item whose change could make it wrong, links every term it uses, leaves no case uncovered (rule 2, rule 15's last clauses, "contradicts no item") | P against every part in today's scope: the closure of P's document and the documents that reach it | P's meaning changes |

A conflict among parts none of which changed meaning existed before the edit, so it is not something the edit made
wrong. That is the whole argument, and it also covers conflicts among three or more parts: at least one of them changed,
and its sweep reads the others.

## The method, step by step

1. **Parts stay as they are** (`docs/trust/change-impact.md`, "Parts cover every byte"). Add no field to any document.
2. **Fingerprint parts so that edits which cannot change meaning change nothing.** Leave out of a part's fingerprint:
   line wrapping and white space inside a paragraph; the text of a reference (the ID names the item, and the tool keeps
   the text equal to the title); the path form of a link (bind the resolved target). Renaming an item then re-opens no
   referrer. No judgment is involved, so no trust is spent.
3. **Give each part two versions in the record**: its fingerprint, and its **meaning version**, the fingerprint it had
   when a review last found its meaning changed. Dependents bind the meaning version. Nothing in the document shows it.
4. **Record judgments, not documents.** One record file per document as today (parallel confirms still do not
   conflict), holding per part its Local, Link and Sweep judgments, each with the versions it read, the actor and the
   time. A code record binds the meaning versions of the declared requirement and of what it links.
5. **`emberdeck status` prints the worklist**, computed, never chosen by the agent:
   - each edited part with its earlier text beside it (kept per recorded version, as the part lists are), for its Local
     judgment;
   - each Link judgment whose target's meaning version moved;
   - one Sweep for the set of parts whose meaning changed, with the text it must be read against.
6. **The reviewer returns one bit per reviewed part: did its meaning change?**
   - An edited part: *same* (typo, rewording, added citation) or *changed*. Default *changed*.
   - An unedited part whose Link re-opened: *holds, same meaning*; *holds, but now means something else* (it says "the
     period of [C]" and C went from 14 to 30 days); or *no longer holds*, which the agent repairs by an edit.
   - *Same* is the cutoff: the meaning version stays and nothing behind the part re-opens. *Changed* moves the meaning
     version, which re-opens the part's referrers, the Sweep and the code links. With every answer left at the default
     the review is the transitive one of today's item context, so the bit can only remove work the reviewer judged
     unnecessary.
7. **Iterate to a fixed point on one snapshot.** Each part's meaning version moves at most once per change set, so the
   loop ends even where references form a cycle.
8. **`emberdeck confirm` records the verdicts** against the token of the worklist it was shown. `status` and `verified`
   of a document are derived: a document is confirmed when every judgment of its parts is current. Only the documents
   that hold a re-opened judgment go to draft. Three commands stay three.
9. **Merges.** A Sweep binds the part-list versions it read. After a merge the tool re-opens, for each part whose
   meaning changed on one side, the Sweep against only the parts whose meaning changed on the other. Link judgments
   re-open by their fingerprints with no extra rule.
10. **Migration without a review.** A confirmation of today's schema attests every judgment of its document at the
    version it names, so `install` can write the new records from the old ones. This reverses "One record schema"
    (`2a51ef9c`) for this one step; without it the switch costs one full review of 15 documents and 66 files.
11. **Keep the whole review as an explicit command option**, for a change of the format's rules (which can make any part
    wrong and re-opens everything, by necessity) and as an audit the owner may run at will.

Example. `trust.md` decision "One record per document": "atomic replacement" is reworded to "an atomic replace".
Today: 15 documents to draft, 15 reviews, code links of every requirement that reaches it. Proposed: step 2 does not
catch it (words changed), status prints the old and new text, the reviewer answers *same*, `trust.md` is confirmed
again; no other document and no file is touched.

## What it guarantees

Under three assumptions, each of which today's design also makes or implies: the last state was fully reviewed; a
reviewer's judgment on what it is shown is right; the format's rules did not change.

- **Nothing less.** Every defect a full review of every document would find after the edit, and that the edit caused,
  is in the worklist. Proof sketch: the table above lists every attested property with its support, and every property
  whose support holds a meaning-changed part is re-opened.
- **Nothing more, up to the links.** No judgment re-opens unless something it read changed. A referrer of a changed part
  is asked even when the change does not concern it; that costs one cheap *same* answer and stops there.
- **No heavier documents.** No new field, marker or section.
- **Never worse than today.** With all verdicts left at the default the worklist is a subset of today's.

## What it cannot guarantee

- **The exact minimum.** Whether a sentence is made wrong by another is not decidable; regression test selection
  reached the same limit and settled for safe (Rothermel and Harrold). The Sweep still reads text that turns out
  unrelated; only narrowing it by a heuristic (shared terms, same domain, retrieval) would cut that, and every such
  heuristic gives up "nothing less". The owner's order, strictness first, says not to.
- **A wrong *same* verdict.** It is the one new place where an error hides a needed review. It is made on a diff of one
  part, the easiest judgment in the whole process, and it is recorded with its actor, but it is trusted. Step 2's
  mechanical classes carry no such risk.
- **Defects that were already there.** Today every edit buys an accidental second look at all 15 documents. That
  redundancy goes; step 11 keeps it available on purpose. TypeScript documents the same trade for its narrowed mode.
- **A dependency nobody wrote.** A term used without a term link, or an item that should reference another and does
  not, is found by the Sweep of the part that changes, not earlier. This is today's limit for code links too
  (`code-linkage.md`, Consequences of `8edd84aa`).
- **Sources and code.** That a source still says the same, and that code conforms, stay outside, as today.

## Expected cost

Measured on this bundle at 7ba61c8 with a throwaway script (my own parse; counts differ slightly from the tool's:
270 items, 361 parts without footnotes, frontmatter and skeleton; 80 files under `src` and `tests` hold a declaration).

| One edit | Today | Proposed |
|---|---|---|
| White space, re-wrap, renamed title | 15 documents, 361 KB, every rule on every item; code files re-opened | Nothing (step 2) |
| Rewording, typo, added source | Same | 1 part, median 0.7 KB (p90 1.6 KB) plus its earlier text; 0 files |
| Real change of one item | Same; median 8, mean 11.9, max 46 of 66 files | 1 Local; its own links (median 1, mean 1.5); its direct referrers (median 2, mean 2.2, p90 5, max 32), one answer each; one Sweep reading at most 112 KB of Statements, 143 KB with terms and Open issues, 179 KB with use cases, judged for the changed part only; the files that declare it (median 3, mean 3.7, max 19), plus those of referrers answered *changed* (with all of them: median 4, mean 5.3, max 23) |
| Several changes at once | Same | Local and Link per part; one Sweep shared by the set |

- The Sweep is the floor for a real change: about half of the bundle read once, against 15 whole-document reviews now.
  It grows with the bundle, linearly; everything else grows with the links of the edited part.
- Records: about three judgments per part; for 502 parts on the order of 100 KB, beside 74 KB of part lists today, plus
  the earlier text of each part for the versions the records name.
- Building it: a new record schema, the meaning version, the worklist in `status`, verdicts in `confirm`, derived
  `status`/`verified`, the migration, and the documents of the Trust domain rewritten first (A1, A2, B1 to B3,
  `6cc2f9db`, `2a51ef9c`). This is the real price: the trust model becomes harder to explain than "any change ends it".

## Order of adoption, by risk

1. Step 2 alone: mechanical, no change to the trust model, removes the re-wrap and rename cases.
2. Judgments per part with every verdict fixed at *changed*: safe by fingerprints alone; one word then costs one Local,
   the transitive referrers and one Sweep.
3. The *same* verdict: the large saving, and the one step that spends trust. Decide it last, with the owner.
