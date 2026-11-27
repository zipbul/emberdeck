---
name: emberdeck-confirm-document
description: Reviews a draft, changed or flagged document of this repository's emberdeck bundle in `docs/` and records the review with `emberdeck confirm`. Use when a document is a draft or not buildable, when `emberdeck status` shows a flag, and when a person asks to record their own review of a document.
allowed-tools: Bash(emberdeck check *) Bash(emberdeck status *) Bash(emberdeck confirm *)
---
<!-- Written by emberdeck install; changes are overwritten. -->

# Confirm a document

A document can be built from once it is confirmed. Any agent may confirm any document, including one it wrote; your
confirmation attests the review of step 3. `emberdeck confirm`
writes the review's record in `docs/.emberdeck/record/` and prints the three `verified` lines the document then
carries; the record and those lines come only from that command.

## Steps

1. **Order.** Run `emberdeck status --bundle docs`. It prints one line per document that is not buildable or has a
   flag. In the line of `emberdeck status <document> --bundle docs`, the failed condition `B2` names the documents it
   links to that are not buildable: confirm those first.

2. **Token.** Run `emberdeck status <document> --bundle docs`. Keep its `token`; read its `failed` conditions and
   its `flags`.

3. **Review.** Read the whole document, the documents it links to and the bundle's term definitions. Read
   `references/format.md` before the first review and again after a conversation summary. Then answer:
   - Does `emberdeck check docs` print nothing?
   - Do rules 4, 5, 6, 7, 8, 8a and 8b hold, and does every product step that needs a requirement reference one?
   - For a changed document, is each entry of `flags` reviewed by rule 15?
   - Is every claim that cites a source supported by that source as you read it now? A source that is silent on the
     claim does not support it; a source you cannot read leaves the claim unsupported.
   - Are the product choices recorded as `references/format.md` requires, and do they contradict no source, no item of
     this document, no item of a document it links to and no term definition of the bundle?
   - Does each product choice from the discussion before writing cite the discussion's record? The record is taken as
     correct.
   The review covers this document against everything it links to, at any depth, and the term set. Each document that
   links to this one is covered by its own review. A confirmation does not attest that code conforms, or that a source
   will say the same later.
   When an answer is no, correct the document with the skill `emberdeck-write-document` and start again at step 2.
   When the answer needs a product choice nobody made, or a source you cannot read, ask the user.
   Done when every answer is yes.

4. **Record.** Run `emberdeck confirm <document> --given <token> --by <actor> --bundle docs`. Your actor names the
   model you run: `claude-code/<model id>` in Claude Code, `codex/<model>` in Codex.
   - Exit 0: it printed three lines.
   - Exit 1: refused, with the reason. A different token means the document or one it links to changed since step 2:
     run step 2 again, review the change, and confirm with the new token. A finding other than a record, metadata or
     code finding: correct it with the skill `emberdeck-write-document` and review again. A refused actor: write it as
     `claude-code/<model id>` or `codex/<model>`.
   - Exit 2: the path or `docs` could not be read.

5. **Write the lines.** Replace the document's `status: draft` line with the three lines `confirm` printed, exactly as
   printed, keeping the newline after the last one; capturing the output with `$(…)` drops it.

6. **Check.** Run `emberdeck check docs` and `emberdeck status <document> --bundle docs`.
   Done when `check` prints nothing and the line shows `"confirmed":true`.

## A person's review

Record a person's review only when that person tells you they reviewed the document and asks you to record it:
`emberdeck confirm --by-human <id> <document> --given <token> --bundle docs`, with `--by-human <id>` as the first two
arguments, so that the person is asked to approve the command. In Codex this works only in a new session whose
approvals go to the user; `codex exec` refuses it. Your own actor never starts with `human:`.

## Report

Tell the user the documents you confirmed and your actor, the documents left unconfirmed and why, and the files that
`emberdeck status --bundle docs` now lists with `"reviewed":false`: review those with the skill
`emberdeck-review-code`.
