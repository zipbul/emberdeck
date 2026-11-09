# Codex adversarial review, round 1 (proposal v1), verbatim

**Verdict: proposal v1 is not ready to finalize (inference).** Its mechanical predicates can be decidable, but they do not establish several things their names imply. More seriously, removing links can evade review, stored blob IDs do not guarantee available baselines, and the confirmation workflow does not enforce auditor independence.

I made no repository writes and read no Git history. I exercised the prototype through in-memory inputs with filesystem/Git responses substituted; these are scanner and state-machine tests, not an end-to-end rerun. The environment prohibits temporary-file writes.

Severity assessments and proposed fixes below are **(inference)**. I distinguish observed defects from design preferences.

1. **Blocker — “decidable” is being confused with “correctly identifies code markers.”**

   **Evidence:** The proposal promises mechanical checks “for any language,” while defining marker lines through letters and digits alone ([proposal:19](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/proposal-v1.md:19), [proposal:40](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/proposal-v1.md:40)). Its own results acknowledge a JSON string accepted as a link ([RESULTS:20](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/RESULTS.md:20)).

   **Reproduced:** These all produce a link without an error, with `U` standing for an existing requirement UUID:

   ```text
   JSON:              "ed:U",
                      "other"

   Python string:     s = """
                      # ed:U
                      payload
                      """

   Shell heredoc:     cat <<'EOF'
                      # ed:U
                      payload
                      EOF
   ```

   A fenced example in a Markdown file outside `docs/` also becomes an implementation link.

   **Logic:** A regular-expression predicate over finite text is decidable. Whether matching bytes are a comment, string, heredoc payload, or executable construct requires additional context. The same marker-shaped line occurs in all four. No choice of a longer sentinel eliminates this distinction.

   These are **not false positives against a deliberately defined textual protocol**. They are false links if the promise is “this identifies code comments attached to implementation.”

   **Fix:** Define markers as *reserved textual declarations within an explicit scan scope*. Say that mechanical validation establishes declaration syntax and referential integrity; the AI verifies placement, relevance, and whether the declaration actually occurs in code. If comment recognition itself must have zero false positives in every language, that promise conflicts with the language-independent scanner constraint.

2. **Major — C1 is complete only for an arbitrarily narrow candidate grammar. C2 and C5 contradict their descriptions.**

   **Evidence:** C1 only considers eight or more hexadecimal/hyphen characters; the implementation’s “letter or digit” predicate is ASCII-only ([proposal:44](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/proposal-v1.md:44), [edlink.py:15](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/edlink.py:15)).

   **Reproduced scanner results:**

   | Input, followed by a target unless shown | Result | Assessment |
   |---|---|---|
   | `# ed:123` | No error, no link | Missed malformed intent; outside C1’s narrow predicate |
   | `# ed:zzzzzzzz` | No error, no link | Same |
   | `# ed:U 설명` | Accepted link | C2 misses letters outside the marker |
   | `# ed:U` followed by `变量` then EOF | C5 | Rejects a line containing Unicode letters |
   | `# ed:U` followed by `}` then EOF | C5 | Contradicts the written immediate-next-line definition |
   | `REM ed:U` | C2 | A language-support limitation of the grammar, not a regex bug |
   | `/* ed:U */function f(){return 1}` | C2 | Likewise rejects an inline marker in minified code |
   | Tab-indented marker and target with CRLF | Accepted | This case worked |
   | Marker and target separated by U+2028 within one LF-delimited line | Two scanner lines | Coordinates differ from an LF-based interpretation |

   The proposal says **first line after the group** ([proposal:23](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/proposal-v1.md:23)). The prototype skips nonblank ASCII-alphanumeric-free lines and stops at blanks ([edlink.py:102](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/edlink.py:102)). The question’s “first line with a letter or digit” is a third formulation.

   **Fix:** Specify candidate boundaries, encoding, physical line delimiters, and malformed-token recovery exactly. Recognize the reserved introducer before validating its payload, so short and nonhex payloads cannot disappear. Remove the letters/digits test and implicit target inference; neither is necessary for navigation.

3. **Major — C3 and C4 are sound only after document validation and bundle resolution. The scan scope does not supply those prerequisites.**

   **Evidence:** v15 guarantees UUID uniqueness **within a bundle**, not across a monorepo ([v15:107](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md:107)). The prototype hardcodes `docs`, silently overwrites duplicate IDs in a dictionary, and rejects only the kind `Rules` ([edlink.py:13](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/edlink.py:13), [edlink.py:40](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/edlink.py:40), [edlink.py:111](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/edlink.py:111)).

   **Concrete cases and deductions:**

   - `packages/a/docs` and `packages/b/docs` with separate code roots need explicit ownership. Scanning B’s marker against A’s item map produces a spurious C3.
   - If both bundles contain the same UUID, UUID-only resolution cannot choose one from uniqueness-within-bundle alone.
   - `vendor/example.c`, `dist/app.js`, and `README.md` are included unless excluded by the scan policy. A marker in an example can suppress R1; a vendor marker naming another project’s item can cause C3.
   - Submodules are not handled by the stated command. Git documents explicit submodule recursion and says it cannot be combined with `--untracked`. [Git grep documentation](https://git-scm.com/docs/git-grep)
   - Tracked symlinks are not ordinary source files scanned through their targets; Git’s scanner distinguishes regular files and gitlinks. A symlink-only route to an external source therefore cannot support an implicit “all source” promise. [Git scanner source](https://raw.githubusercontent.com/git/git/v2.47.0/builtin/grep.c)

   **Fix:** Validate bundles first, then resolve against `(bundle identity, item UUID)`. Require explicit code roots, bundle ownership, exclusions, and test roles. Exclude every registered specification bundle. Define generated/vendor/example handling explicitly, and either federate submodule scans at pinned commits or report them as outside scope. Do not follow symlinks implicitly.

   C3 and C4 can then be exact set-membership checks. The present weaknesses do not make those predicates inherently undecidable.

4. **Major — The prototype cannot reliably address arbitrary filenames or report exact occurrences.**

   **Evidence:** Git output is split on newline and colon; paths are decoded as UTF-8 and reopened as text ([edlink.py:68](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/edlink.py:68)). Each marker in a group receives the group’s starting line ([edlink.py:118](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/edlink.py:118)).

   **Reproduced with supplied grep responses:**

   - `src/a:b.py:1:…` makes the scanner open `src/a`.
   - A quoted Unicode path is reopened with its quoting/escape representation.
   - A newline-containing path is split into different paths.
   - An unknown marker on line 2 of a group produces a C3 diagnostic on line 1.

   **Fix:** Enumerate paths with NUL delimiters, retain lossless path representations, and scan immutable file bytes once. Define UTF-8 support or an explicit encoding policy; do not silently replace undecodable content. Preserve individual marker byte offsets and line/column coordinates, separately from group coordinates.

5. **Blocker — Deleting the last marker deletes the obligation to review its removal.**

   **Evidence:** Suspects are generated only for current `(item, file)` pairs. Missing pairs are dropped by the next confirmation ([proposal:61](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/proposal-v1.md:61), [proposal:67](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/proposal-v1.md:67), [edlink.py:131](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/edlink.py:131)).

   **Reproduced:** Starting with a confirmed pair, then supplying no current markers, produces only R1/R2—no S1–S3.

   **Logic:** If another implementation marker remains elsewhere, removing this pair need not produce even R1. Thus deleting an implementation and its marker can remove a blocking suspect rather than create one. This is a state-machine defect, not a judgement about whether deletion is legitimate.

   **Fix:** Compare the union of old and current links. Removed links, disappearing files, and paths leaving the scan scope need an explicit removal suspect. Retain the previous declaration and review evidence until an auditor classifies the removal as replacement, retirement, scope correction, or an implementation gap.

6. **Major — Confirmation identity omits inputs that change what was confirmed.**

   **Evidence:** Records contain file blob, item fingerprint, actor, and time; implementation/test meaning comes from path configuration ([proposal:28](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/proposal-v1.md:28), [proposal:54](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/proposal-v1.md:54)). The prototype’s item fingerprint excludes the title and kind ([edlink.py:38](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/edlink.py:38)).

   **Reproduced:**

   - Reclassifying the same file from implementation to test produces no suspect when its blob and item fingerprint match.
   - Retitling an item leaves its prototype fingerprint unchanged.
   - Changing its enclosing kind also leaves that fingerprint unchanged.

   **Logic:** “Implements this requirement” and “tests this requirement” are different assertions. Changing the classifier must invalidate the former confirmation. Retitling need not invalidate it, but that is a deliberate fingerprint policy, not “item text” equality.

   Item moves introduce another distinction: preserving an ID correctly preserves navigation, but changing its enclosing Purpose or document trust state can change the context available to an auditor.

   **Fix:** Bind confirmation to bundle, item kind, relation role, scanner/schema version, applicable scope configuration, and the reviewed document context. Define exactly which text changes are intentionally normalized. Require current document eligibility separately from link freshness.

7. **Major — Direct S3 fingerprints do not capture specification context changes; S2 deliberately misses dependency changes.**

   **Evidence:** v15 says an item references every item whose change could make it wrong, and requires review of flagged dependants ([v15:116](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md:116), [v15:156](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md:156)). Trust v3 records referenced-item fingerprints ([trust v3:46](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v3.md:46)). Linkage S3 compares only the linked item’s fingerprint; section 6 explicitly excludes changes in other code files ([proposal:63](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/proposal-v1.md:63), [proposal:85](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/proposal-v1.md:85)).

   **Counterexamples by construction:**

   - Requirement Q follows decision D. D changes; Q’s literal text and its code do not. S3(Q) remains closed.
   - A marked function calls `calculate_due_date()` in another file. That function changes; the marked file does not. S2 remains closed.

   These are not false negatives against the *literal triggers*. They are holes if “no open suspects” is presented as a current conformance audit.

   **Fix:** Connect document change-impact review to link review, using referenced-item context or a document-review generation token. Separately, send changed in-scope files without affected links to an AI change-review inbox. The mechanical event is “this file changed without linked review coverage”; the AI decides relevance. No call graph or language parser is required.

8. **Major — Blob IDs are valid content identities, but the proposed storage is not a durable diff archive.**

   **Evidence:** The proposal uses `git hash-object -w` and stores the resulting string in JSON ([proposal:54](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/proposal-v1.md:54)). Git documents that `-w` writes an object; garbage collection retains objects through Git reachability and can prune unreachable objects. An OID string inside an ordinary JSON blob does not create a Git object reference. [Git hash-object](https://git-scm.com/docs/git-hash-object), [Git garbage collection](https://git-scm.com/docs/git-gc)

   **Consequences by construction:**

   - Confirm uncommitted content, subsequently replace it, and leave only its OID in `links.json`: its old bytes have no durable reachability guarantee.
   - Rebase or squash does **not inherently change a blob ID**. The problem is that intermediate reviewed content may no longer be reachable afterward.
   - A shallow clone need not contain an older baseline even when the original repository does. [Git clone](https://git-scm.com/docs/git-clone)
   - A branch merge yielding a third file version must invalidate confirmations for either parent version. Choosing the newest JSON timestamp cannot establish review of that third version.

   There is also a representation problem: Git hashing can apply filters and end-of-line conversion, whereas this scanner reads working-tree text. [Git hash-object](https://git-scm.com/docs/git-hash-object)

   **Fix:** Separate identity from baseline availability. Keep a digest for freshness; when old bytes are unavailable, create “baseline unavailable—full review required” rather than crashing or implying a diff exists. If guaranteed diffs are required, retain deduplicated reviewed bytes as committed ordinary artifacts or in a durable authenticated store. Hash exactly the bytes the scanner and auditor reviewed.

   Merge records as evidence for exact snapshots, never by timestamp precedence. Configuration and combined code changes require review of the resulting snapshot.

9. **Minor — S2 noise is a cost problem; S3 fan-out is mostly necessary work.**

   **Evidence:** The fixture reports S2 for two untouched links after a function is appended, and S3 across six files after a requirement edit ([RESULTS:17](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/RESULTS.md:17)).

   **Assessment (inference):** File-level S2 is conservative, not an incorrect trigger: the file did change. For S3, every linked implementation/test makes a claim about the changed item, so suppressing fan-out would discard review obligations without evidence.

   **Cost reasoning:** For one file of size \(B\) with \(k\) linked items, separate reviews can resend roughly \(kB\) bytes of shared context. One grouped review can send \(B\), the diff, and the \(k\) item contexts once. Similarly, a changed item can be presented once alongside all linked occurrences. This reduces repeated input, not the number of judgements required.

   **Fix/preference:** Keep file-level invalidation initially, but batch reviews by changed file and changed item. Record individual outcomes within the batch. Do not replace it with indentation, brace counting, or “until the next marker” as though those establish semantic independence.

   Explicit source ranges are a possible later preference. They provide exact textual ranges, but changes outside them still need the general change-review inbox from finding 7.

10. **Blocker — Section 5 records an assertion of independent review; it does not enforce one.**

    **Evidence:** The proposal acknowledges it cannot prove who wrote the code ([proposal:75](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/proposal-v1.md:75)). The prototype accepts an arbitrary actor argument and writes the current hashes; it does not require a matching marker, reject existing scanner errors, or verify reviewer identity ([edlink.py:172](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/edlink.py:172)).

    OKF explicitly describes trust tiers as advisory, not access control ([OKF SPEC:403](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md:403)).

    **Logic:** A writer allowed to edit `links.json` or invoke `confirm` with another actor string can produce the same mechanical record as an independent auditor. A different model may offer a different judgement, but model naming alone supplies no provenance or independence guarantee.

    **Fix:** Have a trusted orchestrator invoke the auditor against an immutable snapshot and issue an attestation the writer cannot forge. Record the actual run identity, model/version, reviewed snapshot, per-link verdict, evidence, and test-result references. CI verifies the attestation and snapshot binding.

    Use a fresh reviewer context and require an adversarial evaluation, including counterexamples and relevant tests. If the auditor edits the subject, that edit needs another review. This gives stronger procedural assurance **(inference)**; it still cannot prove semantic correctness.

11. **Major — The gate mixes incomplete implementation with incomplete review, contradicting PRD-first for existing links.**

    **Evidence:** R1/R2 do not block because documents precede code, but every S3 blocks CI, and the stated resolution for disagreement is to fix code ([proposal:67](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/proposal-v1.md:67), [proposal:79](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/proposal-v1.md:79)). v15 explicitly permits a known product gap recorded as an Open issue ([v15:154](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md:154)).

    **Counterexample:** Changing an unimplemented requirement is nonblocking. Changing an already linked requirement blocks until code changes—or an auditor falsely confirms that old code complies. The proposal has no honest “reviewed; implementation pending” outcome.

    The pre-commit scan also reads working-tree and untracked files, not necessarily the staged snapshot. Git distinguishes working-tree searches from `--cached` searches. [Git grep documentation](https://git-scm.com/docs/git-grep)

    **Fix:** Gate on unresolved review, while retaining distinct outcomes:

    - conforms;
    - reviewed mismatch, with a v15 Open issue;
    - legitimate link removal/replacement;
    - unresolved or insufficient evidence.

    A documented pending implementation is not a confirmation of conformance. Whether such a gap may ship is a separate policy decision.

    Pre-commit should validate the staged document-and-code snapshot. Working-tree navigation can include untracked files, visibly labelled. CI should evaluate the exact proposed merge snapshot and its applicable configuration.

12. **Major — R1/R2 describe implementation and testing more strongly than the available evidence supports.**

    **Evidence:** R1/R2 mean absence of a marker in a path category; every non-test file is treated as implementation ([proposal:28](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/proposal-v1.md:28), [proposal:64](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/proposal-v1.md:64)). v15 requirements can bind staff, not only software ([v15:124](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md:124)).

    **Logic:** A requirement with zero code markers may be a staff obligation. A marked test file may contain a disabled test, fixture, or no effective assertion. A Markdown example classified as implementation can remove R1 without implementing anything.

    **Fix:** Name these reports “no implementation declaration” and “no test declaration.” Preserve path-based classification as a mechanical role convention, while requiring the AI to judge applicability and test relevance. Associate test execution evidence with the reviewed snapshot; marker presence must never mean “tested successfully.”

    Nonblocking reports are appropriate for PRD-first **(inference)**, provided missing declarations, accepted gaps, and unknown applicability remain distinct and visible.

13. **Major — Item lifecycle and navigation lack the contracts agents need.**

    **Evidence:** v15 preserves IDs through ordinary edits but replaces them on splits/merges, and logs removals in prose ([v15:107](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md:107), [v15:149](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md:149)). Navigation specifies fields but no machine-output contract ([proposal:33](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/proposal-v1.md:33)).

    **Consequences and fixes (inference):**

    | Operation | Required behaviour |
    |---|---|
    | Rename a file | Report removed and new path identities; offer a move suggestion, but review path-sensitive meaning and test-role changes |
    | Move an item between documents | Resolve its unchanged UUID to the new document; update navigation; independently reevaluate document trust/context |
    | Delete an item | Report dangling code declarations and retain removal evidence |
    | Split/merge items | Old IDs become invalid; require the AI to assign new IDs to relevant occurrences—never blindly replace all old markers with every successor |
    | Query inside a function body | Return file-related declarations, explicitly labelled as such; without ranges/parsing, do not claim the enclosing function’s item |
    | Query unknown UUID/path | Return a structured absence/error, not ambiguous empty output |

    Use versioned JSON/JSONL containing bundle identity, snapshot identity, escaped path, individual marker coordinates, item kind/title/document, role, review state, and scan completeness. Separate `--path` and `--line`; `path:line` is ambiguous for colon-containing filenames.

    Keep requirement and decision links distinct in auditor questions. A decision link supplies rationale or records an implemented choice; it must not satisfy a requirement’s implementation/test report merely by existing.

**Counter-proposal — the parts I would change (inference)**

Keep code-side IDs, document-side product intent, no language parser, and AI-only review. Replace the unreliable attachment inference with a smaller explicit protocol.

- **Marker syntax:** use a delimited token such as `@ed(<uuidv4>)`. Every unescaped `@ed(` in an included file starts a declaration candidate; malformed payloads, missing closing delimiters, and invalid UUIDs are syntax errors. Define a literal escape and fixture-exclusion policy. The exact spelling is a preference; complete token boundaries are the requirement.
- **No character-based comment inference:** permit the token within the language’s appropriate comment wrapper, including `REM` and inline comments. The scanner recognizes the declaration; the auditor checks whether its placement is legitimate. Exact sentinel bytes in literals remain reserved declarations unless explicitly escaped/excluded.
- **Anchor at the declaration:** return its exact location and nearby text. Eliminate “first alphanumeric line,” C2’s outside-letter rule, and C5’s guessed target. A marker at EOF is mechanically navigable; whether it meaningfully links code is an AI question.
- **Explicit scope:** committed configuration selects bundles, roots, roles, encodings, exclusions, and submodule policy. Scan all declared files deterministically. Excluded and unsupported files are visible in a completeness report.
- **Review state:** compare previous and current declarations, including removals. Invalidate on relevant file bytes, item/context fingerprints, role, scope, and policy changes. Add an AI inbox for other changed in-scope files.
- **Batch auditing:** retain conservative file-level S2 and item-wide S3, but share context across per-link judgements.
- **Durable evidence:** retain exact reviewed snapshots or support an explicit full-review fallback when baselines are unavailable. Use independently issued attestations bound to reviewed inputs.
- **Honest outcomes:** distinguish conformance, pending implementation, retired links, and unresolved review. R1/R2 remain absence reports.
- **Snapshot gates:** pre-commit checks staged mechanical validity; CI checks the candidate merge snapshot, attestation validity, and unresolved review. Document-first changes can carry audited pending gaps without pretending existing code conforms.

This design cannot promise universal comment recognition or semantic completeness. It can promise exact recognition of a defined declaration protocol, exact reference resolution within declared scope, and an auditable AI review process.

**What must change before finalization (inference):** settle the lexical and scan-scope contract; close the removal bypass; make baseline loss recoverable; bind confirmation to all relevant inputs and independently established auditor identity; and introduce a PRD-first mismatch outcome. Then replace the current “nine planted errors” demonstration with assertions covering the counterexamples above, staged/worktree divergence, multiple bundles, removal/split/merge, unavailable blobs, and branch merges.

The exact sentinel spelling, explicit ranges, and conservative file-level S2 are preferences. The missing state transitions and unsupported assurance claims are defects.
