# Codex confirmation of trust proposal v9 (round 7), verbatim

**Final as a design within the stated trust boundary (inference).** The round-6 gap is closed in the rule and prototype, including both reproduced variants. I found no new blocker requiring a design change **(inference)**.

1. **Removed constituents retain their writers.** Section 5 now explicitly requires the historical union, including removed references, citations, and definitions. The implementation visits every ancestral snapshot, collects item UUIDs and document/footnote pairs, then traces their histories. An absent current definition no longer ends discovery. [Design:124–129](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v9.md:124), [implementation:94–123](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust9.py:94).

   I reproduced both round-6 variants in memory using the actual parser, fingerprints, contributor algorithm, `term_review()`, and evaluator, with snapshot/history/storage access substituted:

   | Reproduced result | Reference replaced by literal | Term removed |
   |---|---|---|
   | Writers before → after removal | A,B → A,B | A,B → A,B |
   | A’s review submission | Refused | Refused |
   | A’s review injected into record | D own-confirmed; blocked by B3 | D own-confirmed; blocked by B3 |
   | Independent C review instead | D buildable | D buildable |

   Thus both submission and evaluation reject the formerly accepted review **(inference from these results)**. These probes do not verify real-Git behavior. The supplied suite records **44/44**, including E1–E3; I did not rerun it or independently reproduce the reported 41/44 old-code comparison. [Recorded results:42–46](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/RESULTS-v9-raw.txt:42), [E1–E3 assertions:540–565](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/test_trust9.py:540).

2. **Same-label reuse does inherit earlier writers.** My additional probe removed the definition and introduced an unrelated literal meaning under the same label: the writer set was **A,B,Z**, retaining A from the earlier referenced item. Terms are keyed by lowercased label, and historical discovery uses that key throughout. [Parser:165–168](/home/revil/projects/zipbul/emberdeck/research/2026-11-09-code-linkage/sim/edlink5.py:165), [discovery:102–111](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust9.py:102).

   This is conservative reviewer exclusion, consistent with the stated whole-history rule—not an independence bypass **(inference)**. The design supplies no separate identity for a semantically unrelated reuse of the same label **(inference)**. Optional clarification: “A term’s identity is its normalized label; deletion and reuse do not reset its writer history.” No mandatory change follows **(inference)**.

3. **Cost grows with historical constituents.** For H ancestral commits and K retained constituents, writer discovery entails roughly **O(H × (K + 1))** history/view work, excluding parsing, lineage, and merge costs **(inference)**: each constituent invokes another complete contributor walk. Bundle parsing is cached by repository/commit. [Constituent loops:112–122](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust9.py:112), [cache and contributor walk:29–69](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/sim/ember_trust7.py:29). This warrants a more explicit cost description, but establishes no correctness blocker or measured performance failure **(inference)**.

“Final” remains conditional on the declared-label/provenance assumptions and trusted attestations, and does not certify production completeness: B0 remains explicitly partial. [Trust boundary:103–108](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v9.md:103), [attestations:142–146](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v9.md:142), [B0 limitation:187–188](/home/revil/projects/zipbul/emberdeck/research/2026-11-08-trust-approval/proposal-v9.md:187).
