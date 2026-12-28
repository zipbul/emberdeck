---
type: Feature
title: Command line
description: "What every emberdeck command shares: names and options, exit statuses, paths it refuses, and the first run without a bundle."
sources:
  - id: commonmark
    resource: https://spec.commonmark.org/0.31.2/
    title: CommonMark Spec, version 0.31.2
  - id: gnu
    resource: https://www.gnu.org/prep/standards/html_node/Errors.html
    title: GNU Coding Standards, Formatting Error Messages
  - id: usability
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
    title: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16
  - id: gnu-cli
    resource: https://www.gnu.org/prep/standards/html_node/Command_002dLine-Interfaces.html
    title: GNU Coding Standards, Standards for Command Line Interfaces
  - id: phase4
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
    title: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22
  - id: names
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-01-cli-names/record.md
    title: Command and option names, the owner's direction of 2026-12-01
  - id: naming
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-26-cli-naming/review-fable.md
    title: Adversarial review of the CLI naming proposal, 2026-11-26
  - id: uninstall
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-26-install-uninstall/record.md
    title: install and uninstall, the owner's direction of 2026-11-26
  - id: posix
    resource: https://pubs.opengroup.org/onlinepubs/9699919799/basedefs/V1_chap03.html
    title: POSIX.1-2017 Base Definitions, 3. Definitions
  - id: tests
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
    title: Tests and the engineering file, the owner's direction of 2026-11-27
  - id: standard-readme
    resource: https://github.com/RichardLitt/standard-readme
    title: standard-readme
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-28T12:44:19Z
---

# Purpose

An agent, a person or a tool that has used one emberdeck command knows how the others behave: they share their names and
options, exit alike in the same situation and refuse the same paths.

Not in scope: what each command does, which the feature it belongs to states.

# Rules

## The standard options --version and --help

- ID: 1916e24a-9ae7-46d0-8aec-ea5ecd62cf56
- Statement: All programs should support two standard options, `--version` and `--help`. `--version` prints the
  program's name, version, origin and legal status, all on standard output, and then exits successfully; its first line
  is easy for a program to parse, holds the program's canonical name, and the version number proper starts after its
  last space. `--help` outputs brief documentation for how to invoke the program on standard output, then exits
  successfully. Once either is seen, other options and arguments are ignored and the program does not perform its normal
  function.
- Source: 4.8 Standards for Command Line Interfaces, 4.8.1 --version, 4.8.2 --help[^gnu-cli]

# Decisions

## Exit status of every command

- ID: 2af915b3-42b2-40eb-a817-732eec4096aa
- Statement: Every emberdeck command exits 0 on success; 1 when it did its work and the answer is a problem in what it
  read, or when a rule refuses a request whose command line and paths it can use; and 2 when its invocation or
  environment keeps it from working: a command line it cannot use, a path it cannot reach or use, an input it cannot
  read or an output it cannot write.
- Rationale: An [agent](../project.md#term:agent) tells from the exit status alone, whichever command it ran, a problem
  to correct from a command that could not work.[^usability]
- Alternatives: An exit rule of each command's own: the same situation is then answered differently from command to
  command.[^usability]

## A bundle not yet written

- ID: 85fccd17-75d5-42e6-b50d-25737c0cc5fe
- Statement: For `emberdeck check`, `emberdeck status` and `emberdeck confirm`, nothing at the
  [bundle](../project.md#term:bundle) path, in a directory that exists, is a bundle not yet written: a problem in what
  the command read, answered with what to write first. A parent directory that does not exist and a symbolic link whose
  target does not exist are instead a path the command cannot reach or use ([Exit status of every
  command](#2af915b3-42b2-40eb-a817-732eec4096aa)).
- Rationale: A first use is told how to start, whichever of the three commands it runs; a broken link is a broken setup,
  not a first use.[^usability]
- Alternatives: `emberdeck status` reading it as a bundle it cannot read, with exit 2, and `emberdeck check` as a bundle
  without files, with a [finding](../validation/validation.md#term:finding) for each file it must hold: one situation
  then has two answers.[^usability]

## What a message names is a promise

- ID: 487e2a12-ddb9-43d4-88ed-cd47ec18b0ca
- Statement: What an emberdeck message names, the path and what fails, and the command it gives for a fix are promises;
  its wording is not. A printed command carries the [bundle](../project.md#term:bundle) path as the command took it,
  given or by default, not the resolved absolute one.
- Rationale: An [agent](../project.md#term:agent) or a tool acts on what a message names and on the command it gives,
  not on its words.[^usability] The path as taken keeps to [Characters of the bundle
  path](#1234dbff-13a5-4921-9362-96ac931f4cb5), which the absolute one may not.
- Alternatives: The wording a promise too: the text of a message could then never change.[^usability]

## Four delivery commands

- ID: cf4f3e7c-e0a4-4397-8299-b0996896fa0b
- Statement: Delivery adds four commands: `emberdeck install`, `emberdeck uninstall`, `emberdeck instructions` and
  `emberdeck new`.
- Rationale: Installing and updating, removing, printing a [role](delivery.md#term:role)'s instructions, and creating
  documents and [items](../project.md#term:item) with their IDs each need what no other command does; beyond that,
  commands stay few ([Three commands](../trust/trust.md#381df6c4-e25f-4173-8ba3-0d7d3e8cf4e1)).[^phase4][^usability]
- Alternatives: An `agent` command group with the [agent](../project.md#term:agent) as an argument, and a `--ci` flag:
  not the simplest form.[^phase4] The name `guide` for `instructions`: it has no precedent.[^phase4] Removal as
  `install --remove`: an option would invert its command.[^naming][^uninstall]

## Command and option names

- ID: 73a97e8c-07af-42d2-9ef9-ac9087eb107d
- Statement: `emberdeck` takes `-h`, `--help`, `-V` and `--version`, and has these commands, each with `-h` and
  `--help`:
  - `check [--strict] [--bundle <DIR>]`, with `--strict` the check of a merge;
  - `status [<PATH>] [--bundle <DIR>]`;
  - `confirm <PATH> --if-match <TOKEN> --by <ACTOR> [--bundle <DIR>]`, `<TOKEN>` being the
    [token](../trust/trust.md#term:token) of what was reviewed, and with `--baseline` in place of `<PATH>` for a
    [baseline](../trust/trust.md#term:baseline);
  - `confirm --by-human <ID> <PATH> --if-match <TOKEN> [--bundle <DIR>]`, also with `--baseline` in place of `<PATH>`;
  - `instructions <ROLE> [--bundle <DIR>]`;
  - `install [--agent <AGENT>]... [--enforcement | --no-enforcement] [--bundle <DIR>]`;
  - `uninstall`;
  - `new project [--bundle <DIR>]`, `new domain <PATH> [--bundle <DIR>]`, `new feature <DOMAIN> <NAME> [--bundle <DIR>]`
    and `new <KIND> <DOCUMENT> [--bundle <DIR>]`, `<KIND>` being the kind of an [item](../project.md#term:item): `rule`,
    `decision` or `requirement`.
- Rationale: A name is the one that two tools or one standard use for the same job, else the
  [bundle](../project.md#term:bundle)'s own term, and one thing has one name, so the bundle is `--bundle` on every
  command that takes it.[^names] The forms of `confirm` follow [One form for a person's
  confirmation](../trust/trust.md#04f31dd6-a40b-412a-89b1-7edaecdb84b0) and [A baseline is recorded with its own
  flag](../trust/confirmation.md#5dff5a06-d644-48d2-bc02-9b4a34c5912e).
- Alternatives: For the merge check, `gate`, which no examined tool has, or `status --strict`: `status` shows a state,
  while `check` verifies. For `--if-match`, `--token`, which elsewhere is a credential, or `--given`, which no examined
  tool has. A command `help`: its output is that of `--help`.[^names]

## Characters of the bundle path

- ID: 1234dbff-13a5-4921-9362-96ac931f4cb5
- Statement: A [bundle](../project.md#term:bundle) path is not empty, holds only the letters and digits of ASCII, `.`,
  `_`, `-` and `/`, and does not begin with `-`.
- Rationale: Every [installed](delivery.md#term:installed) and printed command then needs no shell quoting, and the path
  is never read as an option.[^phase4] The characters are POSIX's portable filename character set and `/`.[^posix]
- Alternatives: Any path, with `./` put before one that begins with `-`: each place a command is written then needs a
  quoting rule.[^phase4] The letters and digits of Unicode outside ASCII: none is in POSIX's portable filename character
  set.[^posix][^tests]

## A README for people

- ID: 61f7a9f1-12a1-4936-9469-d268c0af321f
- Statement: The repository has a README for people, in standard-readme's order,[^standard-readme] that tells what
  emberdeck does, why it is useful, how to get started, where to get help and who maintains it. It opens with a
  description of under 120 characters that says what emberdeck is and what it is for, which is also the description of
  the GitHub repository and opens `emberdeck --help`.[^usability]
- Rationale: Without it a new user learns nothing of what emberdeck is for or how to start.[^usability]
- Alternatives: A README that also serves [agents](../project.md#term:agent): the [skills](delivery.md#term:skill) and
  the [instruction blocks](delivery.md#term:instruction%20block) serve them.[^usability]

# Requirements

## Refuse a bundle path outside its characters

- ID: 37dd683f-6678-4487-9fbf-9da65207809b
- Statement: The product MUST, in every command that takes a [bundle](../project.md#term:bundle) path, refuse one that
  breaks [Characters of the bundle path](#1234dbff-13a5-4921-9362-96ac931f4cb5), with exit 2 and a reason on standard
  error naming that rule and the path, its bytes that are not UTF-8 escaped so that it reads as no other path.
- Rationale: Carries out [Characters of the bundle path](#1234dbff-13a5-4921-9362-96ac931f4cb5) and [Exit status of
  every command](#2af915b3-42b2-40eb-a817-732eec4096aa). With a replacement character for such bytes, two paths would
  read alike.[^tests]

## Print the line of a bundle not yet written

- ID: 138cf4a7-1fa9-455c-8286-0c62be5d86f2
- Statement: The product MUST, on `emberdeck check`, `emberdeck status` and `emberdeck confirm` given a
  [bundle](../project.md#term:bundle) not yet written ([A bundle not yet
  written](#85fccd17-75d5-42e6-b50d-25737c0cc5fe)), write no file, print only one JSON line on standard output, with
  `bundle`, the resolved absolute path of the bundle, and `next`, the command `emberdeck new project --bundle <bundle>`
  that writes its first document, with the bundle path as the command took it, and exit 1.
- Rationale: Carries out [A bundle not yet written](#85fccd17-75d5-42e6-b50d-25737c0cc5fe) and [What a message names is
  a promise](#487e2a12-ddb9-43d4-88ed-cd47ec18b0ca).

## Refuse a symbolic link or a wrong kind among emberdeck's own files

- ID: f92ca092-8772-4254-bdd8-3334f97e9fbf
- Statement: The product MUST, in every command, write and remove nothing and exit 2, with a reason on standard error
  naming the path, when a path it uses among emberdeck's own files is a symbolic link or of the wrong kind: a path under
  the [bundle](../project.md#term:bundle)'s `.emberdeck/`, one that holds or is to hold what `emberdeck install`
  [owns](delivery.md#term:owned), `emberdeck.json`, or a directory on the way to one of these from the bundle or the
  repository's root.
- Rationale: Carries out [Exit status of every command](#2af915b3-42b2-40eb-a817-732eec4096aa): such a path is one the
  command cannot use.[^usability] Through a link, a command would write or remove a file elsewhere.

## Print the version

- ID: b02c1cfd-6764-4fee-aca7-8415fa398631
- Statement: The product MUST, on `--version` or `-V` given to `emberdeck`, print `emberdeck <version>`, with the
  version of the running binary, as the first line on standard output, do nothing else and exit 0.
- Rationale: Carries out [The standard options --version and --help](#1916e24a-9ae7-46d0-8aec-ea5ecd62cf56): the line is
  the one a program parses.

## Print how to invoke a command

- ID: 1bcfefe0-7cbb-4754-b3e6-410e6cbd21d3
- Statement: The product MUST, on `--help` or `-h` given to `emberdeck` or to one of its commands, print on standard
  output how to invoke the program or that command, naming each of its commands, or each argument and option the command
  takes ([Command and option names](#73a97e8c-07af-42d2-9ef9-ac9087eb107d)), do nothing else and exit 0; the help of
  `emberdeck` opens with the description of [A README for people](#61f7a9f1-12a1-4936-9469-d268c0af321f) and ends with
  the exit statuses of [Exit status of every command](#2af915b3-42b2-40eb-a817-732eec4096aa).
- Rationale: Carries out [The standard options --version and --help](#1916e24a-9ae7-46d0-8aec-ea5ecd62cf56) and [A
  README for people](#61f7a9f1-12a1-4936-9469-d268c0af321f): an [agent](../project.md#term:agent) learns from it what a
  command takes, and a new user what emberdeck is for.[^usability]

## Exit 2 on a usage error

- ID: 24ebae04-2822-4265-b175-02ff37994ef1
- Statement: The product MUST, on a command line that names no command or one `emberdeck` does not have, gives an
  argument or option the command does not take ([Command and option names](#73a97e8c-07af-42d2-9ef9-ac9087eb107d)), an
  option without its value or with one it does not take, or two options that exclude each other, or lacks an argument
  the command requires, write on standard error a reason that names the command, argument or option at fault or missing,
  do nothing else and exit 2. The line is read from the left: a request of [Print how to invoke a
  command](#1bcfefe0-7cbb-4754-b3e6-410e6cbd21d3) or [Print the version](#b02c1cfd-6764-4fee-aca7-8415fa398631) read
  before a fault is answered and the rest ignored, and a missing argument or two options that exclude each other count
  as faults only at the end of the line.
- Rationale: Carries out [Exit status of every command](#2af915b3-42b2-40eb-a817-732eec4096aa) and [The standard options
  --version and --help](#1916e24a-9ae7-46d0-8aec-ea5ecd62cf56): the standard ignores the other options and arguments
  once either option is seen,[^gnu-cli] and those before it are read first.

## Exit 2 when an output cannot be written

- ID: c645ab12-33ea-469b-833c-67847b29845e
- Statement: The product MUST exit 2, with a reason on standard error naming standard output, when a command cannot
  write its result there, whatever the result says.
- Rationale: Carries out [Exit status of every command](#2af915b3-42b2-40eb-a817-732eec4096aa): a reader that received
  part of a result, or none, must not take it for the whole.

## Answer the first of several problems

- ID: 851613e7-c78a-4afa-aa84-1076a2c098c9
- Statement: The product MUST, where one run of a command meets several problems whose outcomes cannot all be, give the
  outcome of the one that comes first in this order: [Exit 2 on a usage error](#24ebae04-2822-4265-b175-02ff37994ef1),
  [Refuse a bundle path outside its characters](#37dd683f-6678-4487-9fbf-9da65207809b), [Refuse a bundle path outside
  the root](install.md#d12af56a-3845-42e9-b4b7-792a6d93740b), [Take a baseline only from its
  flag](../trust/confirmation.md#0f729437-7e95-4f1a-9e45-4daad377b42d), [Accept a person's confirmation in one
  form](../trust/confirmation.md#d03ea936-2f66-452d-a5f9-a44313347dc3), [Refuse a path it cannot
  use](new.md#12607c97-7a91-44ad-a53f-fa45ecf35511), [Print the line of a bundle not yet
  written](#138cf4a7-1fa9-455c-8286-0c62be5d86f2), a [bundle](../project.md#term:bundle) or code that cannot be read,
  [Scan only with a valid configuration](../code-linkage/declarations.md#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9), [Name
  documents and files by path](../trust/confirmation.md#bf70ea66-5ce2-43f0-826c-aadc52212bf2), [Refuse an unusable
  actor](../trust/confirmation.md#1a67f4ab-314a-4cb7-9e23-a27073e9d167), any other.
- Rationale: Carries out [Exit status of every command](#2af915b3-42b2-40eb-a817-732eec4096aa): what keeps the command
  from judging the rest is corrected first.

## Count lines from 1

- ID: a27e29f2-4573-4e23-b030-1ad618647e45
- Statement: The product MUST, wherever it prints the number of a line, count the lines of the file from 1; a line feed,
  a carriage return and a line feed, or a carriage return alone ends one.
- Rationale: Lines are counted as the GNU Coding Standards ask of error messages[^gnu] and end where CommonMark ends
  them.[^commonmark]

[^usability]: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
[^gnu-cli]: GNU Coding Standards, Standards for Command Line Interfaces https://www.gnu.org/prep/standards/html_node/Command_002dLine-Interfaces.html
[^phase4]: emberdeck v2 phase 4 plan, its owner decisions approved 2026-11-22 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-21-phase4-plan/plan.md
[^names]: Command and option names, the owner's direction of 2026-12-01 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-01-cli-names/record.md
[^naming]: Adversarial review of the CLI naming proposal, 2026-11-26 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-26-cli-naming/review-fable.md
[^uninstall]: install and uninstall, the owner's direction of 2026-11-26 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-26-install-uninstall/record.md
[^posix]: POSIX.1-2017 Base Definitions, 3. Definitions https://pubs.opengroup.org/onlinepubs/9699919799/basedefs/V1_chap03.html
[^tests]: Tests and the engineering file, the owner's direction of 2026-11-27 https://github.com/zipbul/emberdeck/blob/main/research/2026-11-27-tests/record.md
[^standard-readme]: standard-readme https://github.com/RichardLitt/standard-readme
[^gnu]: GNU Coding Standards, Formatting Error Messages https://www.gnu.org/prep/standards/html_node/Errors.html
[^commonmark]: CommonMark Spec, version 0.31.2 https://spec.commonmark.org/0.31.2/
