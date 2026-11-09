# Codex adversarial review, round 2 (proposal v2), verbatim

**V2 is not final.** It resolves the central declaration-language problem, but gap identity, snapshot consistency, and review evidence still have defects. The prototype also implements substantially less than sections 2–8 claim.

No repository files were written; I read no Git history or excluded files. I ran additional tests entirely in memory, substituting filesystem/Git responses and capturing writes. These are function-level reproductions, not an end-to-end rerun of the supplied 27 scenarios.

Evidence notation:

- **P** = [proposal-v2.md](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/proposal-v2.md)
- **E** = [sim/edlink2.py](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/edlink2.py)
- **T** = [sim/test_v2.py](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/test_v2.py)
- **V** = [format proposal-v15.md](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/review/proposal-v15.md)
- **A** = [trust proposal-v3.md](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v3.md)

All severity judgments, consequences, and proposed fixes below are **inferences**. File references and reproduced results are the supporting evidence.

**Round-1 disposition**

| # | Status | Evidence and remaining issue |
|---|---|---|
| 1. Text declarations versus comment recognition | **Resolved** | P:20–36 explicitly reserves textual declarations and assigns placement judgment to AI. The collision sample is supporting usability evidence, not a correctness proof. |
| 2. Candidate grammar and target inference | **Resolved** | P:31–38,60–64; E:127–145 recognizes every introducer, validates its payload, and reports the declaration itself. No character-based target inference remains. |
| 3. Bundle resolution and scope | **Partly** | Single-bundle restriction is justified; see rebuttal below. P:56 requires prior document validation, but E:118–120 merely loads documents; E:84 still overwrites duplicate IDs. Promised exclusion/submodule/symlink counts are absent from E:233–237. |
| 4. Paths and occurrence coordinates | **Partly** | NUL separation and individual coordinates work by construction, E:105–109,127–145. However, UTF-8 decoding still crashes on non-UTF-8 filenames; reproduced below. |
| 5. Removal bypass | **Partly** | S4 correctly compares old and current link sets, E:183–185. But removal evidence is discarded, and removing the last link loses S6 tracking; findings N2–N3. |
| 6. Confirmation identity | **Partly** | Role, kind, and configuration now participate, P:68–84. Document context remains outside linkage identity; P:145 delegates it to trust without specifying when an old linkage verdict becomes unusable. |
| 7. Referenced context and dependency changes | **Partly** | Direct referenced-item bodies enter the digest, E:95–99. R3 exists, E:194–199. Resolved citation context and the R3 baseline contract remain incomplete; N5 and N8. |
| 8. Baseline availability and merges | **Partly** | Digest verification and full-review fallback resolve baseline loss, P:87–89; E:173–176. The recorded snapshot and diff destination remain inconsistent with working-tree audits; N6. |
| 9. Review cost | **Resolved at design level** | P:111 explicitly batches by file and item. Conservative invalidation is a cost tradeoff, not a correctness defect. |
| 10. Auditor independence | **Partly** | P:115–123 describes a better procedure and admits forgery. The claim that default mode prevents self-review remains overstated; the prototype does not launch an auditor. |
| 11. Pending outcomes and staged checks | **Partly** | `gap` is an honest outcome, P:93–98. Its issue association is insufficient, and staged checking still uses working-tree configuration; N1–N2. |
| 12. R1/R2 overclaim | **Resolved** | P:104–109 correctly describes declaration absence and explicitly disclaims test success. |
| 13. Lifecycle and machine interface | **Partly** | P:140–148 defines useful transitions. JSON-lines output lacks a complete contract, and the implementation omits promised navigation fields and `context`; N8. |

**Rebuttal 3: concede the single-bundle point.**

V:17–18 specifies the approved root `docs/` structure; P:45 explicitly narrows this proposal to one bundle per repository. Multiple independent bundles are therefore outside this design’s required scope. I withdraw the requirement for multi-bundle ownership and composite bundle/UUID resolution.

That concession does not resolve the other parts of finding 3: prior validation, deterministic scope, and completeness reporting remain obligations explicitly claimed by P:46–56. The prototype does not yet fulfill them.

**Rebuttal 10: concede optional strong mode; refute the unconditional self-review claim.**

P:122–123 correctly admits that a local agent can forge unsigned records. Making stronger authentication optional is a defensible design choice **(inference)**. Human approval is not required to obtain independent review.

But these statements are different:

1. A trusted launcher invokes a configured second model in a fresh context.
2. Two configuration strings differ.
3. A committed record proves that independent review happened.

Only the first describes the proposed default procedure. The second does not establish the first or third **(inference)**.

The prototype accepts an auditor string and a verdict file from its caller, E:203–211,243–244. It neither invokes the configured auditor nor compares configured writer and auditor during `check`, E:233–237. Test G1 only proves that one supplied string equal to `writer` is rejected, T:239–245.

The “only CI” argument is also too strong: preventing writer forgery requires a trust boundary outside the writer’s control, not necessarily CI. A protected orchestrator could provide that boundary **(inference)**. More importantly, signing whatever an agent supplies would authenticate the signer without establishing independent review **(inference)**.

**Fix:** describe default mode as a cooperative, enforced-launch procedure with unauthenticated stored evidence. Validate required configuration, resolve model identity rather than command-string inequality, actually launch the auditor, and record its observed identity. Strong mode should additionally authenticate that execution and its exact inputs. Do not claim resistance to a writer controlling the launcher or configuration.

**New and residual findings**

**N1 — Major: “staged snapshot” is a mixture of staged and working-tree inputs.**

Evidence:

- `config()` reads the working-tree file, E:35–43.
- `scan(staged=True)` still calls that function, E:118–120.
- Staged bundle loading enumerates **every tracked path** beneath the bundle and decodes all of them as text, E:62–69. Working-tree loading instead selects `*.md`, E:66.

Reproduced:

```text
staged malformed declaration hidden by worktree exclude: []
staged bundle with PNG: UnicodeDecodeError
```

For the first case, staged source contained `@ed(bad)` while the supplied working-tree configuration excluded `src/**`. No C1 remained.

**Fix:** read configuration, bundle documents, and source bytes through one snapshot abstraction. Define which bundle paths are documents and apply the same selection in every mode. Invoke document validation before linkage checks. Add staged/worktree divergence tests for configuration and documents, not just source markers.

**N2 — Major: a `gap` is associated with an item, not with “its Open issues bullet.”**

P:85 promises S6 when **its** bullet disappears. But P:70–76 specifies no bullet identity in the review entry. The prototype stores a bundle-wide set of referenced item IDs, E:60,92–93, and checks only membership, E:181–182,218–219.

Reproduced:

```text
remove gap A but keep gap B, open_refs equal: True
remaining unrelated issue suppresses S6: []
issue in another document accepted as ref: True
```

Two distinct gaps affecting the same requirement are sufficient. Delete the bullet documenting the reviewed gap; the unrelated bullet keeps S6 closed. The cross-document case also contradicts P:94’s “in the item's document.”

**Fix:** record an explicit association with the particular issue evidence, including document and content identity. Reopen review when that evidence disappears or changes. Stable bullet IDs are one possible implementation, not a required format change. Verify the relevant `Affects:` relationship rather than collecting every reference on every issue bullet.

**N3 — Major: removal erases its evidence and can erase gap tracking.**

P:97–98 deletes the active entry and permits a lost implementation to survive merely as an Open issue.

The prototype deletes the link immediately, E:215–217. Its run record retains only reviewer, commit, and count, E:211. The removal verdict’s link identity and evidence are not retained.

Reproduced after a removal carrying `"evidence": "removal rationale"`:

```text
links: {}
runs: { ... {by: ..., commit: HEAD, count: 1} ... }
```

Neither the removed link nor its rationale remained in the stored review data.

Separately, S6 only examines **current links**, E:167–182. Once the last link is removed, a lost-implementation issue has no surviving gap entry to monitor. Deleting that issue later cannot trigger S6 through this state machine **(inference from E:167–185)**.

**Fix:** separate active link state from retained review events. Preserve removal identity, previous evidence, verdict, and rationale. Track unresolved reviewed gaps independently of whether a code link still exists.

**N4 — Blocker for the claimed gate: audit results are not validated, and the promised auditor execution is absent.**

Beyond the independence problem:

- E:203–224 does not reject scanner errors before recording verdicts.
- It does not validate the verdict enum.
- It does not require that a submitted link be a current declaration or a legitimate removal candidate.
- Evidence defaults to an empty string, E:222.
- Run records omit the per-link inputs and evidence promised by P:117–118.

Reproduced:

```text
invalid verdict accepted: banana
```

A caller-supplied auditor different from the writer was also accepted without any configured-auditor execution.

**Fix:** implement the launcher and validate its response against the exact issued review batch. Reject unknown verdicts, extraneous links, invalid transitions, and invalid input snapshots. Missing or inconclusive results must remain unresolved. Retain the complete run evidence. Until then, describe this prototype as a state-machine simulator, not an implementation of audit section 6.

**N5 — Major: “item text” does not consistently include the context that its references resolve to.**

P:71–73 hashes physical lines beneath item headings. E:95–99 adds directly referenced item bodies but not resolved footnote definitions or source metadata.

V:142–143 makes source footnotes part of the evidence for claims. A:49–53 explicitly preserves footnote definitions after Open issues in its fingerprint.

Reproduced with an item containing `[^source]` and its definition after `# Open issues`:

```text
source URL after Open issues changed, digest equal: True
```

Conversely, with no following section heading, trailing footnote definitions are accumulated into the final item’s body, E:79–91. Thus document layout determines which item receives citation evidence **(inference from that parser)**.

P:145’s delegation to trust does not specify that a changed document’s later reapproval refreshes existing code-link review. Trust approval expressly does not attest code conformance, A:19–23.

**Fix:** define a semantic-free, deterministic review-context digest: normalized item fields, referenced-item fields, and resolved citation dependencies. Specify how document context changes invalidate or suspend linkage verdicts. Preserve title normalization; changing titles alone need not reopen review.

**N6 — Major: the commit baseline fallback is sound, but snapshot identity and diff destination are not settled.**

P:87–89 uses:

```text
git diff <commit> -- <path>
```

That command does not explicitly name the reviewed destination snapshot. Meanwhile, default scanning reads working-tree bytes, E:112–125, but `audit` records `HEAD` as the run’s snapshot commit, E:209–221.

Therefore an audit of uncommitted bytes can record a commit that does not contain those bytes **(inference)**. Checking the old baseline’s digest protects the old side; it does not bind the diff’s new side to the reviewed snapshot.

**Fix:** choose an immutable review snapshot first. Generate scans, item/configuration digests, auditor input, and diffs from that snapshot. Record its actual identity. Keep the full-file fallback when the old baseline is unavailable; that part needs no redesign.

**N7 — Major: scope completeness remains unobservable, and path encoding remains lossy.**

P:49–51 promises scanned/excluded counts and reporting of submodules and symlinks. But:

- E:105–109 enumerates only files matching the introducer.
- E:126 adds only those files to `files`.
- E:236 reports `len(files)` as the file count.
- No excluded/submodule/symlink counts are emitted.
- E:108 decodes paths as strict UTF-8.

Reproduced:

```text
non-UTF8 path: UnicodeDecodeError
```

Thus a marker-bearing-file count is presented where the proposal promises scan completeness.

**Fix:** enumerate and classify the snapshot’s paths independently of marker discovery. Report scanned, excluded, binary, symlink, and submodule categories with defined meanings. Preserve path bytes losslessly, or explicitly reject unsupported path encodings with structured diagnostics.

**N8 — Minor: JSON-lines and R3 remain underspecified interfaces.**

P:132–138 promises versioned navigation containing review state and context. E:245–261 emits neither for `where`; `context` has no implementation. `audit` prints a bare run ID, E:244, despite the file-level “Outputs JSON lines” claim, E:5. `check` and `suspects` have no implemented combined CI-gate command; `suspects` does not set a failure status for open suspects, E:238–242.

R3 only runs when the caller supplies `base`, E:194–199. P:106 does not define which base is authoritative, how missing history is handled, or whether absence of a base means “not evaluated.”

**Fix:** specify record types, required fields, snapshot identity, completeness, structured failures, and exit statuses. Define the CI entry point. Define R3’s base selection and emit explicit unavailable/not-evaluated status instead of silently omitting it.

**Defects versus preferences**

- **S5 on every configuration change:** conservative, not intrinsically incorrect. E:42–43 hashes raw JSON, so whitespace changes can reopen every link. Canonicalizing effective configuration or narrowing affected links is an optimization preference. Silently missing a meaningful scope change would be a defect.
- **R3 being nonblocking:** acceptable under P:26–27’s limited assurance claim. A nonblocking report must not be described as completed review of dependency changes. The missing baseline/output contract is the defect.
- **Title exclusion, file-level S2, exact marker spelling, and optional strong mode:** defensible choices. They do not need reversal to finalize v2.
- **The collision sample:** useful evidence for choosing a reserved token. It does not establish independence, completeness, or semantic correctness.

**Verdict and minimum finalization changes**

V2 needs these changes before finalization **(inference)**:

1. Make staged checks and audits consume one explicit snapshot, including configuration and validated documents.
2. Bind gaps to particular issue evidence; retain gaps and removal events independently of active links.
3. Implement and validate the configured auditor execution; narrow default-mode assurance claims.
4. Define complete item/context fingerprints and their relationship to document trust.
5. Finish scope/path handling and the machine-output/CI/R3 contracts.
6. Add regression assertions for the reproduced failures above and distinguish implemented behavior from simulated behavior.

No language parser, multi-bundle support, mandatory human approval, or mandatory strong mode is necessary to make those corrections.
