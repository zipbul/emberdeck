# emberdeck v2 code linkage: proposal v1

## Owner decisions this proposal implements (2026-11-09)

1. **Code carries ID markers.** Documents hold no code locations; the earlier document-side `- Code:` field is
   cancelled.
2. **Explanation lives only in the documents.** The owner plans to ban explanatory comments in code; explanations and
   decision records belong in emberdeck documents. An ID marker is the one comment that code keeps.
3. **emberdeck is not a language parser.** It gives navigation from a document item to code and from code to a document
   item, and it verifies mechanical matches. Whether marked code is the right code is judged by an AI agent from a list
   of suspects.
4. **AI-only process.** Every step is run by AI agents. People take part only before a document is written (discussion
   with an AI) and when an AI asks them about a problem in a document.

The document format (proposal v15, approved 2026-11-09) is unchanged by this proposal.

## 1. Marker

- **Form:** `ed:<uuid>`, where `<uuid>` is the item's ID as written in its `- ID:` line (lowercase UUIDv4).
- **Marker line:** a line in which every letter and digit belongs to a marker. Examples: `// ed:<uuid>`,
  `# ed:<uuid>`, `-- ed:<uuid>`, `; ed:<uuid>`, `/* ed:<uuid> */`, `<!-- ed:<uuid> -->`. No table of comment syntaxes
  is needed.
- **Target:** consecutive marker lines form a group; the group applies to the first line after it, the **target line**.
  The target may be any construct (function, class, variable, constant, type, configuration key, SQL statement).
  emberdeck does not know or check what it is.
- **What may be marked:** requirements and decisions. A rule is carried out through requirements (format rule 6), so a
  marker naming a rule is an error. Use cases have no IDs.
- **Implementation or test:** decided by path. Files matching the configured test globs are tests; all others are
  implementation. There is one marker kind.
- **Scan set:** `git grep -n -I --untracked -E '<pattern>' -- . ':!<bundle dir>' ':!.emberdeck'`: tracked and untracked
  files that git does not ignore, binary files skipped by git, the documents excluded.

## 2. Navigation (both directions from one scan; nothing is stored in the documents)

- `emberdeck where <uuid>` lists every marker of the item: path, line, implementation or test, and the target line.
- `emberdeck what <path>[:<line>]` lists the items marked in the file, or for the target at that line: ID, kind, title,
  document.
- `emberdeck context <feature doc>` adds the marker locations of the document's items.

## 3. Checks (errors; decidable for any language)

| ID | Error | Decision procedure |
|---|---|---|
| C1 | Malformed marker | text matching `(?<![A-Za-z0-9_])ed:[0-9A-Fa-f-]{8,}` that is not `ed:` + a lowercase UUIDv4 |
| C2 | Marker not alone on its line | the line holds a letter or digit outside its markers |
| C3 | Unknown ID | no item in the bundle has the ID; if log.md records its removal, the message quotes that entry |
| C4 | Wrong kind | the ID belongs to a rule |
| C5 | No target | the marker group is followed by a blank line or the end of the file |

Not errors: one item marked in many places; many markers in one file.

## 4. Suspects (decidable triggers; an AI agent judges them)

Each link is a pair (item ID, file). `.emberdeck/links.json` (committed) keeps one entry per confirmed pair: the git
blob ID of the file when it was confirmed (written to the object store with `git hash-object -w`), the item's
fingerprint (the item text with references counted as their target ID, as in trust proposal v3 point 6), the
confirming actor and the time.

| ID | Suspect | Trigger | Question for the AI |
|---|---|---|---|
| S1 | New link | a pair has no entry | does the target carry out (or, in a test, verify) the item? |
| S2 | Code changed | the file's blob ID differs from the entry; the AI is given `git diff <old blob> <new blob>` | does it still? |
| S3 | Item changed | the item's fingerprint differs from the entry | does the code follow the new text? |
| R1 | Requirement without implementation | no marker in a non-test file | report only |
| R2 | Requirement without test | no marker in a test file | report only |

An entry whose marker is gone is dropped by the next `confirm`. R1 and R2 do not block, because the documents are
written before the code (PRD-first) and a requirement may wait for its implementation.

**Gate.** The pre-commit hook runs `emberdeck check` for C1 to C5. CI fails on any error and on any open suspect
(S1 to S3).

## 5. Clearing a suspect (AI only)

- An auditor agent judges the suspect and runs `emberdeck confirm <uuid> <path>`, which writes the entry with
  `by: <producer>/<version>` (OKF §7 actor convention).
- The auditor is a different model from the one that wrote the change (configured; the HANDOFF quality-assurance task).
  emberdeck records the actor but cannot prove who wrote the code.
- When code and document disagree, the requirement governs (format rule 14: requirements state intended behaviour) and
  the code is fixed. When the AI cannot tell which is intended, it asks a person: this is the second of the two human
  touchpoints.

## 6. What emberdeck does not do

It does not parse any language, know what a target is, follow calls, notice changes in other files the target depends
on, or enforce the comment ban (each language's linters do that).

## 7. Consequence for trust and approval (item 7)

Trust proposal v3 rests on a human approval (`verified: human:<id>`; agents never approve). Under the AI-only principle
the approver becomes an auditor agent, and `verified` holds a `<producer>/<version>` event, which OKF §5.3 classifies
as machine-confirmed. Item 7 is redesigned in its own proposal, reusing v3's fingerprints.

## Evidence

| Claim | Source |
|---|---|
| A tag scanner need not understand the language | OpenFastTrace user guide, input_format_support.md (commit `e51e323b`): the Tag Importer "does not really understand the surrounding format, but instead looks for certain patterns" |
| Flagging code after a requirement changes is worth having | OpenFastTrace, understanding_and_fixing_broken_requirement_branches.md: "Outdated" coverage "is one of the most useful safeguards in OFT" |
| Language awareness covers few languages and needs a language-agnostic fallback | StrictDoc user guide (commit `54aeb144`): language-aware parsers for "supported source file types"; "For other source file types, StrictDoc falls back to a general parser that is agnostic of specific programming languages" |
| Per-language analysis is large | graphify v0.9.104: 15 node-type tables, bespoke modules per language, regular expressions for 7 languages; 48,319 lines (`tools.md`, Addendum) |
| Agents may confirm content in OKF | OKF v0.2 §7: `<producer>/<version>` "for agents and tools"; §5.3: "`verified` by non-`human:` actors only ⇒ machine-confirmed"; §5.2: "who wrote a concept need not be who confirmed it" |

## Prototype

`sim/edlink.py` implements sections 1 to 5 with no language knowledge; `sim/run_sim.sh` runs it on a 23-file fixture in
16 languages and formats. All 9 planted errors were found and nothing else; the limits found are listed in
`sim/RESULTS.md` (a false link from a JSON string, `REM` comments, file-level S2 noise, S3 fan-out).
