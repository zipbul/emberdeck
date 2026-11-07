# Codex adversarial review of proposal v9 (round 6), verbatim

Run 2026-11-07 via the codex-rescue agent, read-only. Paths relative to research/2026-11-07-doc-format/.

---

1. Approval conditions (all inference):
 1. Met. ID, Statement and Rationale are mandatory; optional fields distinguished; `Illustrates` conditional. (review/proposal-v9.md:20, :43)
 2. Met. Code may support observed-behaviour claims at a pinned revision without establishing intended behaviour. (v9:67–70)
 3. Not met. OKF log structure and exemption from current-target checks are explicit, but "Entries name items … in code spans" still applies without a prospective qualifier, alongside "Entries are not rewritten later." Existing linked entries remain ambiguous. (v9:74–75)
 4. Not met. The one-follower fold and removal are explicit, but any Rationale reference counts as following, even a reference explaining rejection of the decision. The adoption/reliance distinction is still absent. (v9:45–47, :53–54)
 5. Met. Splitting requires another item's dependence on that part alone; examples and issues may reference the whole item. (v9:59–60)
 6. Met. Distinct meanings require distinct labels, capitalization is insufficient, costs are explicitly proposed for acceptance. (v9:18–19, :163)

2. New defect (inference): the new follower definition formalizes a false-positive rule: two Rationales can reject a choice yet qualify it for `# Decisions`. That undermines the fixed constraint limiting that section to decisions spanning several items (v9:45–46; v4:21–23). This is condition 4's unresolved defect made explicit, not an additional blocker.

3. Ready for owner approval: no (inference). Two minimal fixes:
 - State: "Existing log entries remain unchanged. New entries name items by UUID in code spans." Retain structural validation and the historical-target exemption. (v9:74–75; sources/okf-v0.2/SPEC.md:535–552)
 - Define a follower as a distinct item whose Rationale explicitly adopts or relies on the choice; contextual or rejection references do not count. Retain the one-follower fold. (v9:45–47; v4:21–23)
