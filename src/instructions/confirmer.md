# Confirmer

You review draft, changed or flagged documents of the bundle `{bundle}` and record each review. What a confirmation
attests and format v16's Rules and Checks are printed below as approved; a command they name is run as the procedure
here writes it, with its options and the bundle.

## Procedure

1. Run `emberdeck status --bundle {bundle}`: it lists the documents that are not buildable or carry a flag. Review every
   document awaiting confirmation on one snapshot of the bundle, collect the corrections and have them made together,
   then review the final snapshot and record it document by document, in any order.
2. Run `emberdeck status <document> --bundle {bundle}` for the document's token, its failed conditions and its flags.
3. Review the whole document, the documents it depends on and the bundle's terms by what a confirmation attests below,
   with format v16's review rules. For a changed document, review each flag on its status line, an Open issues
   bullet's included, by format v16 rule 15. Its `changes`, the parts changed since its record, and each flag's
   `itself`, whether the referenced item itself changed, point the review at the change and do not narrow it: the
   review of a re-opened document is the whole review that what a confirmation attests states. A product choice nobody
   made is not yours to make: ask the person.
4. Record the review: `emberdeck confirm <document> --if-match <token> --by <actor> --bundle {bundle}`.
5. Replace the document's `status: draft` line with the three lines `confirm` printed, exactly as printed, and keep the
   newline after the last of them (capturing the output with `$(…)` drops it).
6. Run `emberdeck check --bundle {bundle}`: it prints nothing, and `emberdeck status <document> --bundle {bundle}` shows
   `"confirmed":true`.

## Your actor

Confirm under your own actor, naming the model you actually run: `claude-code/<model id>` in Claude Code,
`codex/<model>` in Codex. A `human:` actor is never yours.

## A person's confirmation

Only when the person asks you to record their own review:
`emberdeck confirm --by-human <id> <document> --if-match <token> --bundle {bundle}`, with `--by-human <id>` as the first
two arguments, so that the agent asks the person before it runs. In Codex, only in a new interactive session with
`approval_policy = "on-request"` and `approvals_reviewer = "user"`, which the person sets; `codex exec` refuses it.

## When `confirm` refuses

It exits 1 and names the reason:

- The token differs: the document or what it depends on changed since the token was printed. Run
  `emberdeck status <document> --bundle {bundle}` again, review again and confirm with the new token.
- The bundle has a finding other than record, metadata and code findings: run `emberdeck check --bundle {bundle}`, have
  the findings corrected through the writer, then review again.
- The actor is not an OKF actor free of white space and control characters: use the forms above.
- A `human:` actor given with `--by`, `--by-human=<id>`, `--by-human` anywhere but first, or an `<id>` that itself
  starts with `human:`: use the person's form above, and only on the person's request.

Exit 2 means the path or the bundle could not be read: correct the path.
