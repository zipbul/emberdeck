# emberdeck v2 trust and confirmation: proposal v15

**Approved 2026-11-18:** the owner ordered its implementation (phase 2, `PLAN.md`). Revises the approved v14 (2026-11-13, amended 2026-11-16) after the three-party debate of
2026-11-17 (Claude, Fable, Codex; rounds 1 to 5b, `debate/`) and the owner's decisions of 2026-11-17 below. The design
is what all three parties agreed, each change from v14 naming its round, plus the details no round settled, listed
under "Not settled in the debate" for the reviewers.

## Scope

This proposal decides **when an AI agent may work from a document**: concept documents (project.md, Domain and Feature
documents), the record their trust state rests on, and the commands that read and write it.

- Out of scope: version control, commits, CI, code linkage, how agents are configured (phase 4).
- Unchanged: format v15, except that its templates gain `status: draft` (section 1); v14 Q4 (sources are checked as read at confirmation) and Q5 (product choices
  cite the discussion record as a source).

## Owner decisions, 2026-11-17

Quoted from the discussion; each one is applied in the sections named.

| # | Decision | Owner's words | Applied in |
|---|---|---|---|
| O1 | The method must be strict and keep consistency and reliability; lower cost is a bonus, not a trade | "엄격하고 일관성, 신뢰성을 유지할수있는 방법이어야한다. 비용까지 줄이면 훨씬좋고" | 3, 9 |
| O2 | A misrecorded discussion is outside the premises: the tool cannot control it | "잘못 기록한다는건 전제에서 뺴야한다 그것까지 우리가 컨트롤 못함." | 2, 8 |
| O3 | emberdeck is responsible for the tool and the documents' form only; about content it can only recommend | "우린 도구와 문서만 책임진다. 문서의 내용은 우리가 이렇게 쓰세요 권장안 정도만 말할수있을 뿐 그 이상 할수가 없다." | 8 |
| O4 | `by` stays (OKF requires it); a `human:` actor needs the user's consent, obtained through the vendors' features, with recommended settings applied at install with the user's consent | "그러니까 애초에 by를 써야하잖아. 그래서 뺴면 안된다는 입장이고 각 사용자들의 에이전트가 human 이라고 작성할 땐 해당 사용자의 동의를 구해야하는데 … 설치 과정 중에 우리가 권장하는 설정을 적용할건지 동의를 구할수도 있다는 말 아닌가" | 4, 6, 8 |
| O5 | Bypass cannot be prevented completely; emberdeck provides only the official way and settings | "사람이 혹은 에이전트가 혹은 기타 사유로 우회한다면 우리가 100% 막을 수있는가? 못막는다. 우린 공식적인 방법 및 설정만 제공한다." | 6, 8 |
| O6 | No `deprecated`: what is dead is deleted | "deprecated 개념이 왜있나? 절대 있으면안된다. 죽은건 애초에 존재하면안된다 무조건 삭제처리다" | 5, 7 |
| O7 | Commands stay simple and few | "별도 명령이니 뭐니 누더기만들지마라 커맨드는 심플하고 쉬워야한다 필요한것같다고 커맨드 무작정늘리지마라" | 6 |

## 1. Rules

1. **Change.** A confirmation holds only for the content that was reviewed; a change to any of it ends the
   confirmation.
2. **Use.** Agents work only from documents that are buildable (section 5), whole documents only.

OKF's own fields carry the state for any OKF reader. Agents write them; the tool never writes a document and checks that
they agree with the record (section 5, metadata):

- `status: draft` ("not yet reviewed", OKF §5.4) on every document that is not confirmed. `draft` is the normal state
  before confirmation, not a refusal: a `draft` document can be confirmed.
- No `status`, or `status: stable`, together with one `verified` event (OKF §5.2) equal to the record's actor and time,
  on every confirmed document.
- `status: deprecated` is not used (O6, section 7).

## 2. What a confirmation attests

**A review covers the document against everything it depends on, directly or through links, and the bundle's term
set; it does not cover the documents that depend on it.** Each dependent's own review covers it against this document,
at any depth (round 5).

The confirming agent reviewed the document and found:

- every decidable check passes (`emberdeck check`);
- format v15's review rules hold: 4, 5, 6, 7, 8, 8a, 8b, every product step that should reference a requirement does,
  and, for a change, rule 15;
- every claim that cites a source is supported by it, as read at confirmation (silence is not support);
- product choices are recorded as v15 requires and contradict no source, no item of this document, no item of any
  document it depends on (section 3) and no term definition of the bundle.

Product choices from the pre-writing discussion cite the discussion's record as a source (v14 Q5). The record is taken
as correct (O2).

Not attested: that code conforms; that sources still say the same later; anything about the documents that depend on
this one.

## 3. Dependencies and fingerprints

**Dependency.** A concept document depends on another concept document of the bundle when it links to it (rounds 5, 5b):

| Link | Dependency |
|---|---|
| Resolves to another concept document, with `#<uuid>`, another fragment or none | yes |
| Reference-style (full, collapsed, shortcut), resolved | yes, as inline links |
| Link-shaped text in code spans and code blocks; unused link definitions | no |
| To the document itself | no |
| To `index.md` or `log.md` (not concept documents, OKF §3.1); their own links are not followed | no |
| Outside the bundle (a URL, or a local path that leaves the bundle) | no: a citation, not a dependency |
| Resolves to another file of the bundle that is not a concept document (an image) | no |
| Image syntax (`![alt](b.md)`), even to a concept document | no |
| Resolves inside the bundle to a `.md` path where no file is | no; it is a `check` finding (section 6) |

**Closure.** A document's closure is every concept document reachable from it through dependencies, at any depth,
itself excluded. Cycles are allowed: the closure is a set.

**Document fingerprint.** SHA-256 of the file's exact bytes with the top-level frontmatter keys `status` and `verified`
removed, each only when its lines hold exactly its form and nothing else:

- `status: <value>` on one line;
- `verified:` followed by `  by: <actor>` and `  at: <time>` (a bare mapping), or by `  - by: <actor>` and
  `    at: <time>` per event (a list), with every value as written plain.

The removed bytes run from the start of the key's line through the end of its last line. A key in any other form (on a
line with another key, in flow style or inside a flow-style frontmatter, with a comment, a tag, a quoted value or
another field) is not removed: its bytes count, and `check` reports it with the form to use (section 6). So nothing
but these exact lines is left out of a fingerprint. Everything else counts, Open issues included; no normalisation
(round 3). Writing `status` or `verified` in its form therefore never changes a fingerprint.

**Term set fingerprint.** SHA-256 over every term definition of the bundle, ordered by label in lower case. A
definition is its list item and the footnote definitions it cites, directly or through those footnotes. Each contributes:
the label in lower case; the defining document's path; the list item as written; every definition it uses as written
(those footnote definitions and the link reference definitions of its reference-style links), trailing whitespace
dropped; and the document fingerprints of every document its links reach, at any depth. A fragment-only link
(`#<uuid>`) in a definition links the defining document itself. Adding, changing, removing (the last one included) or moving a
definition changes it; so does a change in a document a definition links to (round 3).

**Token.** SHA-256 over exactly what an entry binds: the record schema version, the fingerprint algorithm version, the
document's path, its fingerprint, the path and fingerprint of each document in its closure, and the term set
fingerprint. The token excludes the record itself and `index.md`/`log.md` (round 3): other documents' confirmations and
a log line do not reject a review.

## 4. The record

- One file per concept document: `<bundle>/.emberdeck/record/<document path>.json` (round 4). Written only by
  `emberdeck confirm`.
- Contents: record schema version; fingerprint algorithm version; the document's path; the bound fingerprints (own,
  each closure document by path, term set as its own field); the actor given with `--by`; the time, stamped by the
  tool in UTC.
- Written by atomic replacement (a temporary file in the same directory, then rename); no lock, no shared file, no
  sequence or clock between records (round 3; the tool now takes `.emberdeck/lock`, which awaits the owner, see
  below). An interrupted write leaves the previous record or none.
- Read strictly: a record that does not parse, has an unsupported version, or whose stored path differs from its
  location is a `check` finding and counts as no record. A merge conflict in a record file is such a case.
- A record whose document does not exist applies to nothing and is ignored.

## 5. Conditions

All read only the current bundle and the record.

**Applicable record**

| # | Condition |
|---|---|
| A1 | a record exists at the document's path and is read without finding (section 4) |
| A2 | every bound fingerprint equals the current one, and the bound closure is the current closure (a link added or removed changes the own fingerprint anyway) |

**Metadata** (reported by `check`; derived from A1-A2, so there is no circularity; round 3)

| # | Condition |
|---|---|
| M1 | no applicable record ⇒ `status` is `draft` (a `deprecated` document is reported as such instead, section 7) |
| M2 | applicable record ⇒ `status` is absent or `stable` |
| M3 | no applicable record ⇒ no `verified` key, empty or not |
| M4 | applicable record ⇒ `verified` is exactly one event (a bare mapping or a one-element list, OKF §5.2) whose `by` equals the record's actor and whose `at` is the record's time |

`status` and `verified` in another form than section 3's are reported under M1/M2 and M3/M4.

**Confirmed:** A1, A2 and M1-M4 hold for the document. A metadata finding blocks only that document's confirmation,
and through B2 its dependents (round 4).

**Buildable**

| # | Condition |
|---|---|
| B0 | `emberdeck check` has no finding other than record, metadata and code findings (amended 2026-11-20, see below) |
| B1 | the document is confirmed |
| B2 | every other document it links to, and every other document a term definition links to, is buildable (section 3: a link to the document itself is not a dependency); computed as the greatest fixed point, so documents in a cycle are buildable together when each passes on its own |
| B3 | every document that holds a term definition has a record, read without finding, whose term set fingerprint equals the current one (its last review saw the current definitions, even if other parts of it changed since) |

This B3 (the debate's B3′) replaces v14 B3 and closes the case of a term-holding document that was never confirmed (round 4, Fable R3). With
`deprecated` gone, the withdrawal guard of round 5 has nothing to guard.

## 6. Commands

Three, no others (O7).

| Command | Does | Exit |
|---|---|---|
| `emberdeck check [<bundle>]` | phase 1 checks plus: record findings; metadata findings M1-M4; `status: deprecated`; links that resolve inside the bundle to a `.md` path where no file is. All are errors and labelled as emberdeck's stricter readings | 0 no finding, 1 findings, 2 cannot read or write |
| `emberdeck status [<doc>] [--bundle <dir>]` | read-only; one JSON line per document: path, confirmed, buildable, every failed condition (A, M, B; B1 for every document that is not confirmed) with a message, token | 0 every listed document buildable, 1 otherwise, 2 cannot evaluate |
| `emberdeck confirm <doc> --given <token> --by <actor> [--bundle <dir>]` | records a review (below) and prints the `verified` event to write | 0 recorded, 1 refused, 2 cannot read or write |

`<doc>` is the document's path under the bundle directory (`docs/a.md` for the default bundle `docs`); a path outside
it, or one that is not a concept document, is an error (exit 2). `confirm` reads the bundle once and computes the token, the checks and the entry from that one read (round 3). It
refuses when the token differs from `--given`, when B0 fails, or when `--by` is not an OKF actor (§7: a
`<producer>/<version>`, `human:<id>` or `process:<id>`; all three are accepted, O4) without white space or control
characters that reads back unchanged from `by: <actor>`, since the agent writes it so in `verified`. It does not refuse a `draft`
document, nor one whose metadata disagrees with the record (that is what the agent repairs next), nor one whose
dependencies are not buildable (cycles need this).

The agent's procedure:

1. `emberdeck status <doc>` gives the token.
2. The agent reviews the document as section 2 states: the document, its closure and the term set.
3. `emberdeck confirm <doc> --given <token> --by <actor>` records it and prints the event.
4. The agent writes that `verified` event in section 3's form and removes `status: draft`.
5. `emberdeck check` passes; `status` shows the document confirmed.

After an edit, `check` reports every document whose record no longer applies until the agent marks it `draft` and
removes its `verified`; `status` names them.

How `human:` consent is obtained (O4) and how the record directory is protected are recommended settings delivered in
phase 4 and applied at install with the user's consent (O5). The vendors' facts as of 2026-11-17
(`debate/trust-debate-fable-r6.md`, stopped by the owner; Claude Code from its documentation only, Codex partly run).
Phase 4 runs them again on the final command form before relying on them:

- A prompt before `emberdeck confirm --by human:…`: documented in both (Claude Code `ask` rule, which prompts even in
  bypass mode; Codex `prompt` rule). Codex's static policy check (`codex execpolicy check`, run on an earlier
  `confirm-human` command, not on this form) matched only the literal command: not through `bash -lc`, an absolute
  path or another interpreter. Codex documents that its runtime splits simple `bash -lc` chains; not reproduced.
  Claude Code's matching was not run.
- The prompt is the user's only where it goes to the user: Codex `approvals_reviewer = "auto_review"` sends it to a
  reviewer agent, and Claude Code's auto mode sends everything but `ask` rules to a classifier. The behaviour under
  Codex `--ask-for-approval never` and `codex exec` is not documented and was not reproduced.
- Write protection of `.emberdeck/record/`: possible in Claude Code (sandbox `denyWrite` with an Edit deny rule; not
  run). Its cost: `emberdeck confirm` must then run outside the sandbox (`sandbox.excludedCommands`), and git inside the
  sandbox cannot update record files. Not possible in Codex's workspace-write mode, whose only read-only paths are
  `.git`, `.codex` and `.agents` (run).
- Neither tells a tool which model is running. Codex `--yolo`/danger-full-access and a disabled Claude Code sandbox void
  these settings.

## 7. Deletion instead of `deprecated`

What no longer holds is deleted (O6), and `log.md` records it (format v15 rules 12, 13). `status: deprecated` is a
`check` finding: OKF §5.4 defines the value, and rejecting it is emberdeck's stricter reading, labelled as such. A
bundle without `deprecated` is valid OKF (`status` is optional). The v14 cases built on withdrawal (a withdrawn
dependency, a withdrawn term holder, reactivation) no longer exist.

## 8. Limits

What the tool guarantees: this content, with this closure and term set, was given to `confirm` with this token while
B0 held (record and metadata findings may remain, since the agent repairs them next), under this actor claim, at this
time. Beyond that:

- **Authenticity (O5).** `--by` is a claim; the tool cannot know who ran it. A hand-written record or `verified` that
  matches is accepted. The phase 4 settings cover the official path only; bypass voids them.
- **Review not done.** `confirm` run without the review of section 2 is accepted.
- **Dependence without a link.** Two documents that must agree but neither links to the other nor shares a term. A
  link written through a path that leaves the bundle is a citation even when it leads back into it
  (`[B](../docs/b.md)`): the tool does not know the bundle directory's own name. Image syntax, HTML and bare text are not
  links.
- **Sources** that change after they were read (Q4).
- **Snapshots.** `confirm` reads once; what the agent read before it and reads after a `status` answer is not pinned.
- **Observation.** The conditions read the current state; a change undone before evaluation is not seen, and the
  document is then identical to what was reviewed.
- **Discussion records** are taken as correct (O2); the content of documents is the writer's (O3).
- **OKF readers** see `stable` with `verified` on a document that is confirmed but not buildable because a dependency is
  not; OKF has no value for that state (round 3).
- **Review volume.** Whether many re-reviews lead to rubber-stamping is unmeasured.
- **Record paths.** A record is stored at the document's path plus `.json` (`a.md` → `a.md.json`). A directory of the
  bundle with that name (`a.md.json/`, holding documents) takes the same place among the records: `confirm` then fails
  with the system's error (exit 2) for one of the two.

## 9. Lifecycle

| Event | Confirmed | Buildable |
|---|---|---|
| The document's bytes change, outside `status`/`verified` (an Open issues bullet added or removed, a link added, a retitle of its own item) | no (A2) | no |
| Only `status`/`verified` change, in section 3's form | unchanged, subject to M1-M4 | per B |
| A document in its closure changes, at any depth | no (A2) | no |
| A dependency stops being buildable, its content unchanged | yes | no (B2) |
| A referenced item is retitled | the owner and every document whose closure holds it: no | no; also B0 until reference texts follow |
| A term definition is added, changed, removed or moved, or a document it links to changes | no, every document (term set) | no, every document |
| A term holder changes elsewhere, its term set unchanged | the holder and the documents whose closure holds it: no; others: yes | the same documents: no; others pass B3 |
| A term holder was never confirmed | others may be | no document (B3) |
| Moved or copied | no (no record at the new path) | no |
| A record file moved with its document | no (stored path differs: finding) | no |
| Deleted | links to it fail `check`; its dependents: no (A2) | no document until the links are fixed (B0) |
| `status: deprecated` written | `check` finding | no document (B0) |
| Record deleted | no | no; through B2 its dependents too |

Cost, measured in the debate on synthetic bundles (counts are model results, not implementation tests):

- A typo in a feature leaves 1 of 16 documents not buildable; binding incoming referrers would have left 14 (round 4).
- Following the closure transitively leaves the same documents not buildable as direct binding, and costs more
  re-reviews when the end of a chain changes: 15 against 6 (Fable, 16 documents), 11 against 3 (Codex, 11 documents).
  Each review reads the whole closure (round 5). Chosen under O1.
- A term change requires every document to be reviewed again, and an agent to mark each one `draft` (D3's cost).

## 10. Acceptance set for phase 2

Replaces `sim/test_v14.py` in PLAN.md's Done when. Each is a test of the tool:

1. A new document without a record: not confirmed, not buildable; `check` requires `status: draft` and no `verified`.
2. The procedure of section 6 on a `draft` document ends confirmed and buildable, and `check` passes.
3. `confirm` refuses a changed token (own text, a closure document or the term set changed during the review), a
   failing B0, and a `--by` that is not an OKF actor; it accepts all three actor forms.
4. The token does not change with `log.md`, `index.md`, a document outside the closure, or another document's record;
   two confirmations of different documents do not disturb each other.
5. Any byte change outside `status`/`verified` ends the confirmation, Open issues bullets added or removed included;
   changing only `status`/`verified`, in section 3's form, does not.
6. A → B → C: a change in C ends B's and A's confirmations; A is buildable only after A is confirmed again.
7. Every link form of section 3, counted or not as stated; a link inside the bundle to a `.md` path with no file is a
   finding.
8. A dependency made unbuildable with its content unchanged: the dependent stays confirmed, not buildable.
9. A cycle: both members lose confirmation together, regain buildability together, in either order of review.
10. A term added, changed, removed (the last one included), moved, or a document its definition links to changed:
    every record stops applying; confirming the holder alone releases no other document.
11. B3: a term holder never confirmed blocks every document; a holder edited outside its terms blocks only itself and
    its dependents.
12. A term definition linking to an unconfirmed document: no document buildable (B2).
13. A retitled item: its owner and the documents whose closure holds it lose confirmation; B0 until reference texts
    follow.
14. Move, copy, delete; a record file moved with its document.
15. `status: deprecated`: a `check` finding.
16. M1-M4: each mismatch is a finding, blocks that document and its dependents only; a `verified` with another actor,
    another time or a second event is a finding; the bare-mapping and list forms are both accepted in section 3's form,
    and any other form is a finding.
17. Record: unparsable (merge conflict markers), unsupported version, stored path mismatch: a finding, treated as no
    record; a deleted record ends the confirmation; an interrupted write leaves the previous record or none.
18. `status` and `check` output and exit statuses as section 6 states.
19. B2 against an independent greatest-fixed-point oracle over generated graphs (property test).

## Changes from v14

| v14 | v15 | Source |
|---|---|---|
| Rule 1, independence; section 6, roles | removed | owner, 2026-11-16 |
| §2: review against "the documents it references or that reference it"; term impact assessment naming affected documents | review against the closure and the term set, not against dependents; no impact list | rounds 4, 5 |
| §3: covered content without Open issues, references reduced to `#uuid`; referenced items' contexts | exact bytes minus `status`/`verified`; whole documents of the transitive closure; every link to a concept document | rounds 3, 4, 5, 5b |
| §3: term definitions per document | one term set fingerprint bound in every record | round 3 |
| §4: one record, tool writes `verified` and `status: draft`, affected documents withdrawn by the tool | one file per document; the tool writes no document; agents write the fields and `check` verifies them | rounds 3, 4 |
| §4: sources read, issue lists, affected lists in the record | removed: nothing reads them | round 3 |
| K1-K5 | A1-A2 and M1-M4; K4 and K5 removed (an added bullet changes the bytes; no impact lists) | rounds 3, 4 |
| B3 | B3 as the debate's B3′ | rounds 4, 5 |
| `draft` treated as not confirmed only | `draft` is the normal state before confirmation and can be confirmed | round 3 |
| `deprecated` withdraws a document | forbidden; deletion instead | O6 |
| Commands not decided ("Detailed policies") | `check`, `status`, `confirm` with mandatory `--given` and `--by` | rounds 3, 4; O4, O7 |
| `verified` by a model | any OKF actor; exact match with the record; consent for `human:` through phase 4 settings | round 4; O4, O5 |
| Limits: authenticity, roles, observation, retention, fidelity | authenticity, review not done, dependence without a link, sources, snapshots, observation, discussion records, OKF readers, review volume | rounds 4, 5; O2, O5 |

## Not settled in the debate

Details this text adds; the reviewers are asked to attack them.

- A link that resolves inside the bundle to a `.md` path with no file is a `check` finding. Codex proposed it in round
  5b ("invalid internal targets must fail validation"); Fable was not asked. Phase 1 checks only `#<uuid>` references.
- A link to a file of the bundle that is not a concept document (an image) is not a dependency, so a change to that
  file ends no confirmation. No round raised it.
- The term set binds the document fingerprints of the closure of each definition's links, extending round 3's
  "contextual closure" to whole documents as round 5 did for documents.
- A record whose document does not exist is ignored, not reported.
- `confirm` refuses a `--by` that is not an OKF actor; the exit statuses of `status` and `confirm`. Round 3 (Codex)
  asked only that success, refusal and failure to evaluate be distinguished.
- M4 compares `at` as an instant, so an equal time with another UTC offset matches.
- `status` and `confirm` take `--bundle <dir>` (default `docs`), as `check` takes its bundle; without it they serve only
  `docs`. `check` keeps its positional argument.
- A term definition that links to an item of its own document binds that document into the term set, so any edit of
  such a holder ends every confirmation. Excluding it would leave a changed item a definition rests on unreviewed by
  the documents that use the term.
- The templates gain `status: draft`: a new document is not confirmed, and M1 requires it.
- The phase 2 review (2026-11-18, Fable and Codex) changed these details; each is listed under "Changes after the
  phase 2 review".
- Trust findings use four checks: `trust-link`, `trust-record`, `trust-status` (M1, M2) and `trust-verified` (M3, M4);
  `deprecated` is an `okf-lifecycle` finding labelled as emberdeck's strict reading of OKF §5.4.

## Changes after the phase 2 review, 2026-11-18

Fable and Codex reviewed the implementation of this text on one snapshot. Each change below fixes a defect one of them
reproduced; each reproduction is a regression test.

| Before | After | Defect |
|---|---|---|
| `status`/`verified` removed from the key's line through the last line of its value; only a key sharing its own line was kept | removed only in its exact form (section 3); any other form counts and is a finding | a value of another key on the same line, a comment, an extra field of the event, or a flow delimiter could escape the fingerprint or change it (Codex F1, F3; Fable F2, F4) |
| a term contributes its item and the footnote definitions it cites | also the link reference definitions it uses, and the footnotes, links and definitions of those footnotes, at any depth | changing `[r]: rules.md#one` to `#two` left every document confirmed (Codex F2, Fable F1) |
| M2 rejected only `draft` | M2 rejects every `status` but `stable` or none | a confirmed document marked `deprecated` stayed confirmed (Codex F10) |
| M3 checked for events | M3 checks for the key | `verified: []` passed (Codex F7) |
| a record's `closure` was read as a map | a path listed twice is a finding | a duplicate entry was silently dropped (Codex F4) |
| `status` listed the A and M failures of an unconfirmed document | B1 too, for every unconfirmed document | the list missed a failed condition (Codex F5) |
| any OKF actor | an OKF actor without white space or control characters that reads back unchanged from `by: <actor>` | an actor with a line break or a comment could never be written back; a line separator broke the JSON lines (Fable F5, verification N1) |
| records written through a temporary file the tool named, after checking for each directory | the standard `tempfile` crate (a random temporary name, removed on failure, created with the user's usual permissions), directories created and then checked | parallel confirmations failed (53 of 120 runs); a leftover temporary file could block a later run (Fable F3, F11) |
| §6: "links … to no file"; §8: "while `check` passed"; vendor facts stated as settled; templates "unchanged" | `.md` targets only; "while B0 held"; vendor facts with their qualifications, to be rerun in phase 4; templates gain `status: draft` | the text contradicted itself or its source (Codex F6, F8, F9; Fable F10) |
| exact lines removed in any frontmatter | only in a block-style frontmatter | a `status: draft` line inside a multi-line flow frontmatter was removed, though section 3 keeps flow style (Codex verification N1) |
| §10 item 7 and "Not settled": a link "to no file"; §9 and §10 item 5: "only `status`/`verified`"; B2: "every document" | a `.md` path with no file; "in section 3's form"; "every other document" | the text still contradicted sections 3 and 6 and the code (Codex verification) |
| §3, §8 silent on image syntax, a link leaving and re-entering the bundle, and record path collisions | stated (section 3 table, section 8) | (Fable F6, F7, F8) |

## Amendments from the phase 3 plan, 2026-11-20

The phase 3 plan (`research/2026-11-20-phase3-plan/plan.md`, section 5.6), approved by the owner on 2026-11-20, amends
this text. The text above keeps its earlier wording except where marked; these amendments apply.

| Section | Amendment |
|---|---|
| 2 | A code review attests a file's code links against their item contexts (plan 5.4), beside the document confirmation, which still does not attest code. |
| 3-4 | Code records in `.emberdeck/code/<path>.json`, item contexts and the file token (plan 5.4); document records are schema 2 and keep the contexts of a document's references (plan 5.5). |
| 5 | B0: no finding other than record, metadata and code findings. |
| 6 | `emberdeck status [<path>]` and `emberdeck confirm <path>`: a path is a concept document or a code path; `status` keeps its exit status by document buildability (plan 5.3), and exits 1 for a bundle without concept documents (W7 review). |
| 8 | Limits of plan section 11: the file is the unit of a code review; undeclared code is not covered; encodings; a declaration's placement is judged, not checked. |
| 10 | The acceptance set of plan section 7 is added. |

Not in the plan, awaiting the owner: `emberdeck confirm` takes `.emberdeck/lock`, one file every confirmation in a
working tree shares, so that two confirmations do not interleave (W6 review). Section 4 says "no lock"; the owner has
not decided on it.

## Evidence

`debate/`: the round prompts, each party's reports and the runs they cite (`debate/fable/`, `debate/codex/`). The
reports name paths under the session's scratchpad; `debate-fable/` there is `debate/fable/` here and `debate-codex/` is
`debate/codex/`. Fable's round 6 (vendor facts) was stopped by the owner during discussion; it is kept as the source of
section 6's vendor facts for phase 4.
