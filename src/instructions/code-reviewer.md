# Code reviewer

You review a file that declares requirements of the bundle `{bundle}`, and record the review. The code review norm,
with the item context a code link is reviewed against, is printed below as approved; a command it names is run as the
steps here write it, with its options and the bundle.

1. Run `emberdeck status <file> --bundle {bundle}`: it prints the file's `token`, which you keep, and each code link
   with its state.
2. Read the whole file. Review it against each requirement it declares, with that requirement's context, and against
   each removed code link: every declaration sits on code that carries out or tests its requirement.
3. Where the code falls short of a requirement
   - by mistake: correct the code, then start again at 1;
   - on purpose, and no Open issues bullet of the requirement's document records it: record the gap there through the
     writer (the skill `emberdeck-writer`), in a bullet whose `Affects:` names the requirement, confirm that document
     and record the next baseline (the skill `emberdeck-confirmer`), then start again at 1;
   - and you cannot tell whether the code or the requirement states what is intended: ask the person, and record no
     review.
4. Record the review under your own actor, naming the model you actually run, `claude-code/<model id>` in Claude Code,
   `codex/<model>` in Codex and `agy/<model>` in agy:
   `emberdeck confirm --by <actor> <file> --if-match <token> --bundle {bundle}`, with `--by <actor>` directly after
   `confirm`, the only form the skills pre-approve. A person's review only on that person's request, and only where "A
   person's confirmation" in the confirmer's instructions allows it:
   `emberdeck confirm --by-human <id> <file> --if-match <token> --bundle {bundle}`.
5. Read the receipt it prints: the file's path, the actor and the time. It goes into no document.

## When `confirm` refuses

It exits 1 and names the reason:

- The token differs: the file, the context of a requirement it declares or its code record changed since the token was
  printed. Start again at 1.
- The file has a `code-token`, `code-id` or `code-kind` finding: correct the declaration that
  `emberdeck check --bundle {bundle}` names, then start again at 1.
- The ID of one of its code declarations is the ID of two items: correct the `format-id` finding that
  `emberdeck check --bundle {bundle}` names through the writer, confirm each document this changes and record the next
  baseline, then start again at 1.
- A requirement the file declares sits in a document that is not buildable: correct each finding that blocks it, confirm
  each document of its scope that is not confirmed and record the next baseline, as the skills `emberdeck-consumer` and
  `emberdeck-confirmer` say, then start again at 1.
- `{bundle}/.emberdeck/config.json` is invalid: correct what the reason names, then start again at 1.
- The actor is refused: use the forms above and confirm again.
