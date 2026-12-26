# emberdeck

A tool that keeps a product's specification as linked documents that AI agents write, review and build from.

AI coding agents build a product from what they are given. With emberdeck that is a specification in your repository,
in Markdown: one document for the whole product, one for each domain and one for each feature. You discuss the product
with your agent; the agent writes the documents, reviews them and builds from them.

- **The reasons stay with the rules.** Each document says what its part must do, why, and how it is used.
- **An agent knows what it may build from.** Each review is recorded, and a later change to what was reviewed ends it.
- **A change shows what it touches.** What refers to a changed rule, decision, requirement or term is flagged for review.
- **Code and requirements find each other.** Code declares the requirement it carries out, and emberdeck lists both ways.

It works with Claude Code, Codex and Antigravity (agy).

## Background

Every document has the same sections, and leaves out those that would be empty:

| Section | What it holds |
|---|---|
| Purpose | the problem, who it is for, and what is in and out of scope |
| Terms | the words that have one fixed meaning |
| Rules | what a source outside the product says, such as a law or a standard |
| Decisions | what was chosen, why, and what was not |
| Use cases | how the product is used, step by step |
| Requirements | what the product, or the people who run it, must do |
| Open issues | what is not settled yet |

Business strategy, revenue goals, development design and code stay out of them. emberdeck is specified this way itself:
[docs/](docs/index.md) is an example to read.

## Install

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/zipbul/emberdeck/releases/download/vX.Y.Z/emberdeck-installer.sh | sh
```

For `vX.Y.Z`, write the version of a [release](https://github.com/zipbul/emberdeck/releases). It installs on macOS and
Linux, x86-64 and ARM64; [SECURITY.md](SECURITY.md) says how to verify a release.

Then, in the root of your repository:

```sh
emberdeck install
```

It asks which of your agents to install for, and whether to apply each recommended setting: the prompt that asks you
before a confirmation is recorded as yours, and the GitHub workflow that checks every pull request. Its last line names
the steps only you can do. After installing a newer release, run it again.

## Usage

Start your agent in the root of the repository, tell it what the product must do, and ask for the documents:

> Specify this product with emberdeck.

The agent asks you about each choice nobody has made yet, writes the documents in `docs/`, reviews them and records each
review. When you ask it to build, it builds from the reviewed documents and declares in the code which requirement the
code carries out. When the product must change, the documents change first, then the code.

### CLI

```sh
emberdeck status          # which documents may be built from, and what waits for a review
emberdeck check           # what is wrong in the documents and in the code's declarations
emberdeck check --strict  # the same, and every open review: the check of a merge
emberdeck uninstall       # remove what emberdeck install wrote; the documents stay
emberdeck --help          # every command, with those the agents use
```

The documents are in `docs/` unless `--bundle <dir>` names another directory.

## Maintainers

[zipbul](https://github.com/zipbul)

## Contributing

Ask questions and report bugs in the [issues](https://github.com/zipbul/emberdeck/issues), and report a vulnerability as
[SECURITY.md](SECURITY.md) says. A change to what emberdeck does starts in its specification, [docs/](docs/index.md),
before the code.

## License

[MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE), © The emberdeck Contributors
