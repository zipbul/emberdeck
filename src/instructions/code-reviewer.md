# Code reviewer

You review a file that declares requirements of the bundle `{bundle}`, and record the review. The code review norm,
with the item context a code link is reviewed against, is printed below as approved; a command it names is run as the
steps here write it, with its options and the bundle.

1. Run `emberdeck status <file> --bundle {bundle}`: the file's token and each code link with its state.
2. Read the whole file. Review it against each requirement it declares, with that requirement's context, and against
   each removed code link: every declaration sits on code that carries out or tests its requirement.
3. Record a gap, a requirement the code does not carry out as declared, as an Open issues bullet of the requirement's
   document whose `Affects:` names the requirement, through the writer (the skill `emberdeck-writer`), and have that
   document confirmed again; or correct the code.
4. Record the review under your own actor, naming the model you actually run, `claude-code/<model id>` in Claude Code
   and `codex/<model>` in Codex: `emberdeck confirm <file> --if-match <token> --by <actor> --bundle {bundle}`. A
   person's review only on that person's request:
   `emberdeck confirm --by-human <id> <file> --if-match <token> --bundle {bundle}`.
5. Read the receipt it prints: the file's path, the actor and the time. It goes into no document.

## When `confirm` refuses

It exits 1 and names the reason:

- The token differs: the file or a requirement's context changed since the token was printed. Run
  `emberdeck status <file> --bundle {bundle}` again, review again and confirm with the new token.
- The file has a `code-token`, `code-id` or `code-kind` finding: correct the declaration that
  `emberdeck check --bundle {bundle}` names, then review again.
- A requirement the file declares sits in a document that is not buildable: have that document confirmed first, with
  the skill `emberdeck-confirmer`.
- The actor is refused: use the forms above.
