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

Rust code follows [ENGINEERING.md](ENGINEERING.md). A change is done only when `just check` passes; run it before
finishing. Install its tools once with `cargo install --locked just@1.59.0`, then `just setup`; the setup also needs
Node.js 22.12 or later with npm, for the commit message checks.
