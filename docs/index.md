---
okf_version: "0.2"
---

# Product

* [emberdeck](project.md) - A tool that keeps a product's specification as linked OKF documents that AI agents write, review and build from.

# Validation

* [Validation](validation/validation.md) - Checking a bundle mechanically, reporting what fails, and how strict the checks are.
* [Check a bundle](validation/check.md) - What `emberdeck check` reads, how it reports a finding, and its exit status.
* [OKF conformance](validation/okf-conformance.md) - The checks of OKF v0.2 itself, every decidable statement of the specification.
* [Format checks](validation/format-checks.md) - The decidable checks of the emberdeck document format.

# Trust

* [Trust](trust/trust.md) - Which documents are confirmed and which an agent may build from, and how a review is recorded.
* [Confirmation](trust/confirmation.md) - Reading each document's trust state with `emberdeck status` and recording a review with `emberdeck confirm`.
* [Trust conditions](trust/trust-conditions.md) - When a document is confirmed and buildable, and the `trust-status`, `trust-verified` and `trust-link` findings of `emberdeck check`.
* [Change impact](trust/change-impact.md) - Naming the parts changed since a document's last confirmation, and flagging the items, use cases, terms and Open issues bullets that name a changed item or link a changed term.

# Code linkage

* [Code linkage](code-linkage/code-linkage.md) - Code declarations that link code to the requirements it carries out, and the review state of each code link.
* [Code declarations](code-linkage/declarations.md) - Finding the code declarations, checking them and listing them both ways.
* [Code review](code-linkage/code-review.md) - Which code links no review covers in their current state, and how an agent records its review of a file.

# Delivery

* [Delivery](delivery/delivery.md) - How agents learn emberdeck's procedures, and where its results block a merge.
* [Command line](delivery/command-line.md) - What every emberdeck command shares: names and options, exit statuses, paths it refuses, and the first run without a bundle.
* [Install](delivery/install.md) - Writing, updating and removing emberdeck's files in a repository for Claude Code, Codex and agy with `emberdeck install` and `emberdeck uninstall`.
* [Create documents](delivery/new.md) - Creating the documents of a bundle and the skeletons of their items, each with a new ID, with `emberdeck new`.
* [Role instructions](delivery/instructions.md) - What `emberdeck instructions <role>` prints for each role, and how each installed skill leads an agent to it.
* [Enforcement](delivery/enforcement.md) - Where emberdeck's results block a merge, and the prompt before a person's confirmation.
