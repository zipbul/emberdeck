# What a document states: the discussion of 2026-12-27

The owner and Claude (claude-opus-5-6) discussed this on 2026-12-27, after a review of the whole bundle found 61 causes
to correct, 27 of them text that repeats another item, serves no reader or stands in the wrong document. The owner had
said on 2026-12-21 that writing the usability change put content in the documents that does not serve their purpose, and
that repeated review rounds added more of it. Rule 8a of format v17, by which a general requirement excludes each
exception and references it, had a bundle not yet written excluded in 14 items and an invalid `.emberdeck/config.json`
in 9. The owner approved the points below; the rules they became are in format v18 (`src/instructions/norm/format.md`).

## Decisions

1. A document states what a user would notice missing if the product were rewritten from the documents alone, and the
   terms, rules, decisions, reasons and open questions such behaviour rests on. Business goals, design, history and work
   stay out (rule 1).
2. A thing is said once; the other places link it (rule 3).
3. A failure or an unusual case is stated only where a source or a decision naming that one case asks for it, or where
   leaving it out allows a harm: a file lost, overwritten, deleted or exposed, a write where nobody asked, work that
   never ends, a false report of success, a user without the next step (rule 2).
4. The requirement for the narrower case holds, and a refusal goes before the work, so no item states exceptions to
   another (rule 7).
5. A requirement states one outcome; more than 100 words is a sign to look again (rule 6).
6. Each file has a role: `project.md` holds what makes the product this product and no requirement; a domain document
   holds the terms, rules and decisions several features share and no requirement; a feature document holds use cases
   and requirements; `index.md` one line per document; `log.md` what changed and why (rule 4).
7. A change is reviewed once in full, and a correction once, with what it flags. A finding that something is missing
   names the rule or the item that asks for it and, for a case only a harm asks for, that harm (Checks).
8. The rules stand in the order a writer needs them, what belongs first, and are numbered anew from 1 to 18; no rule is
   numbered 8a or 8b. A document names a rule of the format by its name, so that a new numbering leaves it right.
9. The format changes first, documents then code, and the existing documents are compared with it after that, by the
   writer's instructions that print it.

## What follows for emberdeck

- What a command says of files left behind when it exits 2 is stated only where a harm of point 3 follows. This replaces
  "each exit 2 of a writing command says what stays written" of 2026-12-16.
- Code whose case the documents leave out under point 3 keeps working and carries no requirement; no test covers it, and
  a mutant that differs only there is excluded. `AGENTS.md` says so.
- A reason for a design choice stays out of the documents. One worth keeping stands in a record outside them, here under
  `research/`, and the instructions agents get say so.
- The behaviour every command shares is the feature document `docs/delivery/command-line.md`, and `emberdeck check` is
  `docs/validation/check.md`.
- The decision that the test of behaviour against design applies to new and changed items only (`31a34cb1`) is
  withdrawn: every item is compared with the format.

## How the rules were tried

Four judges, Fable twice, Codex Astra and Gemini Carbon, each alone, applied three drafts to 88 items of this bundle,
40, 24 and 24, no item twice. On the third draft two judges agreed on 82 to 94 % of the text. Of the items drawn at
random, at least three of the four left out 27, 19 and 23 % of the text in the three rounds.

Fable, Astra and Carbon then reviewed the format as it was to be printed. Their findings changed how rule 7 treats
outcomes that cannot both be, rule 8 the options never considered, rule 3 the values a requirement applies, and which
judgment of a confirmation sees repetition and place.
