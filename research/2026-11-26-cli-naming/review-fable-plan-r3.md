# Adversarial review of the CLI plan, round 3 (Fable)

Reviewed: `research/2026-11-26-cli-naming/plan.md` revision 3 against `docs/`, `src/`, `tests/` and the round 2
review. Greps run in this repository on 2026-11-26. gnu.org did not answer for the third time: the GNU 4.8 sentence the
plan quotes is not verified by any round of this review.

Revision 3 has no blocker. Every round 2 fix holds. Two findings are new; both follow from where revision 3 put the
removal of 3f0d4111 and from the test of the workflow.

## Major

### P1. W2 changes a confirmed document, and no step confirms it again

- Plan W1: the documents are "written and confirmed with the current binary". Plan W2: "in the same unit the removal of
  3f0d4111 with its declarations". Plan W4 reviews only "every file that `emberdeck status --bundle docs` lists as not
  reviewed". Plan W5 and acceptance 8: `emberdeck status --strict --bundle docs` exits 0.
- The removal edits `docs/delivery/enforcement.md` after its W1 confirmation, so its record no longer applies, and
  with it the record of each document whose closure holds it: `docs/delivery/install.md`, `docs/delivery/delivery.md`
  and `docs/trust/trust.md` link to `enforcement.md`. `status --strict` exits 0 only when every document is buildable
  (plan section 4), so W5 cannot be reached.
- The removal is two edits, not one: the use case "Merge a pull request" cites the item,
  `docs/delivery/enforcement.md:82` "[Print check then status](#3f0d4111-f47a-46ab-9de5-0e10802a3f55)", and a reference
  to a deleted item fails validation (format v15 rule 12, as `docs/code-linkage/code-linkage.md:109` cites it). Section
  5 names the use case among those "edited with" the old names in W1, where the link must still stand.
- Fix: W2 names both edits (the item, and the link at line 82) and the `log.md` Removal entry. W4 becomes: every
  document `status` lists as not buildable is reviewed and confirmed first (`enforcement.md`, then the documents that
  depend on it), then every file listed as not reviewed, all with the new binary and `--token`.

## Minor

### p1. The test of acceptance 7 can pass where GitHub fails

- Acceptance 7: "A test runs the `run` lines of the generated workflow with a shell ... both outputs appear, and the
  exit status is not 0."
- GitHub runs a step with no `shell` key as `bash -e {0}`
  (https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax, `defaults.run.shell`:
  unspecified, non-Windows, "bash -e {0}"). Under `-e` a script stops at the first failing command, so a single
  `run` with `emberdeck check ...` then `emberdeck status --strict ...` never reaches the second line; a test that
  feeds the same lines to a plain `sh` reaches it and passes.
- With two steps instead, the second runs only under a step condition, which a shell cannot test.
- The plan does not say which form the workflow takes (`src/install/emberdeck.yml:22` is one `run` line today).
- Fix: section 4 fixes the form: one `run` script that keeps both exit statuses and exits non-zero when either is.
  Acceptance 7 runs that script with `bash -e`. "Write the workflow" (f8a3d31a) states the same.

### p2. "the first release, 2.0.0" names two different moments

- Section 8, new decision: the binary answers the earlier form "until the first release, 2.0.0".
- A release of a pre-release version is a release in the documents: the workflow is written once "a release of the
  running version exists" (`docs/delivery/enforcement.md:359-360`; `src/install.rs:1046` "no release of emberdeck
  {VERSION} exists"). A release of 2.0.0-alpha.1 would be the first release and is not 2.0.0.
- Fix: "until version 2.0.0".
- The same decision should say what `install` does after that: "Overwrite only what install owns" keeps recognising
  every earlier form ("a version that changes the generated forms still recognises every earlier one",
  `docs/delivery/install.md:248-250`), so `install` still replaces the entry after the binary stops answering it.

## Round 2 findings

| Finding | State | Note |
|---|---|---|
| N1 approved texts print `--given` | resolved | d95aeb2f in section 5, the two procedure files in section 6, the exception in acceptance 2 |
| N2 `emberdeck.rules` | resolved | section 6, lines 6-7; trust step in W3 |
| N3 3f0d4111 no longer holds | partly | removed with its declarations; the document edit in W2 is not confirmed again and the citing link is not named (P1) |
| n1 `docs/log.md` | resolved | entries in section 5; exception in acceptance 2 |
| n2 pattern of acceptance 2 | resolved | `"gate"` and `check \{bundle\}` added; the remaining hits are the listed exceptions (`src/install.rs:319` as the recognised form) |
| n3 workflow earlier form | resolved | section 6, with the reason |
| n4 compatibility decision | resolved | section 8 with its end and the reverse case; wording of the end in p2 |
| n5 acceptance 7, 8, W3 | partly | 8 and W3 resolved; the test of 7 in p1 |
| n6 `help` | resolved | two rows in section 2 |

Round 1: every finding stays resolved; M1 now reads "one requirement removed, in W2", which P1 completes.

## Verdict per question

1. Necessity: right. No verdict of section 2 fails section 1; no capability is missing.
2. Names: sound. Each name rests on two tools, a standard or the bundle's own term, quoted; `hook` is marked as
   emberdeck's own choice.
3. Changes: the document list and the code list are complete against the greps of rounds 1 and 2. The order is not
   yet sound: W2 leaves `enforcement.md` and its dependents unconfirmed, so W5 is out of reach (P1). Acceptance is
   testable except 7, whose test does not match how GitHub runs the step (p1).
4. Wrong statements: W4's scope, "every file", against W5 (P1); "the first release, 2.0.0" (p2). Nothing else found.

With P1 and p1 fixed the plan can be executed.
