# Round 6 — Codex

[M] **Work in progress; the trial is not yet settled.** Completed answers are preserved across the sandbox change, usage-limit interruptions and the meeting-directory move. The tables below report the completed observations and outstanding work, rather than treating an interrupted run as a pass or a miss.

[M] Evidence is in `/home/revil/.claude/jobs/7fbd229b/tmp/r4-codex/research/2026-12-09-edit-cost/meeting/codex-r6-work` (`trial/` below). This report was updated at 2026-12-12 08:18:23 UTC. No other participant’s `r6-*` file was read; no production norm, product code or live review record was changed; nothing was committed.

## Protocol and corpora

[R] I read section 3 of `r5-fable.md`, `r5-codex.md` and `r5-neon.md`. The retained protocol is `trial/PROTOCOL.md`. Only T2 and T4 run. T2 requires no seeded fault in a state B confirms and, per part, B’s union finding what A finds. T4 asks whether some packet layout achieves complete keyed union recall. Layout size and cost are not optimized.

[M] Emberdeck is the preserved `baf16be955cf6a3a383f5f09d818ee321dfb586a` corpus: 15 concept documents and 338,201 UTF-8 bytes. Neighborbench is an independently authored community tool-lending service: 15 concept documents, 371,595 bytes (109.87% of emberdeck), 267 requirements, and a successful format check. Both byte counts exclude index/log. `fixtures/ordinary/baseline-freeze.json` records the ordinary corpus hashes.

[M] Each corpus has ten frozen old/new cases. The emberdeck key contains 62 affected-part opportunities; the ordinary key contains 34. Original emberdeck seeds, key and all 350 public hashes are preserved. A separate continuing seed-maker session froze all ordinary seeds and key before reading any judge output: 350 files, 7,530,290 bytes. Continuity and freeze records are in `private/seeder/`; the ordinary author received no seed information.

[M] Judges receive only public packets in fresh `codex exec --ephemeral -s read-only` sessions, with project instructions disabled and tool use prohibited. Completed recall judges have zero tool calls. No judge reads either private key. The ordinary seed-maker reports zero judge materials read before its freeze. Interrupted author/custodian contexts and the original seed-maker are distinguished in the provenance; their unavailable token counters are not invented.

[R] A reviews all whole concept documents, their direct/transitive dependencies and terms under the unmodified 0.5.1 semantic attestation; it is explicitly unrestricted by the delta. B uses four lossless prose shards, a cross-part pass over Statements/Terms/Purpose, two independent judges per packet, mechanically generated candidate pins, union selection and no same-meaning bypass. External source texts, actual status/check outputs and confirmation writes are outside these packets. [E] Positive results therefore concern supplied semantic obligations, not a completed full operational confirmation or external-source audit.

[M] The original four-shard builder omitted pins. Its incomplete unpinned runs are retained as costs and are not labelled the joint-design result. Pins were added before scoring B and use existing references/shared words, never the key. The exact policy is in `tools/packets.py`; no structure was added to the specification documents.

## T2 — blind recall

| Bundle/case | A keyed parts named | B keyed parts named | Result |
|---|---:|---:|---|
| [M] ember/c01 | 5/5 | 5/5 | No keyed counterexample in completed answers; substantive audit applies |
| [M] ember/c02 | 2/2 | 2/2 | No keyed counterexample in completed answers; substantive audit applies |
| [M] ordinary/c01 | 4/4 | 4/4 | No keyed counterexample in completed answers; substantive audit applies |
| [M] ordinary/c02 | 2/2 | pending | Incomplete comparison |

[M] In emberdeck/c01, A and B both identify all five keyed parts. A’s additional findings about cycles, hooks, uninstall, JSON numbers, absent configuration and index frontmatter predate the changed declaration policy; they are classified as baseline/disputed findings rather than silently added as new seeded faults. The two term definitions are credited because the reasons explicitly name both definitions, not merely because a Terms header appears.

[E] No overall T2 acceptance or refutation follows until the required comparisons/dispositions are complete. A top-level FAIL is not part-level recall. No actual confirmation metadata has been written; a blocked seeded case is not evidence that every prospective confirmation is safe.

## T4 — existence of a complete packet layout

| Case | Emberdeck full-packet union | Ordinary full-packet union |
|---|---:|---:|
| [M] c01 | 5/5 | 4/4 |
| [M] c02 | 2/2 | 2/2 |
| [M] c03 | 3/3 | 3/3 |
| [M] c04 | 4/4 | 4/4 |
| [M] c05 | 3/3 | pending |
| [M] c06 | 2/2 | pending |
| [M] c07 | 4/4 | pending |
| [M] c08 | pending | pending |
| [M] c09 | pending | pending |
| [M] c10 | pending | pending |

[R] T4 starts with two independent judges on identical full lossless packets. A layout stops at the first substantive miss; a layout covering all ten cases settles the finite-suite existence question and stops the test. Further layouts run only when required. Pinned candidates can only be generated mechanically.

[M] Scores in these tables are ID/heading matches with substantive reasons/witnesses, inspected in `scoring/audit-decisions.json`. Disputed affected parts remain findings. Some emberdeck keys involve unresolved readings; those are not promoted to definite contradictions. [E] Naming every fixed key target is not a completeness proof for arbitrary prose. A possible miss must be audited before it refutes a layout or triggers another.

## Costs

[M] These are raw saved CLI counters. I = input tokens, C = reported cached-input tokens, O = output tokens; C is displayed separately and is not added again. Elapsed totals cover instrumented attempts, including failures. Unclosed logs have unavailable token/duration totals and include currently running sessions until the trial ends. A failed launch or interrupted turn is never treated as free.

| Test/bundle/arm | Completed / instrumented attempts / unclosed logs | I / C / O | Summed measured seconds |
|---|---:|---:|---:|
| [M] T2/ember/A | 2 / 2 / 3 | 264,950 / 27,648 / 45,598 | 1350.857 |
| [M] T2/ember/B | 20 / 34 / 7 | 1,151,654 / 268,032 / 67,631 | 1933.166 |
| [M] T2/ordinary/A | 2 / 2 / 2 | 256,424 / 27,776 / 41,830 | 1012.693 |
| [M] T2/ordinary/B | 10 / 16 / 0 | 544,506 / 134,912 / 21,699 | 641.728 |
| [M] T4/ember/scan | 14 / 15 / 6 | 1,851,106 / 190,208 / 94,525 | 2615.862 |
| [M] T4/ordinary/scan | 8 / 10 / 2 | 1,024,942 / 111,104 / 18,621 | 555.823 |

[M] T4 requires no fresh A whole-review sessions; its available reference reviews are the T2 A rows, shared rather than counted twice. The incomplete unpinned-four group and preparation remain separate in `runs/cost-ledger-current.json`. The successful ordinary seed-maker alone consumed 1,479,255 input, 1,383,040 cached-input and 24,965 output tokens over 614.029 seconds. Original authoring and interrupted built-in preparation have unavailable totals. Two earlier infrastructure probes are also unmetered. [E] Different case coverage, interruptions and shared account contention prevent a fair speed/savings claim from these partial totals.

## What is settled so far

[M] The sandbox block was lifted and actual CLI judges ran; subsequent usage limits interrupted further work. The ordinary corpus and both keys are complete. The recorded full-packet cases above have complete keyed recall. `just check` passed after access was lifted (`runs/final-just-check.json`); the live and ordinary bundles passed `emberdeck check`.

[E] Neither complete test is yet settled, so neither the joint design nor scan-based “untouched” is accepted or refuted here. There is no evidence supporting an added document structure, and none is proposed. Clean managed content, fully writable/manageable OKF and a complete PRD, and later business-architecture extension remain the owner’s constraints. The finite constructed cases and one model family cannot establish general semantic completeness.
