# Plan: format v16 and the item context

Carries out `research/2026-12-08-item-context-v16/record.md`, its Decision and the choices settled in rounds 15 to 18.
One pull request before the release holds sections 1 to 4; section 5 follows the release. The bug fix of section 6 is
separate and lands before the release, ahead of the code that changes the record version.

## 1. The norm: format v16, in `src/instructions/` (C1)

Format v15 with these changes; the confirmer's and the code reviewer's texts move beside it, current, without change
notes, errata or names of files outside the bundle.

- Sections, Terms: a use of a term is marked with a term link (rule 2).
- Sections, Open issues: each bullet ends with `Affects: <references>`, naming the items it concerns, or `Affects: none`.
- Rule 2: a term link `[text](<path>#term:<key>)`, `#term:<key>` in the same document, `<key>` the label in lower case
  and percent-encoded (a space is `%20`), marks a term used, at least once per term in each item, Open issues bullet,
  term definition and the BCP 14 declaration (C3). A term link is not a reference: its text is free.
- Rule 14: a known gap names after `Affects:` the requirements it concerns.
- Rule 15: the review of a change covers the flagged Open issues bullets.
- Checks, validator: every Open issues bullet ends with `Affects: <references>` or `Affects: none`; every term link
  names a defined term. Change impact: when an item changes, also flag the Open issues bullets that name it after
  `Affects:`.
- Checks, review: rule 2 for references and term links; rule 14 for a gap that leaves out a requirement it concerns.
- Templates: the Open issues line reads `Affects: <references>` or `Affects: none`.
- The code reviewer's text states the item context of `fd03dfc0`.

## 2. The bundle documents

| Document | Change |
|---|---|
| `project.md` | `d90b643f` "Document format v15" becomes "Document format v16": Statement, Rationale citing the record, Alternatives (v15), Consequences (the reversal of 2026-12-04 decision 3 and its risk). Source `format` points at the norm. The bullet on creating documents ends with `Affects: none`. References to `d90b643f` take its new title. |
| `validation/format-checks.md` | New term "term link". New requirements: report an Open issues bullet without a parsable `Affects` ending; report a term link that names no term. `57473398` "Report unrecorded alternatives no issue names" reads the `Affects` list. |
| `validation/validation.md` | The review rules its scope names (line 50) add rules 2 and 14. |
| `code-linkage/code-review.md` | `fd03dfc0`: an Open issues bullet only when its `Affects` list names a reached requirement, held with its definitions and what its links outside that list reach; the term definitions its texts link, with what their links reach, instead of every term definition. Its Rationale's wording on `Affects:` follows. |
| `code-linkage/code-linkage.md` | The term "item context" follows `fd03dfc0`. `8edd84aa`: Rationale, Alternatives and Consequences carry the record's reasons, rejected options and the risk of a missing term link. |
| `trust/change-impact.md` | `1f2949e8` flags Open issues bullets, `kind` `issue`, `title` `line <N>` (C2); `0af42338` records the contexts of the items they name; the Purpose and the use case "Change a confirmed document" name them. |
| `trust/trust.md` | `3a1a0c5b` "Change impact is built" names Open issues bullets among what is flagged. `6cc2f9db` unchanged (C6). |
| `delivery/instructions.md` | `d5dc5170`, `d6bad2e4`, `f7d20c73` and the code reviewer's `71df46f2` print the norm of section 1 (C1). |
| `delivery/delivery.md` | The bullet on the generated workflow adds `f8a3d31a` "Write the workflow" after `Affects:`. |
| `delivery/enforcement.md`, `trust/change-impact.md` | The two links that name a term's document without a fragment become term links. |
| every document | Term links (section 3); `log.md` gets the entries. |

Once the code is in and the C5 run shows them resolved, the Open issues bullet of `delivery/instructions.md` on
printing working records goes, and the bullet of `trust/confirmation.md` keeps only what still holds: `status` names
the documents that changed, not what changed in them.

## 3. Term links

The writer marks the terms each unit uses, as C3 says; a script that lists the occurrences of the labels may help. The
confirmer reviews the missing ones. 0.4.1 checks no `#term:` target, so the C5 run starts with the new binary's
`check`, which reports a wrong one.

## 4. Order, in one pull request

1. The norm of section 1 and the templates.
2. The documents of section 2, then the term links. `emberdeck check --bundle docs` exits 0; the confirmer reviews and
   confirms each changed document with 0.4.1.
3. The code: one parsed `Affects` field read by the format check, the attribution and the context, the
   string search removed; term links parsed and resolved; the item context of `fd03dfc0`; bullet flags; the
   instructions print the norm; a new record version.
4. C5 on a copy with the new binary: a non-implementer fixes the files that representative edits should re-open before
   the run; `check` first; misses and excess compared separately; then every item, term and bullet edited once and the
   distribution recorded.
5. The reviews and flags 0.4.1 actually re-opens are resolved; then the merge. By reading the code it re-opens all 66
   files, since the change edits a term definition; not run.

## 5. After the release

The CI's emberdeck version and the bundle's records switch together: every document and file is reviewed once more under
the new record version.

## 6. Separate bug fix: the code records of deleted files

Documents first, then code, before the release and ahead of the code that changes the record version. `9b27d049` (`code-linkage/code-review.md`) reads a record of
another version as no record, which makes `status src/gate.rs` exit 2 under a new record version; `bf70ea66`
(`trust/confirmation.md`) and `36003828` (`code-linkage/declarations.md`) accept a path that has a code record. Reaching
an old record's path is one thing, accepting its review as current another.
