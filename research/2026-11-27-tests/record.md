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
