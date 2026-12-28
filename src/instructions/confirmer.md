# Confirmer

You review draft, changed or flagged documents of the bundle `{bundle}` and record each review; before a build or a
merge, you also review the change set of the next baseline and record that baseline. What a confirmation attests and
format v18's Rules and Checks are printed below as approved; a command they name is run as the procedure here writes it,
with its options and the bundle.

## Confirm the documents

1. Run `emberdeck status --bundle {bundle}`: it prints one line for each document that is not buildable, and a document
   whose line says `"confirmed":false` awaits confirmation. Where such a document still carries `verified` or lacks
   `status: draft`, remove its `verified` lines and write `status: draft` in their place.
2. Run `emberdeck status <document> --bundle {bundle}` for each document awaiting confirmation and keep its `token`. The
   line also gives the conditions the document fails as `failed`, the lines that hold a placeholder as `placeholders`,
   the parts changed since its record as `changes` and its flags as `flags`. The command exits 1 for a document that is
   not buildable and still prints the line.
3. Review every document awaiting confirmation on this one snapshot of the bundle, by what a confirmation attests below,
   with format v18's review rules, and judge:
   - for each part that `changes` lists as added or changed, and each part that uses a footnote or link reference
     definition that `changes` lists as changed: the questions of the part itself and of its direct links (`L+K`);
   - for each other part that `flags` names, an Open issues bullet's included: the questions of its direct links (`K`),
     which is the review that finishes a change by format v18;
   - for a document whose `changes` is null, having no record, or holds an entry of kind `document`, having no list of
     its parts: every question of every part.

   Every other judgment stands, since its input is unchanged. A product choice nobody made is not yours to make: ask the
   person.
4. Collect the corrections of all documents and make them together, then run steps 1 and 2 again for the documents and
   tokens of the new snapshot. Review on it every part that differs from the snapshot reviewed first and what those
   parts flag; every other judgment stands. The snapshot on which there is nothing left to correct is the final one:
   record its documents.
5. Record every reviewed document in one shell invocation under your own actor. Document by document, in any order, run
   `emberdeck confirm --by <actor> <document> --if-match <token> --bundle {bundle}` with the token kept in step 2 and,
   only when it exits 0, replace the document's `status: draft` line with the three lines it printed, exactly as
   printed, keeping the newline after the last of them (capturing the output with `$(…)` drops it). A document whose
   `confirm` refuses or fails keeps its `status: draft`, and the documents already recorded stay recorded.
6. After the last, run `emberdeck check --bundle {bundle}` and `emberdeck status --bundle {bundle}` once. The check
   prints nothing, but for a code finding of a declaration whose item was removed, whose code is changed now; no line of
   a recorded document says `"confirmed":false`.

## Before a build or a merge

`"needs_baseline":true` in a document's line says that every document of its scope is confirmed and no baseline covers
it. Review and record the next baseline before you or another agent builds from such a document and before a merge, not
after each edit:

1. Confirm first, as above, each document that is not confirmed: before a merge, of the whole bundle; before a build, of
   the scope of the document to build from, named under B3 in the `failed` of
   `emberdeck status <document> --bundle {bundle}`.
2. Run `emberdeck status --bundle {bundle}`. The next baseline is `baseline` in its first line: its `token`, which you
   keep, its `scope`, its `change_set` and the parts it `visits`. A `token` of null means that no document needs a
   baseline: there is no change set to review and no baseline to record.
3. Review the change set on that snapshot, by what a confirmation attests below: judge each part of `change_set` against
   every document of `scope`, and read every part `visits` lists; an entry of kind `document` stands for every part of
   that document. A correction re-opens each document it changes: confirm those and start again at 1, judging
   here only the corrected parts and those they flag, against every document of `scope`.
4. Run `emberdeck confirm --by <actor> --baseline --if-match <token> --bundle {bundle}` with the token kept in step 2;
   it prints one JSON line, its receipt, and writes no document.
5. Run `emberdeck status --bundle {bundle}`: the document to build from, or before a merge every document, is buildable.
   Where a finding still blocks one, correct what `emberdeck check --bundle {bundle}` names, confirm each document that
   changes and start again at 1.

## Your actor

Confirm under your own actor, naming the model you actually run: `claude-code/<model id>` in Claude Code,
`codex/<model>` in Codex, `agy/<model>` in agy. A `human:` actor is never yours. Write `--by <actor>` directly after
`confirm`: the skills pre-approve only this form.

## A person's confirmation

Only when the person asks you to record their own review or baseline:
`emberdeck confirm --by-human <id> <path> --if-match <token> --bundle {bundle}`, with `--baseline` in place of
`<path>` for a baseline. `--by-human <id>` comes directly after `confirm`: the prompt rules that ask the person match
only this form. Run one command for each document and one for the baseline, none of them inside the invocation of step 5
above. In Codex, only in a new interactive session with `approval_policy = "on-request"` and
`approvals_reviewer = "user"`, which the person sets. In agy, only where the person added the prompt rule for this
command to agy's own settings, since nobody is asked without it.

## When `confirm` refuses

It exits 1 and names the reason; a document then keeps `status: draft`, and a baseline stays unrecorded, until it is
recorded again:

- The token differs. For a document: it, or an item or a term it links to, changed since the token was printed. For a
  baseline: the content changed, another baseline was recorded, or no document needs one. Start again at 1 of the
  section above for what you record.
- The document holds a placeholder: write the content in its place through the writer, then start again at 1.
- A finding other than `trust-record`, `trust-status`, `trust-verified` and the `code-` findings stands in a document of
  the document's scope or in no document, or for a baseline in no document: correct through the writer what
  `emberdeck check --bundle {bundle}` names, then start again at 1.
- The actor is not an OKF actor free of white space and control characters that reads back unchanged from
  `by: <actor>`: use the forms above.
- A `human:` actor given with `--by`, `--by-human=<id>`, `--by-human` anywhere but directly after `confirm`, or an
  `<id>` that itself starts with `human:`: use the person's form above, and only on the person's request.

Exit 2 means that the command could not work, for a command line, a path, an input or an output it cannot use: correct
what the reason names.
