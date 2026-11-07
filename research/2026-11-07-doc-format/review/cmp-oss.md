# emberdeck v2 proposal (v4) vs MADR, Kubernetes KEPs and Rust RFCs

Date: 2026-11-07. Reviewed: `review/proposal-v4.md`. In scope: body sections, item format, IDs and trace rules. Out of scope: approval workflow, validator rules, code↔doc linkage, package boundaries. Owner-approved constraints 1–5 are treated as fixed.

Conventions:
- Every factual claim is quoted and linked to a pinned commit or URL (list in §6).
- **[measured]** marks a count I computed over the cloned corpus. The scripts are in `review/scripts/*.py`.
- **Inference:** marks my own judgment.

---

## 0. Sources and method

| Source | Pinned at | Used for |
|---|---|---|
| `adr/madr` (MADR 4.0.0 + `develop`) | `ba75bb1b` (2026-08-28) | template, process docs, MADR's own ADRs |
| `adr/adr.github.io` | `4f9bd9ea` (2026-11-02) | ADR definitions, practice links |
| `kubernetes/enhancements` | `72907dea` (2026-11-06) | KEP template, `kep.yaml`, KEP-0000, KEP-617, KEP-1635, 686 KEPs |
| `rust-lang/rfcs` | `3bdcd22f` (2026-11-01) | `0000-template.md`, README, team policies, 644 RFCs |
| rustc-dev-guide | live, 2026-11-07 | stabilization guide and report template |
| JabRef `docs/decisions`, `docs/code-howtos/requirements.md` | `f70af167` / `38b6393a` | real MADR documents from a third-party project |
| OKF SPEC v0.2 | `0b87c52c` (2026-08-21) | checking the proposal's own OKF citations |
| Nygard 2011; Zimmermann 2023 (MADR co-author) | live, 2026-11-07 | origin of ADRs; documented MADR anti-patterns |

Real filled-in documents read:
- **MADR:** MADR's own ADR-0008, -0009 and -0018; JabRef ADR-0059, -0072 and -0073.
- **KEP:** KEP-753 (sidecars, implemented); KEP-3726 (app protocols, docs-only); KEP-536 (replaced). Also the meta-KEPs 0000, 617 and 1635.
- **Rust:** RFC 3617, 3668 and 3498. Also RFC 1201, 0769 and 3516 for how supersession is recorded.

---

## 1. MADR (Markdown Architectural Decision Records)

1. **Kinds and levels.** There is one kind: "An *Architectural Decision Record (ADR)* captures a single AD and its rationale" ([adr-site]). Together these form a "*decision log*" ([adr-site] L13). There are no levels. "MADR does not enforce any repository or directory organization structure" ([madr-index] L147). Categories are optional subfolders ([madr-0010]). There are four template variants: full, minimal, bare and bare-minimal ([madr-readme] L9-12).

2. **IDs.**
   - Files use `NNNN-title-with-dashes.md`, where "`NNNN` is a consecutive number and we assume that there won't be more than 9,999 ADRs in one repository" ([madr-index] L117-125).
   - "ADRs have to take a unique identifier" ([madr-0002] L10), but the heading carries only the title.
   - With categories, "numbers of ADRs are no longer unique throughout the repository, but locally within a category only" ([madr-index] L166).
   - Nygard: "Numbers will not be reused" ([nygard]).
   - Inside an ADR there are no IDs. Options are identified by repeating their names "because 1) there is no markdown standard for identifiers, 2) the document is harder to read if there are multiple options which must be remembered" ([madr-0006] L24).

3. **Traceability.**
   - Links between ADRs go in prose under "More Information" ([madr-0009] L26). MADR names the cost: "Good, because provides freedom to the user / Bad, because parsing gets harder" ([madr-0009] L39-41).
   - The status can name a successor: `superseded by ADR-0123` ([madr-tpl] L3). Since 4.0.0-beta the link is gone: "Only identifier should be put" ([madr-changelog] L45).
   - The template has no field for requirements. The MADR co-author's guidance is to "trace the decision back to requirements" ([zimmermann]).
   - Real use: JabRef adds OpenFastTrace IDs to its MADRs: `` `adr~shared-changes-are-not-undoable~1` ``, `Needs: impl` ([jabref-0072] L8-10), and code tags `[impl->adr~…~1]` (L48). Its requirements use `Covers:` for parent links ([jabref-req] L124).

4. **Decisions, rationale and supersession.**
   - Template sections: Context and Problem Statement, Decision Drivers (optional), Considered Options, Decision Outcome ("Chosen option: …, because {justification…}"), Consequences ("Good, because… / Bad, because…"), Confirmation, Pros and Cons of the Options, and More Information ([madr-tpl]).
   - The minimal variant keeps Context, Options and Outcome; Consequences is optional ([madr-tpl-min]).
   - The ADR site's view: "the *considered options* with their pros and cons are crucial" ([adr-templates] L34).
   - Superseding: Nygard: "If a decision is reversed, we will keep the old one around, but mark it as superseded" ([nygard]). MADR expresses this through the `status` value.

5. **Acceptance and verification.**
   - The `### Confirmation` heading ([madr-tpl] L42) asks: "Describe how the implementation / compliance of the ADR can/will be confirmed. Is there any automated or manual fitness function?"
   - MADR chose "Confirmation" over "Verification" because "'verification' is often bound to a formal tool or formal procedure. We wanted to enable also less formal checks" ([madr-0018] L25-29).
   - Real use: JabRef ADR-0059's Confirmation names specific tests. ADR-0072's names a code tag ([jabref-0059] L48; [jabref-0072] L46-48).

6. **Sources.** There is no sources field. Context says "Consider adding links to collaboration boards or issue management systems". More Information says "provide additional evidence/confidence for the decision outcome" ([madr-tpl]). Real ADRs use inline links, for example MADR-0001's links to opensource.stackexchange ([madr-0001]) and JabRef-0073's links to Fowler.

7. **Lifecycle.**
   - Status is per document, in optional front matter: `"{proposed | rejected | accepted | deprecated | … | superseded by ADR-0123}"`. The list is open-ended ("…") ([madr-tpl] L3).
   - MADR's own ADR names the weakness: "Bad, because pretends to be more accurate than it can be (e.g., possible status values)" ([madr-0013] L53).
   - Items have no status. **[measured]** Of MADR's own 19 ADRs, 1 has `status:`, with the value `on hold`, which is not in the template list ([madr-0003] L4). 9 of 19 have Decision Drivers, 1 has Consequences and 1 has Confirmation.

8. **Open questions.** There is no section. The record is a question: "You may want to articulate the problem in form of a question" ([madr-tpl]). "More Information" can say "if/when it should be re-visited". The `proposed` status covers an unsettled decision.

9. **Scope, non-goals, motivation, alternatives, drawbacks, prior art.**
   - Scope sits in Context: "Make the scope of the decision explicit" ([madr-tpl]).
   - Motivation is Context. Alternatives are Considered Options plus Pros/Cons. Drawbacks are the "Bad, because" consequences.
   - There is no Non-goals section and no Prior-art section.

10. **Documented criticisms** (from MADR co-author Olaf Zimmermann, [zimmermann], updated 2026-09-03):
    - "Mega-ADR: A lot of detailed information about the architecture is stuffed into several multi-page ADRs". The remedy is "Move the detail design to a separate document."
    - "Blueprint or Policy in Disguise: The writing style is not that of a journal reporting activities and their outcome, but reminds readers of a cookbook or law."
    - "Free Lunch Coupon: No consequences are documented". "Sprint: Only one option is considered".
    - On maintenance, he says only that one "may want to mark certain ADRs as outdated and superseded by other ones". He does not cover it in depth.

**What real MADRs show** (inference from the six read):
- The short form (Context, Options, Outcome) dominates in MADR's own log.
- JabRef's ADRs are long. JabRef-0073 includes a 4-step admin runbook under More Information, close to Zimmermann's "Blueprint/Mega-ADR".
- A project that needed traceability added item IDs with a revision suffix on top of MADR.

---

## 2. Kubernetes KEPs

1. **Kinds and levels.**
   - There is one kind per enhancement. "A KEP attempts to combine aspects of – a feature, and effort-tracking document – a product requirements document – a design document into one file" ([kep-0000] L43-51).
   - Levels are organisational only. "Almost all KEPs should go into SIG subdirectories", with root-level KEPs for "KEPs about KEPs" ([kep-readme] L46-49). SIGs "have the freedom to customize the KEP template" ([kep-0000] L115-116).

2. **IDs.**
   - "KEPs are now prefixed with their associated tracking issue number. This gives both the KEP a unique identifier and provides an easy breadcrumb" ([kep-readme] L64-66). The directory is `NNNN-short-descriptive-title`, "where `NNNN` is the issue number (with no leading-zero padding)" ([kep-tpl] L22-24).
   - Why: KEP-617 moved away from date-based names and lists "Fix [KEP numbering races] by using the GitHub issue number" ([kep-617] L168).
   - Stability: "We will not retroactively change existing KEPs, so as to not break external links".
   - Inside a KEP there are no IDs. Goals, Non-Goals and graduation criteria are plain bullet lists ([kep-tpl] L187-199, L378-404).

3. **Traceability.**
   - Document-level fields in `kep.yaml`: `see-also` and `replaces` ([kep-yaml] L18-22). KEP-0000 also defines `superseded-by` ([kep-0000] L192-202).
   - Back-links were never maintained: "The `superseded-by` field is never set and can be implied by the corresponding `replaces` field" ([kep-617] L141-142). **[measured]** 280/686 `kep.yaml` files use `see-also`, 44 use `replaces` and 13 use `superseded-by`.
   - Code: `feature-gates` and `metrics` in `kep.yaml` ([kep-yaml] L42-51). The Test Plan holds links to test sources and testgrid ([kep-tpl] L328, L347).

4. **Decisions, rationale and supersession.**
   - There is no decision item type. Decisions sit in Proposal and Design Details prose. The KEP has an "Alternatives" section ("What other approaches did you consider, and why did you rule them out?") and a "Drawbacks" section ("Why should this KEP _not_ be implemented?") ([kep-tpl] L810-822).
   - Real use: KEP-753 records sub-decisions as headings with inline alternatives and pros/cons, for example "Reuse of `restartPolicy` field and enum … *Alternative* is to introduce a new field… Pros… Cons…" ([kep-753] L453-472). Its alternatives say "This alternative was rejected for the following reasons" (L1919-1933).
   - Supersession while the feature is in progress: "If new details emerge that belong in the KEP, edit the KEP. Once a feature has become 'implemented', major changes should get new KEPs" ([kep-tpl] L54-57). KEP-617 formalised "one feature or enhancement gets one KEP, which is updated over its whole lifecycle" ([kep-617] L147-148).
   - Real use: KEP-536 has `status: replaced`, no `superseded-by`, and prose "This KEP has been replaced by [KEP 2433 …]" ([kep-536] L30). KEP-2433 carries `replaces`.

5. **Acceptance and verification.**
   - Goals: "How will we know that this has succeeded?" ([kep-tpl] L190-191).
   - Test Plan: prerequisite, unit, integration and e2e tests with links ([kep-tpl] L257-347).
   - Graduation Criteria per stage. "GA criteria must not include any functional, security, monitoring, or testing requirements. Those must be beta requirements" ([kep-tpl] L404).
   - Release Signoff Checklist and the Production Readiness questionnaire ([kep-tpl] L136-151, L453-795).
   - Real use: KEP-753's GA criteria are "All known issues are fixed / Production use feedback addressed" ([kep-753] L1225-1228). KEP-3726's Test Plan is "N/A".

6. **Sources.** Links only. Motivation "can optionally provide links to [experience reports]". The checklist asks for "Supporting documentation—e.g., additional design documents, links to mailing list discussions" ([kep-tpl] L180-184, L151). There is no per-claim citation scheme.

7. **Lifecycle.**
   - Document `status` has 7 values ([kep-0000] L207-219), separate from feature `stage` (`alpha|beta|stable`, plus `deprecated|disabled|removed` in the validator, [kep-api] L35-50) and per-stage `milestone` ([kep-yaml] L27-38).
   - An "Implementation History" section records "when the KEP was retired or superseded" ([kep-tpl] L797-808).
   - **[measured]** Distribution: implemented 303, implementable 296, provisional 62, withdrawn 11, replaced 6, rejected 3, deferred 1.
   - A validator enumerates `ValidStatuses` ([kep-api] L74-91). Even so, 4 `kep.yaml` files on master carry off-enum values: `imlpemented`, `removed`, `superseded` and the unedited template placeholder.
   - Items have no status. The only exception is UNRESOLVED blocks (point 8).

8. **Open questions.**
   - Inline markers: `<<[UNRESOLVED optional short context or usernames ]>> … <<[/UNRESOLVED]>>` ([kep-tpl] L40-48).
   - The documented reason: "There is a perception that 'merge and iterate' can be used to avoid dissent… without reading the entire history of PRs on a KEP, exactly what is 'under debate' is not clear" ([kep-617] L83-87).
   - **[measured]** 24 KEP READMEs contain live UNRESOLVED blocks (outside HTML comments). 3 of them are `implemented`. Example: KEP-3726 is `implemented`/`stable` and still has an open block at L141-147 ([kep-3726]).

9. **Scope, non-goals, motivation, alternatives, drawbacks, prior art.**
   - Goals, plus Non-Goals ("Listing non-goals helps to focus discussion and make progress"), Motivation, Risks and Mitigations, Drawbacks and Alternatives ([kep-tpl]). There is no prior-art section in the template.
   - **[measured]** Non-Goals heading: 625/686 (91%), 34 of them empty. `## Drawbacks`: 475 KEPs, 188 empty or "N/A" (≈40%).

10. **Documented criticisms.**
    - KEP-0000 Drawbacks: "Any additional process has the potential to engender resentment… the KEP process introduces an unreasonable bottleneck". Also: the template "may be a heavy burden for non-native English speakers" ([kep-0000] L275-294).
    - KEP-617: "KEP artifacts are difficult to navigate. It's hard to find which KEPs are in which states and to know what is considered undecided." Also: "Almost no KEPs actually set `editor`". And: "The `last-updated` field can be derived from git history" ([kep-617] L50-52, L136-140).
    - KEP-1635: "once a REST API is on by default, the incentive to further stabilize appears to diminish" ([kep-1635] L67-70).
    - Template burden **[measured]**: KEP-3726, a documentation-only KEP, repeats "N/A / This KEP does not plan to change code, just documentation." 9 times and leaves Graduation Criteria and Alternatives empty ([kep-3726] L160-231).

---

## 3. Rust RFCs

1. **Kinds and levels.**
   - There is one kind (RFC), for "substantial" changes ([rfc-readme] L37-45). The same template covers language, library and policy RFCs: "For policy RFCs, this section should provide an example-driven introduction" ([rfc-tpl] L34).
   - Lighter channels exist beside it: "Minor additions to `std`: these only require an ACP" ([rfc-readme] L56). "Most compiler decisions that go beyond the scope of a simple PR are done using MCPs, not RFCs" ([rfc-compiler] L11-12).
   - There are no hierarchical levels. A multi-page RFC uses a subdirectory ([rfc-genbook] docstring).

2. **IDs.**
   - RFC number = PR number: "Don't assign an RFC number yet; This is going to be the PR number and we'll rename the file accordingly" ([rfc-readme] L106-108, L116-118).
   - A second ID: "Feature Name: (fill me in with a unique ident, `my_awesome_feature`)" ([rfc-tpl] L1).
   - Sections have stable anchors through link reference definitions such as `[summary]: #summary` ([rfc-tpl] L7). There are no item IDs.

3. **Traceability.**
   - The header carries `RFC PR` and `Rust Issue`/`Tracking Issue` ([rfc-tpl] L3-4). "Every accepted RFC has an associated issue tracking its implementation" ([rfc-readme] L213-215).
   - RFC-to-RFC links are prose links, for example `[RFC 3498]` in RFC 3617 ([rfc-3617] L60). RFC 3668 uses a footnote: "This RFC reworks the 'async closures' section of [RFC 2394]" ([rfc-3668] L2).

4. **Decisions, rationale and supersession.**
   - The RFC as a whole is the decision. Its disposition is "merge, close, or postpone" via FCP. "If the reasoning is not clear from the discussion in thread, the sub-team will add a comment describing the rationale" ([rfc-readme] L135-137, L203-205), so part of the rationale can live outside the document.
   - Template prompts: "Why is this design the best in the space of possible designs? What other designs have been considered and what is the rationale for not choosing them? What is the impact of not doing this?" ([rfc-tpl] L55-57).
   - Supersession: "once accepted, RFCs should not be substantially changed. Only very minor changes should be submitted as amendments. More substantial changes should be new RFCs, with a note added to the original RFC" ([rfc-readme] L185-189). "The RFC should be standalone and reference the original, rather than modifying the existing RFC" ([rfc-lang] L29-31).
   - Real use: RFC 1201 heads its text with "This RFC was previously approved, but later **withdrawn** … superseded by RFC 2972" ([rfc-1201] L6-8). RFC 0769: "## History 2015.09.18 -- This RFC was partially superseded by [RFC 1238]" ([rfc-0769] L5-8). RFC 3516: "Note: this supersedes [RFC 1977]" ([rfc-3516] L13).

5. **Acceptance and verification.**
   - Not in the RFC itself. At the RFC stage, the reference-level section must show that "Corner cases are dissected by example" ([rfc-tpl] L43).
   - Verification happens at stabilization. "The stabilization report is typically posted as the main comment on the stabilization PR". The Reference "must be updated, in full detail, and a member of the lang-docs team must review and approve" ([rustc-stab]).
   - The report template has "Coverage: Summarize the test coverage of this feature", "Answers to unresolved questions" and "Post-RFC changes: What other user-visible changes have occurred since the RFC was accepted?" ([rustc-stab-tpl]).

6. **Sources.**
   - The Prior art section (added by [rfc-2333]) asks about "Papers: Are there any published papers or great posts that discuss this?" ([rfc-tpl] L69). It warns that "precedent… does not on its own motivate an RFC" (L74).
   - There is no per-claim scheme. Real RFCs use link references. Their footnotes are side notes, not citations (RFC 3498: 3 footnotes, all notes; RFC 3668: 4).

7. **Lifecycle.**
   - The state lives in GitHub, not in the file: PR open → FCP ("lasts ten calendar days") → merged ("active") or closed or postponed ([rfc-readme] L153-160, L227-243). "Being 'active' is not a rubber stamp" (L166).
   - Withdrawal is written into the text after the fact (RFC 1201).
   - Items have no status.

8. **Open questions.**
   - The "Unresolved questions" section asks: "What parts of the design do you expect to resolve through the RFC process before this gets merged? / …through the implementation… before stabilization? / What related issues do you consider out of scope…?" ([rfc-tpl] L77-82).
   - Resolution is recorded in the stabilization report under "Answers to unresolved questions" ([rustc-stab-tpl]).
   - Real use: RFC 3617: "We leave as an open question which of these two syntaxes we should choose" ([rfc-3617] L943-956). RFC 3668: "which should be decided before stabilization, and the stabilization report can re-confirm" ([rfc-3668] L673-694).
   - **[measured]** 218/249 RFCs since #2333 have the section. In 68 of those it is empty or "None".

9. **Scope, non-goals, motivation, alternatives, drawbacks, prior art.**
   - Sections: Summary, Motivation ("one of the most important sections"), Guide-level and Reference-level explanation, Drawbacks ("Why should we *not* do this?"), Rationale and alternatives, Prior art, Unresolved questions (its third bullet is the out-of-scope list) and Future possibilities ([rfc-tpl]).
   - Future possibilities is "a permanent space to idea-dump" ([rfc-2561]) and "is not a reason to accept the current or a future RFC" ([rfc-tpl] L100-103). There is no explicit Non-goals section.
   - **[measured]** Adoption since #2333 (n=249): Drawbacks 87%, Rationale & alternatives 83%, Prior art 81%, Unresolved 87%, Future possibilities 67%. Drawbacks is empty or "None" in only 19/219.
   - The template is advisory. RFC 3498 uses Background / Solution / Appendices with no Drawbacks or Alternatives heading ([rfc-3498]).

10. **Documented criticisms** (from the process documents themselves):
    - "We cannot expect every merged RFC to actually reflect what the end result will be at the time of the next major release" ([rfc-readme] L179-183).
    - "The RFC repository is not intended as a reference manual" ([rfc-lang] L23-25).
    - Weight: compiler decisions moved to MCPs ([rfc-compiler] L11-12). "The process is intended to be as lightweight as reasonable" ([rfc-readme] L249-251).
    - Part of the record lives only in the PR: "do not squash or rebase commits after they are visible on the pull request" ([rfc-readme] L133-134).

---

## 4. Side-by-side

| Dimension | MADR | KEP | Rust RFC | **Proposal v4** |
|---|---|---|---|---|
| Kinds/levels | 1 kind (ADR), flat, optional category folders | 1 kind (KEP) = PRD + design + tracking; SIG folders | 1 kind; ACP/MCP for lighter changes | 3 types (Project/Domain/Feature); Feature = PRD + ADR + spec |
| Doc ID | `NNNN` sequential, local per category | tracking-issue number | PR number + feature ident | OKF path (concept ID) |
| Item ID | none (names, by design) | none | none (section anchors) | **UUIDv4 per requirement/decision** |
| Item trace | prose links | doc-level `see-also`/`replaces` | prose links | `Derived from` field + "Follows decision <uuid>" prose |
| Decision record | whole doc | prose in Proposal/Design + Alternatives | whole doc | Decision item (Statement/Rationale/Alternatives/Consequences) |
| Reversal | mark superseded, keep old | `replaced` + `replaces`; edit freely until implemented | new RFC + note on old | edit in place; withdrawn option goes to Alternatives; git history |
| Verification | Confirmation | Test Plan + Graduation + PRR | stabilization report (outside RFC) | BCP 14 Statement; `# Examples`; linkage out of scope |
| Sources | inline links | inline links | Prior art + links | per-claim footnotes keyed to `sources[].id` |
| Lifecycle | doc status (open list) | doc status + stage + milestones | GitHub PR state | OKF doc `status` (draft/stable/deprecated) |
| Open questions | none (`proposed`) | inline UNRESOLVED blocks | Unresolved questions section | **none** |
| Non-goals | in Context | Non-Goals section | 3rd bullet of Unresolved | folded into Purpose |
| Drawbacks/alternatives | Bad-because / Options | Drawbacks / Alternatives | Drawbacks / R&A | per-decision Consequences / Alternatives |
| Prior art | — | — (KEP-0000 has one) | section | via footnoted Rationale |

---

## 5. Against the proposal

### (a) Content these processes capture that the proposal has no place for

| # | Content | Who captures it | Does it matter for a hobby OSS framework? |
|---|---|---|---|
| a1 | **Open / unresolved questions** | Rust (section, 87%), KEP (UNRESOLVED blocks, created because what was "under debate" was "not clear" — [kep-617] L83-87) | **Yes (medium-high).** OKF status is per document and only draft/stable/deprecated ([okf] §5.4), so "settled except X" cannot be said. **Inference:** the docs are written PRD-first and then implemented by AI agents. An unsettled statement written as a BCP 14 MUST would be implemented as settled. |
| a2 | **Signal that a referenced item was reversed** | Nygard/MADR (superseded status), KEP (`replaced`), Rust (new RFC plus a note on the old one); JabRef/OFT (revision suffix `~1`, used so "updates in Markdown also require updates to the relevant code", [jabref-req] L47, L79-83) | **Yes (medium).** The proposal keeps the UUID "across edits". **Inference:** if a decision is reversed in place, every "Follows decision <uuid>" and `Derived from` still resolves, but now points at the opposite meaning. Nothing marks the dependent items for re-review. |
| a3 | Decision context / problem statement | MADR (mandatory even in the minimal variant, [madr-tpl-min]); Nygard Context | Low. The proposal merged it into Rationale, and Purpose plus neighbouring items supply context. **Inference:** the example title "One evaluator in two phases" names only the solution, while MADR asks for a title "representative of solved problem and found solution" ([madr-tpl]). A one-clause problem statement in Rationale is enough. |
| a4 | Confirmation / test plan / graduation | MADR Confirmation, KEP Test Plan + Graduation, Rust stabilization report | Low as a format field. Requirements are BCP 14 statements, and checking them belongs to code↔doc linkage (out of scope). **Inference:** a decision is confirmed through the requirements that "Follow" it. A decision that no requirement follows has no confirmation path; that is a validator concern (out of scope). |
| a5 | Feature maturity (alpha/beta/stable) | KEP `stage` + milestones; Rust unstable → stable | Medium for a framework's public API, but it is frontmatter/OKF territory, outside this review's scope. Noted only. |
| a6 | Non-goals as their own list | KEP (91% of KEPs, mostly filled) | Low. Purpose holds them ("If-Range is out of scope"). **Inference:** a non-goal worth defending is a Decision with Alternatives. |
| a7 | Feature-level drawbacks, risks | Rust Drawbacks, KEP Drawbacks + Risks | Low. Per-decision Consequences covers them. KEP's Drawbacks is empty in ≈40% of KEPs **[measured]**. |
| a8 | Prior art section | Rust | Low. The footnote rule already covers external facts, and prior art can go in a decision's Rationale or Alternatives. |
| a9 | Future possibilities | Rust | None. An idea dump fits the issue tracker better. Rust itself says it "is not a reason to accept". |
| a10 | People: authors, approvers, decision-makers, RACI | KEP, MADR | None for a single owner. The approval workflow is out of scope. KEP-617 found such fields went unused (`editor`). |
| a11 | Implementation history | KEP | None. OKF `docs/log.md` plus git cover it. KEP-617 itself says dates "can be derived from git history". |

**Minimal fixes, if adopted (suggestions):**
- **a1:** an optional `# Open questions` section in each doc type, omitted when empty. Each bullet names the affected item UUIDs. A question is deleted when resolved, and the outcome is written into the item. Prefer a section over inline markers: KEP's inline blocks outlived the decision (KEP-3726 is implemented and still has one).
- **a2:** one ID rule: "a change of a Statement's meaning gets a new UUID; refinements keep it". This stays within constraint 5 and the existing "never reused" rule. The old references then dangle visibly instead of silently changing meaning. An OFT-style revision counter is the alternative.

### (b) Parts of the proposal that are unnecessary

Nothing is clearly unnecessary. The proposal is already smaller than each process's minimum:
- MADR minimal: 3 sections plus optional Consequences.
- KEP: requires Summary and Motivation at minimum, then a long fixed template.
- Rust: 9 sections.

Real usage supports the proposal's omit-empty stance:
- MADR's own log rarely uses its optional fields **[measured]**.
- KEP pruned unused fields ([kep-617]).
- KEP-3726 repeats "N/A" nine times.

Two parts are questionable, both minor:
1. **Two link conventions.** Derivation is a field (`Derived from`), but decision dependency is a fixed sentence in prose ("Follows decision <uuid>."). MADR found prose links make "parsing gets harder" ([madr-0009] L41). Real traceability users chose fields (OFT `Covers:` / `Needs:`). The proposal justifies prose with OKF §6.1, but §6.1 is about markdown links *between concepts*, not IDs inside a body ([okf] §6.1). **Inference:** the fixed sentence is a field in disguise. Either make it a field (`Follows:`) or keep it and treat the sentence as reserved syntax. The current mix is harmless but inconsistent.
2. **Full 36-character UUIDs in prose.** Evidence on readability: JabRef rejected UUIDv4 in human-read files as "long and visually noisy" ([jabref-0059] L14, L62). MADR avoided IDs for readability ([madr-0006]). The owner already accepts a hash (constraint 5), so a shorter collision-safe form is available if review readability matters. This is not a problem for agents.

### (c) Where the proposal is clearly better or worse

**Better:**
1. **Item-level stable IDs.** None of the three has them. MADR deliberately has none; KEP and Rust stop at document numbers and section anchors. Precise cross-item references are impossible there; here they are routine.
2. **No-allocator, collision-free IDs.** KEP had "numbering races" and fixed them with an external allocator, the issue number ([kep-617] L168). MADR numbers become category-local ([madr-index] L166). Rust renames files after the PR exists. UUIDs avoid all of these.
3. **Per-claim citations keyed to `sources[].id`.** These are stricter than anything in the three processes, which use free links plus a Prior-art section at most. This fits the owner's evidence-first rule.
4. **Lean template with omit-empty.** The evidence for template burden is direct: ≈40% empty KEP Drawbacks, KEP-3726's nine "N/A" lines, and unused KEP fields.
5. **PRD + design in one living document per feature has direct precedent.** KEP-0000 combines "a product requirements document [and] a design document into one file". The KEP template says to "edit the KEP" as details emerge. Rust and MADR instead keep immutable records and a separate reference, and Rust admits that leads to drift ("cannot expect every merged RFC to actually reflect what the end result will be").
6. **Small decisions attached to the items they govern.** This matches how KEP-753 actually records sub-decisions (heading plus alternatives inline). It avoids Zimmermann's "Mega-ADR".
7. **One-directional links** (requirement → decision, child → parent). KEP's evidence: the reverse field `superseded-by` "is never set".
8. **`Derived from`** matches the parent link real traceability users adopt (JabRef/OFT `Covers:`).

**Worse:**
1. **No place for open questions** (a1). Both KEP and Rust built this in, and KEP documented the failure that motivated it.
2. **Reversal is invisible to dependents** (a2). All three keep an explicit supersession record. The proposal relies on git plus the Alternatives text, and the UUID is kept across meaning changes.
3. **Minor:** the problem statement is not required in decisions (a3), and UUID references are hard to read (b2).

**Approved constraints.** The evidence shows no real problem with constraints 1–5:
- Constraint 1 has KEP precedent.
- Constraint 2 is supported by the KEP-617 and KEP-3726 evidence.
- Constraint 3 conflicts with MADR-0006's names-over-IDs choice, but MADR's choice was a judgment, while the owner's rests on a blinded test.
- Constraint 5 is supported by KEP's numbering races.

**Citation precision.** These are self-review items, not constraints, but they matter under the owner's evidence-first rule:
- The proposal cites OKF "§5.4, §10.1" for per-document lifecycle. §5.4 supports it. §10.1 is "A computation is its own concept" ("Trust state is per computation") and supports the point only by analogy ([okf] §10.1).
- The proposal's §6.1 citation is likewise an analogy (see (b)1).

---

## 6. Link list

[madr-readme]: https://github.com/adr/madr/blob/ba75bb1b20d42af5746b246ad348c202419ae681/README.md
[madr-index]: https://github.com/adr/madr/blob/ba75bb1b20d42af5746b246ad348c202419ae681/docs/index.md
[madr-tpl]: https://github.com/adr/madr/blob/ba75bb1b20d42af5746b246ad348c202419ae681/template/adr-template.md
[madr-tpl-min]: https://github.com/adr/madr/blob/ba75bb1b20d42af5746b246ad348c202419ae681/template/adr-template-minimal.md
[madr-changelog]: https://github.com/adr/madr/blob/ba75bb1b20d42af5746b246ad348c202419ae681/CHANGELOG.md
[madr-0001]: https://github.com/adr/madr/blob/ba75bb1b20d42af5746b246ad348c202419ae681/docs/decisions/0001-use-CC0-or-MIT-as-license.md
[madr-0002]: https://github.com/adr/madr/blob/ba75bb1b20d42af5746b246ad348c202419ae681/docs/decisions/0002-do-not-use-numbers-in-headings.md
[madr-0003]: https://github.com/adr/madr/blob/ba75bb1b20d42af5746b246ad348c202419ae681/docs/decisions/0003-provide-own-madr-tools.md
[madr-0006]: https://github.com/adr/madr/blob/ba75bb1b20d42af5746b246ad348c202419ae681/docs/decisions/0006-use-names-as-identifier.md
[madr-0009]: https://github.com/adr/madr/blob/ba75bb1b20d42af5746b246ad348c202419ae681/docs/decisions/0009-support-links-between-adrs-inside-an-adrs.md
[madr-0010]: https://github.com/adr/madr/blob/ba75bb1b20d42af5746b246ad348c202419ae681/docs/decisions/0010-support-categories.md
[madr-0013]: https://github.com/adr/madr/blob/ba75bb1b20d42af5746b246ad348c202419ae681/docs/decisions/0013-use-yaml-front-matter-for-meta-data.md
[madr-0018]: https://github.com/adr/madr/blob/ba75bb1b20d42af5746b246ad348c202419ae681/docs/decisions/0018-use-confirmation-as-heading.md
[adr-site]: https://github.com/adr/adr.github.io/blob/4f9bd9eada62fd06ee3ce3c3a8e988623a219a78/index.md
[adr-templates]: https://github.com/adr/adr.github.io/blob/4f9bd9eada62fd06ee3ce3c3a8e988623a219a78/_posts/2024-10-25-adr-templates.md
[nygard]: https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions
[zimmermann]: https://www.ozimmer.ch/practices/2023/04/03/ADRCreation.html
[jabref-0059]: https://github.com/JabRef/jabref/blob/f70af1679c26290c5bd99ba1bcc9e3dc3eabc1a3/docs/decisions/0059-use-cuid2-for-ai-library-id.md
[jabref-0072]: https://github.com/JabRef/jabref/blob/f70af1679c26290c5bd99ba1bcc9e3dc3eabc1a3/docs/decisions/0072-shared-database-changes-stay-out-of-the-undo-journal.md
[jabref-0073]: https://github.com/JabRef/jabref/blob/f70af1679c26290c5bd99ba1bcc9e3dc3eabc1a3/docs/decisions/0073-single-stable-branch-with-automatic-ports.md
[jabref-req]: https://github.com/JabRef/jabref/blob/38b6393a1b1259ae86857b71b79a83c73a763319/docs/code-howtos/requirements.md
[kep-readme]: https://github.com/kubernetes/enhancements/blob/72907deaa85eae6e208bc95c5f74dd27c1911345/keps/README.md
[kep-tpl]: https://github.com/kubernetes/enhancements/blob/72907deaa85eae6e208bc95c5f74dd27c1911345/keps/NNNN-kep-template/README.md
[kep-yaml]: https://github.com/kubernetes/enhancements/blob/72907deaa85eae6e208bc95c5f74dd27c1911345/keps/NNNN-kep-template/kep.yaml
[kep-0000]: https://github.com/kubernetes/enhancements/blob/72907deaa85eae6e208bc95c5f74dd27c1911345/keps/sig-architecture/0000-kep-process/README.md
[kep-617]: https://github.com/kubernetes/enhancements/blob/72907deaa85eae6e208bc95c5f74dd27c1911345/keps/sig-architecture/617-improve-kep-implementation/README.md
[kep-1635]: https://github.com/kubernetes/enhancements/blob/72907deaa85eae6e208bc95c5f74dd27c1911345/keps/sig-architecture/1635-prevent-permabeta/README.md
[kep-api]: https://github.com/kubernetes/enhancements/blob/72907deaa85eae6e208bc95c5f74dd27c1911345/api/proposal.go
[kep-753]: https://github.com/kubernetes/enhancements/blob/72907deaa85eae6e208bc95c5f74dd27c1911345/keps/sig-node/753-sidecar-containers/README.md
[kep-3726]: https://github.com/kubernetes/enhancements/blob/72907deaa85eae6e208bc95c5f74dd27c1911345/keps/sig-network/3726-standard-application-protocols/README.md
[kep-536]: https://github.com/kubernetes/enhancements/blob/72907deaa85eae6e208bc95c5f74dd27c1911345/keps/sig-network/536-topology-aware-routing/README.md
[rfc-readme]: https://github.com/rust-lang/rfcs/blob/3bdcd22feea6848a7920fa06d17ad4c6ada9db89/README.md
[rfc-tpl]: https://github.com/rust-lang/rfcs/blob/3bdcd22feea6848a7920fa06d17ad4c6ada9db89/0000-template.md
[rfc-lang]: https://github.com/rust-lang/rfcs/blob/3bdcd22feea6848a7920fa06d17ad4c6ada9db89/lang_changes.md
[rfc-compiler]: https://github.com/rust-lang/rfcs/blob/3bdcd22feea6848a7920fa06d17ad4c6ada9db89/compiler_changes.md
[rfc-genbook]: https://github.com/rust-lang/rfcs/blob/3bdcd22feea6848a7920fa06d17ad4c6ada9db89/generate-book.py
[rfc-2333]: https://github.com/rust-lang/rfcs/blob/3bdcd22feea6848a7920fa06d17ad4c6ada9db89/text/2333-prior-art.md
[rfc-2561]: https://github.com/rust-lang/rfcs/blob/3bdcd22feea6848a7920fa06d17ad4c6ada9db89/text/2561-future-possibilities.md
[rfc-3617]: https://github.com/rust-lang/rfcs/blob/3bdcd22feea6848a7920fa06d17ad4c6ada9db89/text/3617-precise-capturing.md
[rfc-3668]: https://github.com/rust-lang/rfcs/blob/3bdcd22feea6848a7920fa06d17ad4c6ada9db89/text/3668-async-closures.md
[rfc-3498]: https://github.com/rust-lang/rfcs/blob/3bdcd22feea6848a7920fa06d17ad4c6ada9db89/text/3498-lifetime-capture-rules-2024.md
[rfc-1201]: https://github.com/rust-lang/rfcs/blob/3bdcd22feea6848a7920fa06d17ad4c6ada9db89/text/1201-naked-fns.md
[rfc-0769]: https://github.com/rust-lang/rfcs/blob/3bdcd22feea6848a7920fa06d17ad4c6ada9db89/text/0769-sound-generic-drop.md
[rfc-3516]: https://github.com/rust-lang/rfcs/blob/3bdcd22feea6848a7920fa06d17ad4c6ada9db89/text/3516-public-private-dependencies.md
[rustc-stab]: https://rustc-dev-guide.rust-lang.org/stabilization-guide.html
[rustc-stab-tpl]: https://rustc-dev-guide.rust-lang.org/stabilization-report-template.html
[okf]: https://github.com/GoogleCloudPlatform/open-knowledge-format/blob/0b87c52c6ef999286c745e19998fdfcd03d5dbee/SPEC.md

Measurement scripts: `review/scripts/rfc_stats.py`, `rfc_empty.py`, `rfc_unres_sample.py`, `kep_stats.py`, `kep_unres.py`, `kep_empty.py`, `kep_drawbacks_sample.py`. Each takes the cloned corpus path; run with `python3 -I`.
