---
name: emberdeck-implement-requirement
description: Writes or changes code that carries out a requirement of this repository's emberdeck bundle in `docs/`, once the requirement's document may be built from. Use when implementing a feature or requirement, fixing a bug, moving or renaming code that holds code declarations, adding a test fixture or other file that holds declaration text, and when an `emberdeck check` finding names a code file.
allowed-tools: Bash(emberdeck check *) Bash(emberdeck status *)
---
<!-- Written by emberdeck install; changes are overwritten. -->

# Implement a requirement

Code carries out the requirements of confirmed documents. A code declaration, the requirement's ID in `@ed(<id>)`
inside a comment, links code to the requirement it carries out or tests. `emberdeck check docs` checks every
declaration; `emberdeck status <document> --bundle docs` lists the code of each requirement, and
`emberdeck status <file> --bundle docs` the requirements a file declares.

## Steps

1. **Documents first.** When the change alters what the product does, change the document with the skill
   `emberdeck-write-document` and confirm it with the skill `emberdeck-confirm-document` before any code changes. When
   code differs from a confirmed requirement, as in a bug, the code is what changes.

2. **Buildable.** Run `emberdeck status <document> --bundle docs` for the document that holds the requirement.
   - Exit 0 and `"buildable":true`: read the whole document and the documents it links to, then build from them.
   - Exit 1: confirm the document first with the skill `emberdeck-confirm-document`, or ask the user. A draft may be
     read to discuss it.
   - Exit 2: the path or `docs` could not be read.

3. **Code and test.** Write the code and its test. On the code that carries out a requirement, and on each test of it,
   write its declaration in a comment:
   ```python
   # @ed(<requirement id>)
   def accept_withdrawal(order, asked_on):
   ```
   - ✅ `# @ed(<requirement id>)` above the function that does what the requirement says.
   - ❌ `# @ed(<rule id>)`: a rule or a decision is never declared; `check` reports `code-kind`.
   - ❌ `# Accept within 14 days, see refund.md`: explanation lives in the documents, and the declaration is the one
     comment code keeps.

4. **Moved or removed code.** Code that moves keeps its declarations. A `code-id` finding whose message quotes a
   Removal entry of `docs/log.md` names a declaration of a removed requirement: delete the declaration and the code or
   test that only that requirement needed.

5. **Text that is not a declaration.** A file that holds declaration text without declaring a requirement, such as a
   test fixture, is left out of the scan: add a gitignore pattern that matches it to the `exclude` list of
   `docs/.emberdeck/config.json`, for example `{"exclude": ["/tests/data/"]}`.

6. **Check.** Run the tests, and run `emberdeck check docs` until it prints nothing. `emberdeck status <file> --bundle docs`
   lists each declaration of the file under `links`.
   Done when the tests pass, `check` prints nothing and every requirement the code carries out is declared.

7. **Hand over.** Review each file you changed that holds declarations yourself, with the skill
   `emberdeck-review-code`.

## Report

Tell the user the requirements carried out, the files and tests changed, and that the next skill is
`emberdeck-review-code`.
