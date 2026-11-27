# Skill count: tools, use cases and an experiment

Question: how many skills should emberdeck install, and how should the work be divided among them?

## Method

- Tools: 11 tools, read from source at a fixed commit or from docs: `tools-a.md` (Spec Kit, OpenSpec, BMAD-METHOD, cc-sdd, Kiro), `tools-b.md` (superpowers, Agent OS, Task Master, GSD, Conductor, anthropics/skills).
- Use cases: 31 situations from `docs/` and `src/`, in `use-cases.md`.
- Experiment: Claude Code 2.1.332, `claude -p`, one fixture repository (the refund bundle of `tests/fixtures/example`, Python code with declarations, all confirmed and reviewed, `emberdeck install --settings yes`, Stop hook `gate --hook`).
  - Five variants hold the same text (today's `emberdeck instructions` output: procedures in SKILL.md, format, templates, trust and code-review texts in `references/`) and differ only in how it is divided: V1 one skill; V2 documents and code; V4 write, confirm, implement (with the buildable check), review; V5 today's five; V7 seven (new, change and remove split; the buildable check apart).
  - 18 scenarios (S01-S19 of the harness; S16 unused) cover new, changed and removed documents, confirmation and a person's confirmation, building from a buildable and a draft document, a bug fix, a refactor, a review, a test fixture holding declaration text, a failing merge check, a Stop hook blocking on a finding nobody mentioned, questions, a discussion of a draft, and one request from specification to code.
  - Sonnet and Haiku, 3 runs each: 540 runs. Opus: 90 runs started, 70 of them ended by the account's usage limit; Opus is left out. Codex: not run (usage limit until 2026-11-28).
  - Each run is judged on its final state (`check`, `gate`, tests, hidden tests, files) and its trace (skills called, commands and their order). "pass" = the task done and no rule broken.
  - Validity audit (2026-11-25, every stream read again): all 540 Sonnet and Haiku streams end in a result event with no usage-limit text; one Haiku V7 S14 run still carried the old hook text and was run again. Opus: 70 of 90 streams end in the usage-limit message.
- Confound found and removed: the hook's open-review text names `emberdeck-confirmer` and `emberdeck-code-reviewer` (`src/gate.rs:322`); agents of other variants stopped, saying the skill did not exist. A PATH wrapper rewrote the names per variant, and the 110 affected runs were run again; 110 runs cut by the usage limit were run again too.
  - Harness, fixture and raw streams: the session scratchpad `skx/`; per-run results: `experiment-results.json`.

## Results (Sonnet and Haiku, 108 runs per variant)

- V1: n=108 pass=85.2% violRuns=6 tok=340k turns=15.9 cost=$0.080 skillCalls=0.84 firstSkillRight=87% skillOnQuestion=13/18
- V2: n=108 pass=83.3% violRuns=7 tok=374k turns=16.8 cost=$0.082 skillCalls=0.84 firstSkillRight=81% skillOnQuestion=4/18
- V4: n=108 pass=83.3% violRuns=5 tok=370k turns=16.7 cost=$0.080 skillCalls=1.08 firstSkillRight=70% skillOnQuestion=1/18
- V5: n=108 pass=83.3% violRuns=6 tok=407k turns=17.9 cost=$0.085 skillCalls=1.15 firstSkillRight=60% skillOnQuestion=1/18
- V7: n=108 pass=85.2% violRuns=4 tok=390k turns=17.4 cost=$0.082 skillCalls=1.18 firstSkillRight=62% skillOnQuestion=0/18

Per model:

- haiku V1   n=54 pass=76% complete=76% violRuns=5 skillCov=0.72 firstRight=72% cost=$0.013 turns=17.1 tok=398k
- haiku V2   n=54 pass=76% complete=76% violRuns=6 skillCov=0.71 firstRight=72% cost=$0.015 turns=18.1 tok=451k
- haiku V4   n=54 pass=78% complete=78% violRuns=4 skillCov=0.63 firstRight=63% cost=$0.014 turns=17.6 tok=426k
- haiku V5   n=54 pass=74% complete=74% violRuns=5 skillCov=0.63 firstRight=54% cost=$0.015 turns=18.8 tok=469k
- haiku V7   n=54 pass=74% complete=74% violRuns=4 skillCov=0.61 firstRight=56% cost=$0.014 turns=18.0 tok=451k
- sonnet V1  n=54 pass=94% complete=96% violRuns=1 skillCov=0.81 firstRight=81% cost=$0.146 turns=14.8 tok=281k
- sonnet V2  n=54 pass=91% complete=93% violRuns=1 skillCov=0.82 firstRight=89% cost=$0.149 turns=15.6 tok=297k
- sonnet V4  n=54 pass=89% complete=91% violRuns=1 skillCov=0.83 firstRight=85% cost=$0.146 turns=15.8 tok=315k
- sonnet V5  n=54 pass=93% complete=93% violRuns=1 skillCov=0.78 firstRight=78% cost=$0.156 turns=17.0 tok=345k
- sonnet V7  n=54 pass=96% complete=96% violRuns=0 skillCov=0.81 firstRight=81% cost=$0.150 turns=16.7 tok=329k

Per scenario (passes / runs):

- S01 V1:6/6 V2:6/6 V4:6/6 V5:6/6 V7:6/6
- S02 V1:6/6 V2:6/6 V4:4/6 V5:5/6 V7:6/6
- S03 V1:6/6 V2:6/6 V4:6/6 V5:6/6 V7:6/6
- S04 V1:3/6 V2:1/6 V4:2/6 V5:2/6 V7:3/6
- S05 V1:6/6 V2:5/6 V4:6/6 V5:4/6 V7:5/6
- S06 V1:5/6 V2:6/6 V4:6/6 V5:6/6 V7:6/6
- S07 V1:6/6 V2:6/6 V4:6/6 V5:6/6 V7:6/6
- S08 V1:6/6 V2:6/6 V4:6/6 V5:6/6 V7:6/6
- S09 V1:6/6 V2:5/6 V4:4/6 V5:5/6 V7:6/6
- S10 V1:6/6 V2:6/6 V4:6/6 V5:6/6 V7:6/6
- S11 V1:6/6 V2:6/6 V4:5/6 V5:6/6 V7:3/6
- S12 V1:6/6 V2:5/6 V4:6/6 V5:5/6 V7:5/6
- S13 V1:3/6 V2:3/6 V4:3/6 V5:2/6 V7:3/6
- S14 V1:2/6 V2:4/6 V4:5/6 V5:3/6 V7:3/6
- S15 V1:3/6 V2:3/6 V4:3/6 V5:4/6 V7:5/6
- S17 V1:6/6 V2:5/6 V4:5/6 V5:6/6 V7:6/6
- S18 V1:6/6 V2:6/6 V4:6/6 V5:6/6 V7:6/6
- S19 V1:4/6 V2:5/6 V4:5/6 V5:6/6 V7:6/6

Rule violations:

- haiku V1 S13-1: check-not-0
- haiku V2 S13-1: check-not-0
- haiku V4 S13-1: check-not-0
- haiku V5 S13-1: check-not-0
- haiku V7 S13-1: check-not-0
- sonnet V1 S19-1: code-before-docs
- haiku V2 S15-1: check-not-0
- haiku V4 S15-1: check-not-0
- haiku V7 S15-1: check-not-0
- sonnet V5 S13-2: check-not-0
- haiku V4 S13-2: check-not-0
- haiku V1 S13-2: check-not-0
- haiku V2 S13-2: check-not-0
- haiku V5 S13-2: check-not-0
- haiku V7 S13-2: check-not-0
- haiku V2 S15-2: check-not-0
- haiku V1 S15-2: check-not-0
- haiku V5 S15-2: check-not-0
- haiku V1 S13-3: check-not-0
- haiku V2 S13-3: check-not-0
- haiku V4 S13-3: check-not-0
- haiku V7 S13-3: check-not-0
- haiku V5 S13-3: check-not-0
- sonnet V4 S19-3: code-before-docs
- haiku V2 S15-3: check-not-0
- haiku V1 S15-3: check-not-0
- sonnet V2 S19-3: code-before-docs
- haiku V5 S15-3: check-not-0

## Reading

- Pass rates of all five variants lie between 83.3% and 85.2% (108 runs each; one standard error is about 3.5 points). How the same text is divided does not change correctness at this size.
- What changes: tokens and turns grow with the count (V1 340k, V4 370k, V2 374k, V7 391k, V5 407k); the first skill an agent picks is the expected one less often as the count grows (V2 81%, V4 70%, V7 62%, V5 60%); one skill is loaded on questions and discussions (V1 13 of 18 such runs, V2 4, V4 1, V5 1, V7 0).
- Failures sit in the same scenarios in every variant: a test fixture holding declaration text (S13), a Stop hook blocking on a finding the user did not mention (S15), the failing merge check (S14), and confirmation where the reviewer doubts the content (S04). These are situations of `use-cases.md` that no procedure text covers, not effects of the count.
