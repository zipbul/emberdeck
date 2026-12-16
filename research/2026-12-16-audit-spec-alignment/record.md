# Test audit and specification alignment, the owner's decisions of 2026-12-16

The owner, 2026-12-16, on the five open items recorded from the test audit of 2026-12-14
(`research/2026-12-14-test-audit/findings.md` and `TODO.md`), after independent reviews of the repair options against
`origin/main` (`f2a929f`).

## Settled

1. **A3 — Line of a `Parents` cycle (`51e024ad` in `docs/validation/format-checks.md`).** Report one `format-parents`
   finding for each requirement whose `Parents` lead back to itself, on the line of its first `Parents` reference (in
   document order) that leads back to itself. This settles both a valid document whose single `Parents:` field wraps
   across lines (when only a reference on a later line closes the cycle) and an invalid document with repeated
   `Parents:` fields (whose repeated field is independently reported by `04eeea76`).
2. **B2 — Identical-bytes part list skip (`adb9a550` in `docs/trust/change-impact.md`).** When a regular file at
   `.emberdeck/parts/<fingerprint>.json` already holds the exact bytes to write, leave it as it is without rewriting
   it. A symbolic link or non-regular file at a list path is not skipped, and `.emberdeck/parts` existing as a symbolic
   link or anything but a directory still exits 2 before writing or removing any list.
3. **A1 — B2 direct term links (`99c5f7dc` in `docs/trust/confirmation.md`).** Fix the code so B2 names only the
   unbuildable documents that a document itself or a term definition directly links to, while keeping baseline scopes
   transitive (`terms.reached`), and remove the resolved Open issue in `docs/trust/confirmation.md`.
4. **A2 — Naming failing input (`36dd9329` in `docs/validation/validation.md`, `7f33bd0f` in
   `docs/validation/okf-conformance.md`).** Fix every diagnostic site that currently names nothing of the failing
   input — both the seven cases listed in the Open issue and the additional sites found in audit (`# Terms`
   paragraph/heading/ordered list, `Extensions:` ordered/unkeyed entries, `# Open issues` ordered list, `okf-log`
   nested list and entries outside a date heading, `okf-index` list before first heading and non-scalar frontmatter
   key, non-UTF-8 file path in `okf`, and malformed whole-file JSON in storage and configuration loading) — using
   collapsed raw local source without unspecified truncation, and remove the resolved Open issue in
   `docs/validation/validation.md`.
5. **B1 — `Hasher::count` framing (`a1f72efe` in `docs/trust/confirmation.md`).** No specification change is needed:
   hash framing stays design outside the bundle, and the mutant is caught by a behavioural baseline snapshot-collision
   test under `a1f72efe` (distinct document maps `{ "a.md": A, "b.md": B }` and `{ "a.md" + A + "b.md": B }` must not
   share a snapshot name).

## Why

- **A3:** `51e024ad` did not fix which line receives a cycle finding when a requirement has multiple `Parents`
  references on different lines, including a valid single `Parents:` field wrapped across lines. Picking the first
  reference in document order that leads back to the requirement gives a deterministic, exact location directly on the
  offending reference.
- **B2:** The existing `sync` implementation already skips rewriting a part list whose on-disk regular file holds
  identical bytes, which is observable in a read-only `.emberdeck/parts` directory (exit 0 when nothing needs writing
  or removing, and distinct write-failure vs removal-failure tests) and avoids unnecessary rewrites on every confirm.
  Recording this behaviour in `adb9a550` keeps the specification truthful under Rule 14 and `31a34cb1`.
- **A1, A2, B1:** Existing buildable requirements (`99c5f7dc`, `36dd9329`, `7f33bd0f`, `a1f72efe`) already specify
  the desired behaviour; aligning the code and tests closes the documented gaps without adding design details to the
  bundle.
