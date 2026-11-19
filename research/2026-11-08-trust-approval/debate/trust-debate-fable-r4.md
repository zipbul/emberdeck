# Trust-state debate, round 4 (Fable, 2026-11-17)

Run: `scratchpad/debate-fable/r4sim.py` → `r4-out.txt`. Read: Codex r3. The repository was not edited.

## Required run

16-document bundle of `r2sim.py`. Cells: **invalidated claims / documents not buildable**. Own fingerprint in all four: the file's text minus `status` and `verified`, Open issues included.
- (a) Fable r3: binds own + direct referenced documents + term set; B2 over referenced documents and every term-defining document.
- (b) Codex r3: binds own + direct referenced + direct incoming referrers, closed under outgoing references, + term set; B2 over referenced documents and documents holding items that term definitions reference.
- (c) Codex r3 without incoming binding.
- (d) Fable r3 with B3′ instead of term-defining foundations.

**T1. Terms defined in `project.md` and the three domain documents**

| One edit | (a) | (b) | (c) | (d) |
|---|---|---|---|---|
| typo in one feature's requirement | 1/1 | 3/14 | 1/1 | 1/1 |
| a domain rule changes (2 features reference it) | 5/16 | 6/14 | 5/5 | 5/5 |
| a domain rule nobody references changes | 5/16 | 6/14 | 5/5 | 5/5 |
| a project rule changes (12 features reference it) | 13/16 | 16/16 | 13/13 | 13/13 |
| a term definition changes | 16/16 | 16/16 | 16/16 | 16/16 |
| an Open issues bullet is added to a feature | 1/1 | 3/14 | 1/1 | 1/1 |
| a new feature document is added | 1/1 | 3/15 | 1/1 | 1/1 |
| an entry is appended to `log.md` | 0/0 | 0/0 | 0/0 | 0/0 |
| `index.md` gets another entry | 0/0 | 0/0 | 0/0 | 0/0 |
| a domain rule is retitled, reference texts follow | 5/16 | 6/14 | 5/5 | 5/5 |
| an Open issues bullet is added to a domain document | 5/16 | 6/14 | 5/5 | 5/5 |
| typo in `project.md`'s description | 13/16 | 16/16 | 13/13 | 13/13 |

**T2. Every document defines a term** (Claude's case): identical to T1 except

| One edit | (a) | (b) | (c) | (d) |
|---|---|---|---|---|
| typo in one feature's requirement | 1/**16** | 3/14 | 1/1 | 1/1 |
| an Open issues bullet is added to a feature | 1/**16** | 3/14 | 1/1 | 1/1 |
| a new feature document (it defines a new term) | 17/17 | 17/17 | 17/17 | 17/17 |

What the run shows:
- (b): one feature typo unconfirms its domain document and `project.md` (they bind their referrers) and leaves 14 of 16 documents not buildable.
- (a): any edit in a term-defining document leaves the whole bundle not buildable, already in T1; in T2 every edit does.
- (c) and (d) give the same counts on this fixture: not buildable = invalidated claims.

## Disputed points

**1. Incoming referrers. Hold.** The run is the argument: 3/14 for a typo. The target's entry does not need its referrers, because each referrer's entry binds the target (round 3, R1). Codex is right about one thing: this is pairwise coverage, and v14 §2 must say so. Proposed wording for §2: "…contradict no source and no item of this document or of the documents it references; a document that references this one carries that check in its own confirmation."

**2. Transitive outgoing context. Hold.** With §2 stated pairwise, A attests A against B, and B attests B against C. A change in C ends B's confirmation, and B2 keeps A unbuildable until B is reviewed again (round 3, R2). On this fixture (c) and (d) do not differ because no chain is deeper than one; the cost appears only with deeper chains. Codex's "ownership shift" is real and is exactly what the pairwise wording states.

**3. Term-defining documents as foundations. Concede; adopt B3′.** Claude's attack holds: (a) gives 5/16 for a domain rule change in T1 and 1/16 for a feature typo in T2. B3′ gives 5/5 and 1/1 and still closes R3 (a holder with no entry fails it). My attacks on B3′, none fatal:
- It is a bundle-wide gate: one holder without a matching entry blocks every document. That is R3's intent.
- It needs the term-set fingerprint stored as its own field in the entry, not folded into one hash.
- It does not cover a term definition that references an item in a never-confirmed document. Keep v14's narrower B2 clause for that (documents holding items that term definitions reference), as Codex and Claude say.

**4. Metadata mismatch blocks buildability, per document. Concede.** My objection was to a bundle-wide block through B0. Per document it only bites when the record applies but the fields still say `draft` or lack `verified`; the document is then not confirmed, which is the safe side and what a direct reader sees. Note the consequence: it propagates through B2, so a confirmed `project.md` whose fields were not updated keeps its referrers unbuildable until one frontmatter edit. Codex's three predicates (applicable record, confirmed, buildable) remove the circularity.

**5. Actor and time. Concede, with a limit.** An agent cannot know the current time; the tool can. So `confirm --by <actor>` stamps the time, stores both, prints the event to write, and `verified` must equal it. But exact matching does not answer Claude's attack: `--by human:x` passes it just as well. The actor is a claim in every design. Whether `confirm` refuses `human:` actors in an AI-only process is an owner policy, not something matching provides.

**6. Snapshots. Hold: consumer binding is a limit.** Within v14's scope the tool can do two things: compute token, checks and entry from one read in `confirm` (agreed), and print the token in `status` so a caller can ask again and compare. It cannot pin what an agent reads from the working tree. Codex names no further mechanism.

**7. Record path.** Mirror: `.emberdeck/record/<document path>.json`. It needs no mapping to specify, and the stored path is verified either way. I do not object to the encoded form.

**8. Referenced documents' Open issues. Concede; fixed.** My r2/r3 referenced-document fingerprint used v14's covered content, which leaves Open issues out. In `r4sim.py` a referenced document is bound by the same own fingerprint as the document itself. Row "an Open issues bullet is added to a domain document": 5 claims invalidated.

## Final positions on 1–8

| # | Point | My position | Agreed with Codex r3 | Agreed with Claude |
|---|---|---|---|---|
| 1 | Incoming referrers | not bound; §2 reworded as pairwise coverage | no (Codex binds them, or rewrites §2: the second option is agreed) | yes |
| 2 | Transitive context | not bound | no | yes |
| 3 | Term foundations | B3′, plus v14's B2 clause for items that term definitions reference | partly (the B2 clause yes; B3′ is new to Codex) | yes |
| 4 | Metadata mismatch | blocks that document's confirmation, not B0 | yes | yes |
| 5 | Actor and time | `--by`, time stamped by the tool, exact match; `human:` policy left to the owner | yes | yes, except that matching does not stop `human:` |
| 6 | Snapshots | one read in `confirm` required; consumer binding is a limit | no | yes |
| 7 | Record path | mirror; encoded acceptable | open, no substance at stake | yes |
| 8 | Referenced documents' Open issues | included | yes | yes |
