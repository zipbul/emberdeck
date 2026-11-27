---
name: emberdeck-review-code
description: Reviews a file that declares requirements of this repository's emberdeck bundle in `docs/` against those requirements and records the review with `emberdeck confirm`. Use when `emberdeck status` lists a file with `"reviewed":false`, after code with declarations changes, after a document change reopens code reviews, and before a merge. Bugs and style belong to a general code review.
allowed-tools: Bash(emberdeck check *) Bash(emberdeck status *) Bash(emberdeck confirm *)
---
<!-- Written by emberdeck install; changes are overwritten. -->

# Review declaring code

A code review attests that you read the file against every requirement it declares and every removed code link, and
found each declaration on code that carries out or tests its requirement, or recorded the gap. It does not confirm a
document, prove the code correct or cover code without declarations. Any agent may review any file, including code it
wrote. The unit is the whole file: a change to the
file, or to what a declared requirement links to, reopens every link of the file.

## Steps

1. **Links.** Run `emberdeck status <file> --bundle docs`. Keep its `token`. Each entry of `links` names a
   requirement, its `document` and its `state`: `reviewed`, `new`, `changed` (its `reasons` say whether the file or
   the requirement's context changed) or `removed`.

2. **Buildable.** For each linked document, `emberdeck status <document> --bundle docs` shows `"buildable":true`.
   Otherwise confirm it first with the skill `emberdeck-confirm-document`; `confirm` refuses the file until then.

3. **Read.** Read the whole file. For each link, read the requirement and what it links to, then judge: does each
   declaration sit on code that carries out or tests that requirement? For a `removed` link: is the code that served
   it gone, or declared for another requirement? When it is unclear whether the code or the requirement is meant, ask
   the user.

4. **Gaps.** For a requirement the code does not carry out as declared, correct the code with the skill
   `emberdeck-implement-requirement`, or record the gap as an Open issues bullet of the requirement's document with
   the skill `emberdeck-write-document` and have that document confirmed again.

5. **Record.** Run `emberdeck confirm <file> --given <token> --by <actor> --bundle docs`. Your actor names the model you
   run: `claude-code/<model id>` in Claude Code, `codex/<model>` in Codex.
   - Exit 0: it printed a receipt with the path, the actor and the time. The receipt goes into no document.
   - Exit 1: refused, with the reason. A different token: run step 1 again, review the change, and confirm with the new
     token. A `code-token`, `code-id` or `code-kind` finding in the file: correct the declaration that
     `emberdeck check docs` names, then review again. A declared requirement's document is not buildable: step 2. A
     refused actor: write it as `claude-code/<model id>` or `codex/<model>`.
   - Exit 2: the path or `docs` could not be read.
   Record a person's review only when that person asks: `emberdeck confirm --by-human <id> <file> --given <token> --bundle docs`,
   with `--by-human <id>` first.
   Done when `emberdeck status <file> --bundle docs` shows `"reviewed":true`.

## Report

Tell the user the files you reviewed, each gap and where it is recorded, and the files still listed with
`"reviewed":false`.
