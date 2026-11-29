# Tests and the engineering file, 2026-11-27

## Direction

The owner, 2026-11-27, on tests that broke when only the package version changed: "저딴 테스트도 테스트 본질이냐?
값 체크하는게?", "테스트 본질이 뭔지는 아냐?", "기준이 뭔데"; on ENGINEERING.md: "ENGINEERING.md 가 개발
표본이냐? 왜 그 문서에 의존하지? ... 난 그딴 규칙 만든적이 없는데?"; then, on the criterion below and on keeping only
owner decisions in that file: "깔끔하게 해라 둘다".

## Findings

- ENGINEERING.md was written by agents (first in commit 7da9a30, 2026-11-15). Its source,
  research/2026-11-13-rust-engineering/design-v12.md section 1, records eleven owner decisions, D1 to D11, and the
  decisions kept from before. Its other rules and principles, among them "output formats are snapshotted", a passing
  and a failing fixture per check, property tests and the limits, were agents' proposals; the line of AGENTS.md that
  makes agents follow the file was written by the same commit.
- No owner decision says what a test asserts. Tests were added to catch every mutant (D6) by asserting what the code
  printed, so some broke on a version bump with the behaviour unchanged.

## Decisions

1. **What a test asserts.** Following the two properties of Kent Beck's Test Desiderata, behavioural (a test's result
   changes when the behaviour changes) and structure-insensitive (it does not change when only the structure changes):
   1. A test asserts only an observable outcome that the Statement of a requirement it declares with `@ed(<id>)`
      specifies: an exit status, the content of output, the files written or left, the findings reported.
   2. It asserts nothing that no requirement specifies: the package version, wording, layout or order a requirement
      does not fix, internal counts, implementation types.
   3. Where a requirement fixes a value itself, such as the precedence of versions, the form of a JSON line or a text
      printed unchanged, the test asserts that exact value.
   4. Expected values come from the requirement and the input, not from what the code prints today; a snapshot pins an
      output only where a requirement specifies the whole output.
   5. A test fails when its requirement's behaviour breaks, and passes when only the version, unspecified wording or
      the structure of the code changes.
   6. A mutant that survives is caught by a test of specified behaviour; where no requirement specifies what the code
      does, the code is specified in the documents first or removed. An incidental output is never asserted to catch a
      mutant.
2. **ENGINEERING.md holds the owner's decisions** on how the code is written and checked, with their sources, and
   names the tools and configuration files that enforce them; the configuration files are the source of truth for each
   tool's settings. Agents' proposals are not rules until the owner decides them.
3. The existing tests are brought to decision 1, file by file.
4. A pilot audit of tests/gate.rs found two behaviours no requirement specified; the owner chose the recommended
   reading of each ("그게 베스트고 정확하고 정공법이면 그렇게해"):
   1. `emberdeck gate` writes the reason to standard error when it exits 2, as `emberdeck check` does.
   2. A symbolic link at the bundle path exists even when its target does not: `check` reports a bundle that cannot be
      read, the Stop hook blocks as for a bundle that cannot be evaluated, and neither reads it as a bundle not yet
      written, which would let every turn pass over a broken setup.
5. The cleanup to decision 1 left code that no requirement specifies ([unspecified.md](unspecified.md)). The owner
   approved these rules for it, 2026-11-28 ("하라고"):
   1. Code that contradicts a confirmed requirement is changed to follow it.
   2. Code that nothing observable depends on is removed.
   3. A check or behaviour beyond the documents is removed ("정확히 필요한 동작만하게한다"), unless a source the
      documents cite, an owner-approved design or an external standard defines it; then rule 4 applies.
   4. Behaviour that an external standard or an owner-approved source defines is specified in the documents, citing
      that source.
   5. A finding's message and an error's reason name the value, field, label or path that fails; tests assert that
      name, taken from the input, and nothing of the wording.
6. The Open issues left by applying decision 5 were compared against primary sources and comparable tools
   ([analysis/](analysis/)). The owner's direction, 2026-11-28: no step is left for a person ("사람이 한다는 개념은
   없다"); each is settled exactly, by the source or precedent that decides it ("정확하고 완벽하고 정공법으로 해라"),
   and what Codex has not reviewed is reviewed by Codex too. Settled so:
   1. Each verdict of the four analyses stands where a source or precedent decides it; the code follows.
   2. JSON keys that no source names keep the names the code writes: records are read strictly, so another name
      would end every confirmation.
   3. Line endings: `emberdeck install` pins the line endings of what emberdeck fingerprints through `.gitattributes`,
      Git's mechanism for it; the fingerprints stay exact bytes (trust v15 §3).
   4. A path that is not UTF-8 is written in a reason escaped, as Rust's `Debug` writes a path.
   5. serde's `Visitor::expecting` is left out of mutation testing by `exclude_re` in `.cargo/mutants.toml`, the
      way cargo-mutants' documentation gives for implementations of certain traits; no standard crate removes the
      need for these visitors (analysis/mutants.md).
7. Applying decision 5 rule 4 wrote development design into the documents (internal limits, encodings, JSON layout,
   keys of files only emberdeck reads, the spelling of paths), against the scope of project.md ("Not in scope: …
   development design and code") and AGENTS.md; nothing in the format or the instructions tests a Statement against
   that scope. The owner, 2026-11-29: the format and the instructions are not changed now and the gap stays an Open
   issue of project.md ("format과 지침은 지금하지말고 이슈로 남겨라"); the work at hand is done exactly ("지금 당장 해야될
   작업이나 완벽하고 정확하게해라"). So:
   1. A Statement states what the product does at its interface: what a user, an agent or a hook runs, sees and
      relies on. It does not state how the product does it. The test: would changing it break a user, an agent or a
      hook that relies on the product? Where it would not, it is design and stays out of the documents.
   2. Decision 5 rule 4 specifies behaviour only where that behaviour is the product's by this test; code whose
      behaviour is design is neither specified nor asserted (decision 1 item 2), and is removed where no specified
      behaviour needs it.
   3. A mutant that changes only design that a specified behaviour needs cannot be caught by a test of decision 1;
      it is left out of mutation testing in `.cargo/mutants.toml`, naming the function, as cargo-mutants'
      documentation gives for code whose mutations do not matter (analysis/mutants.md).
   4. Today's document changes are brought to this test: design is taken out, the product behaviour stays.
   5. Decision 6.3 (line endings through `.gitattributes`) is not carried out in this work: no test exposed it, it adds
      a file `install` would own, and which paths and attributes it takes is a product choice no source settles. The
      line-ending bullet of delivery/enforcement.md stays an Open issue.
8. Mutation testing runs over the change, not the whole package, each time a change is checked. The owner asked
   where a full run on every change is done ("어떤조직이 그렇게 하는지 출처조사하라고"). No source found does it:
   Google mutates "only changed code during code review, rather than the entire code base"
   (https://arxiv.org/abs/2102.11378); cargo-mutants documents `--in-diff` for pull requests and "you may not want
   to test the entire codebase every time you make a change" (https://mutants.rs/in-diff.html,
   https://mutants.rs/pr-diff.html); projects run `--in-diff` on pull requests (mozilla/neqo `mutants-pr.yml`,
   matrix-org/vodozemac `mutants.yml`, open-source-cooperative/keyring-rs `mutants.yaml`, sourcefrog/conserve
   `rust.yml`) and the whole package weekly (rust-bitcoin/rust-bitcoin `cron-weekly-cargo-mutants.yml`,
   mozilla/neqo `mutants.yml`, zcash/librustzcash `mutants.yml`, str4d/rage `mutants.yml`) or on a push to main
   (matrix-org/vodozemac `mutants-full.yml`). The owner approved, 2026-11-30 ("ok"): `just check` and each pull
   request test the mutants of the change (`just mutants <base>`, new files included), and a weekly workflow tests
   the whole package (`.github/workflows/mutants.yml`).
