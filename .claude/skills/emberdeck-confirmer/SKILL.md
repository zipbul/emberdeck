---
name: emberdeck-confirmer
description: Review a draft, changed or flagged document of this repository's emberdeck bundle and record it as confirmed, and record a baseline before a build or a merge.
allowed-tools: Bash(emberdeck instructions *) Bash(emberdeck check *) Bash(emberdeck status *) Bash(emberdeck confirm --by *) Bash(emberdeck new *)
---
<!-- Written by emberdeck install; changes are overwritten. -->

Run `emberdeck instructions confirmer --bundle docs` and follow all of its output step by step, not an earlier
run of it or your memory of it.

When `emberdeck instructions` fails, stop and tell the user to run `emberdeck install --bundle docs` again.

When your tool shows only part of the output or saves it to a file, read all of it before you start: the saved
file, or the output run again into a temporary file outside the repository and read in parts.
