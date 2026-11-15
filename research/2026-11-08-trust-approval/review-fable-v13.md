# Fable review of trust proposal v13 (final confirmation)

Reviewer: Claude Fable 5.1. Date 2026-11-12. Read: `proposal-v13.md` (line numbers below are its `cat -n` lines),
`review-fable-v12.md`, `review-codex-v12.md`, OKF v0.2 SPEC §5.2-5.4 and §7, format proposal v15, `templates/`,
`content-quality/RESULTS.md`. No prototype exists; behaviour claims were checked by stepping through the conditions on
paper with the sequences given. Judgements are marked (inference).

## Verdict

Not final, by one defect. K5 (line 90) is decided from the record's **latest** entry per document (line 65), so a
withdrawal by naming is lost as soon as the term-defining document is confirmed again, if no evaluation ran in
between; the named document then counts as confirmed without anyone having reviewed it against the term change. This
is not covered by the Observation or Retention limits (lines 114-117), which speak of changes undone and entries
deleted, not of entries replaced. One sentence in section 4 fixes it. Everything else reported on v12, by me and by
Codex, is resolved or stated as an explicit limit; every factual claim checked holds; scope, format and templates are
kept. Three minor wording errors remain in the lifecycle table and in two edge cases of K3 and section 2.

## 1. Disposition of v12 findings

My v12 findings:

| # | v12 finding | v13 | Status |
|---|---|---|---|
| D1 | "never returns by itself" false | removed; Limits "Observation" line 114 | resolved |
| D2 | fingerprints undefined; retitle unclear | section 3, lines 46-61; heading in own content, out of referenced context | resolved |
| D3 | C5 read configuration; retroactive role change | role checked at recording, kept in entry (lines 67, 106); K2 | resolved |
| S1 | no-edit rule stated as fact | section 6, marked (proposed decision), "covered content" | resolved |
| D4 | who writes `verified`, clears `draft` | lines 10, 25, 67, 101 | resolved |
| D5 | lifecycle row for a term change | line 130 | resolved |
| D6 | Q2 basis | line 139 | resolved |
| D7 | B2 references from where | lines 60-61 | resolved |
| D8 | "sources read" undefined | lines 72-73 | resolved |
| S3 | document identity | line 65 "keyed by its path"; K2 | resolved |
| L6 | deleting a review un-withdraws | Limits "Retention" line 116 | resolved |

Codex v12 findings:

| # | Finding | v13 | Status |
|---|---|---|---|
| 1 | irreversible withdrawal promised, not represented | sentence removed; Observation limit; line 101 makes an observed failure stick | resolved |
| 2 | term-review validity and retention underspecified | separate term reviews removed; the defining document's confirmer names affected documents (lines 38-39, 71); K5; B3 compares the term set (line 99) | resolved as a design, but the replacement has the defect in section 3 below |
| 3 | fingerprints not bound to what was reviewed | lines 69-70 "the content the confirming agent was given"; line 75 records only if covered content is still current | resolved; any other input changed in between makes K3, K4 or B3 fail at once (inference) |
| 4 | section 1 contradicted C3/C5 | section 1 rewritten; lifecycle rows 125 and 127 | resolved |
| 5 | rule 8b paraphrased | line 33 cites 8b only | resolved |
| 6 | inputs and identity | K2, line 65, line 80 | resolved |
| 7 | retitle | lines 50-54 | resolved |
| 8 | wording | line 107 "covered content"; line 149 "besides agents working from it" | resolved |

## 2. Factual claims against sources

| Line | Claim | Source | Result |
|---|---|---|---|
| 10-11 | `status`, `verified` are OKF fields, §5.2, §5.4; not template content | SPEC §5.2 (`verified`), §5.4 (`status`); templates carry neither | true |
| 23 | `draft` means "not yet reviewed"; `stable` or absent means "ready for consumption" | SPEC §5.4: "`draft`: not yet reviewed; possibly incomplete. `stable`: default; ready for consumption" | true |
| 24 | `verified` records "who or what has confirmed the content against its sources" | SPEC §5.2: "...against its sources or `resource`" | true; the quotation drops "or `resource`" (preference) |
| 33 | review rules 4, 5, 6, 7, 8, 8a, 8b, product-step reference, 15 | v15 "Review (not decidable)" | true |
| 58 | labels differing only in capitalisation are the same term | v15 Sections, Terms | true |
| 86 | `verified` a single event | SPEC §5.2: a bare `{ by, at }` mapping is allowed, read as a one-element list | true; OKF-valid |
| 138 | 7 of 70 claims wrong or over/understated; 8 contradictions | RESULTS.md M2 table | true |
| 139 | `generated.by` records one actor; a key outside the approved template | SPEC §5.2 (`generated: { by, at }`, one mapping); templates omit it | true ("the latest producer" is inference from §5.2 "how the current content was produced") |
| 140 | rule 15 keeps documents in draft until a change is finished | v15 rule 15 | true |

No false or unsupported claim found.

## 3. Conditions

All of K1-K5 and B0-B3 read only the current documents and the record (line 80 is now true: the role is in the
entry). Decidability: each is an equality of SHA-256 values, a set comparison, a field test or a fixed point over a
finite graph. They decide what the text says, with one exception and three edge cases.

- **F1 (major). K5 loses a naming when the defining document is confirmed again.** Facts: the record holds, per
  path, "the latest confirmation" (line 65), which "stays until a new confirmation of the same document replaces it"
  (line 76); K5 reads "entry of a term-defining document made after this entry" (line 90); the tool acts on a failed
  document only when it evaluates (line 101); nothing says an evaluation runs when an entry is recorded. Sequence:
  F confirmed at t0. Domain D changes a term; D is confirmed at t1 and names F as affected (line 38). No evaluation
  runs. D's description is edited and D is confirmed again at t2; no definition changed since t1, so it names none
  (line 39 "possibly none"). D's latest entry is now t2 and names nothing. K5 for F: no entry made after t0 names F.
  F's `verified` was never removed. F is confirmed and, once B3 holds, buildable, although the t1 confirmer found it
  affected and nobody reviewed it. The Observation limit (line 114) covers "a change undone"; this change was not
  undone. Retention (line 116) covers "deleting an entry"; this entry was replaced by the normal path. Minimal edit,
  in section 4 after line 76: "When an entry names affected documents, the tool at once removes their `verified` and
  writes `status: draft` (section 5); K5 covers an entry recorded without that step." The action already exists
  (line 101); it makes the naming stick in the document, which the record's latest-entry rule cannot. Alternative
  (longer): keep the replaced entry's names in the new entry for documents whose entries are still older than the
  replaced one.
- **F2 (minor). Lifecycle row 126 "A referenced item is retitled | yes | yes".** The item's own document changes
  (line 51 and row 124: K3 no), so every document referencing it fails B2 until that document is confirmed again; and
  the reference text is now wrong, so B0 fails until the tool fixes it (row 128). Buildable is "no" until both. Edit:
  "yes | no (B2 until the item's document is confirmed again; B0 until the tool updates the reference text)".
- **F3 (minor). Section 2, line 38 "definitions changed since its previous confirmation"** is undefined for a
  document's first confirmation, which is when every definition is new to the bundle. Edit: "(at a first confirmation,
  every definition)".
- **F4 (minor). K3 when a referenced item no longer exists.** Its context cannot be computed. B0 fails anyway, so the
  document is not buildable; whether it is still confirmed is unsaid. Edit in K3: "a referenced item that no longer
  exists has no context, so K3 fails".

Checked and consistent: B3 compares the set of term-definition fingerprints of the current document against its
latest entry, so a non-term edit of a defining document does not hold back the bundle (my v11 M1 remains fixed), and
a defining document with no entry fails B3 for the bundle (a never-reviewed definition blocks). A term that
references an item changes its fingerprint when that item changes (line 57), which makes B3 fail and, since the
defining document references the item, K3 fails for it too (row 125): consistent. K1 with line 101 makes an observed
failure permanent until a new confirmation, which is what the Observation limit assumes. Rows 124-132 agree with
K1-K5 and B0-B3 except row 126 (F2).

## 4. Scope, format, templates, decisions

- Scope: no version control, commits, CI, merges, agent tooling, code or commands anywhere in lines 1-163. The
  configuration of roles (line 105) and the record (section 4) are the tool's own trust state; both are marked or
  deferred.
- Format and templates: unchanged. `status: draft` written by the tool (line 25) is an OKF field v15 already uses
  ("the documents stay in draft", rule 15), not template content; `verified` as one event is OKF-valid (§5.2).
- Presented as decided without owner approval: none. The two proposed decisions are marked where made (lines 26,
  103) and listed again (lines 144-145). Line 101 (the tool removes `verified` and writes `status: draft` on failure)
  is a consequence of proposed decision 1 and is not separately marked; acceptable (inference), but adding "(proposed
  decision)" there costs two words.

## Findings by severity

| # | Severity | Finding | Minimal edit |
|---|---|---|---|
| F1 | major | K5 cannot see a naming once the defining document's entry is replaced (lines 65, 76, 90) | one sentence after line 76: the tool ends named documents' confirmations in the documents when the naming is recorded |
| F2 | minor | row 126 says a retitled referenced item leaves referencing documents buildable | "no (B2 until its document is confirmed again; B0 until the reference text is updated)" |
| F3 | minor | line 38 undefined at a first confirmation | "(at a first confirmation, every definition)" |
| F4 | minor | K3 silent on a referenced item that no longer exists | "has no context, so K3 fails" |
| — | preference | line 24 quotation drops "or `resource`" | add the three words or close the quote earlier |

With F1's sentence and the three minor edits, v13 is final (inference).
