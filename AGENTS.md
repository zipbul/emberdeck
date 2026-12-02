<!-- emberdeck:start - written by emberdeck install; text between the markers is overwritten -->
## emberdeck

The product specification of this repository is the emberdeck bundle in `docs/`. Installed by emberdeck 0.4.2;
after an upgrade run `emberdeck install --bundle docs`. Start Claude Code at the repository root: from a
subdirectory it loads none of this repository's hooks or permission rules.

- Documents first: a change to what the product does edits the documents and confirms them before the code.
- Build only from a document that `emberdeck status <document> --bundle docs` shows as buildable. A draft may be
  read to discuss or repair it.
- Use the skill of the task and follow what its `emberdeck instructions <role> --bundle docs` command prints:
  `emberdeck-writer` (write or change a document), `emberdeck-confirmer` (review and confirm one),
  `emberdeck-consumer` (before building from one), `emberdeck-implementer` (code for a requirement),
  `emberdeck-code-reviewer` (review a file that declares requirements).
- Code holds no explanatory comment. Explanation lives in the documents; the declaration of a requirement is the one
  comment code keeps.
- People discuss before documents are written and answer your questions; nothing waits for a person's approval. When
  a document needs a choice nobody made, ask the user and record the answer as a decision.
- Confirm under your own actor, `<producer>/<version>` (`claude-code/<model id>`, `codex/<model>`). Confirm as a
  person only when that person reviewed and asks for it, with
  `emberdeck confirm --by-human <id> <path> --if-match <token> --bundle docs`, `--by-human` first on the command
  line; the person is then asked.
- Never write a review record (`docs/.emberdeck/record/`, `docs/.emberdeck/code/`) or `verified` by hand;
  copy the lines `emberdeck confirm` prints.
- Before you end a turn, `emberdeck check --bundle docs` exits 0, and open reviews and flags are resolved before a
  merge.
<!-- emberdeck:end -->
# emberdeck

## Goal

emberdeck is a tool for writing and maintaining a product's specification as linked documents that AI agents work
from. The documents form a tree: one Project document for the whole product, one per domain,
and one per feature. Each specifies its part:

- how it must behave,
- why it behaves that way,
- how it is used,
- the policies and rules it follows.

Business strategy, revenue and performance goals, and development design or code stay outside the documents.

## Engineering

Rust code follows the owner's decisions in [ENGINEERING.md](ENGINEERING.md). A change is done only when `just check`
passes; run it before finishing. Install its tools once with `cargo install --locked just@1.59.0`, then `just setup`; the setup also needs
Bun 1.4.2 or later, for the commit message checks, and Docker with a socket in the shell that runs it, for actionlint and
act.
