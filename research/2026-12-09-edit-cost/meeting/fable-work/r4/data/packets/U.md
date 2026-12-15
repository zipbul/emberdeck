# Term packet (rule 2)

You are one of several independent judges. Your whole input is this packet; use nothing else (no files, no tools).

Rule 2 of the specification's format: "A term link marks a term a text uses. [...] Each item [...] links every term it uses at least once." A term link is a Markdown link whose destination ends in #term:<key>; one link anywhere in the item is enough for that term.

Below are the 32 terms the specification defines, then 3 items. For each item list every defined term that its text uses in the defined sense, in any grammatical form or shortened form, and say for each whether the item links it. A word that is used in its ordinary sense and not in the defined one is not a use.

Reply with one JSON array and nothing else: [{"item":1,"uses":[{"term":"<label>","linked":true|false,"quote":"<the words that use it>"}]}]

## The defined terms

- **code declaration**: the text `@ed(<id>)` in a file outside the [bundle](../project.md#term:bundle), naming the
  requirement whose ID it holds.
- **code link**: a requirement and a file that declares it.
- **item context**: an [item](../project.md#term:item), with every item, footnote and link reference definition its
  links reach; for another document that a link other than a term link names without an item, every item of it and its
  fingerprint; the Open issues bullets whose `Affects:` names a reached requirement, with the footnote and link
  reference definitions they use and what their links other than those after `Affects:` reach; the term definitions
  these texts link with [term links](../validation/format-checks.md#term:term%20link), with what their links reach; and
  project.md's BCP 14 declaration with what its links reach.[^phase3][^context][^v16]
- **code record**: the file `.emberdeck/code/<path>.json` of the [bundle](../project.md#term:bundle) that holds the last
  review of one file's [code links](#term:code%20link), `<path>` being relative to the scanned directory.[^phase3]
- **role**: one of the five kinds of work an [agent](../project.md#term:agent) does with a
  [bundle](../project.md#term:bundle): writer, confirmer, consumer, implementer and code reviewer.[^phase4]
- **skill**: a directory with a `SKILL.md` file that an [agent](../project.md#term:agent) loads when a task matches its
  description; emberdeck installs one per [role](#term:role), named `emberdeck-<role>`.
- **instruction block**: the standing rules each [agent](../project.md#term:agent) loads in every session: the file
  `.claude/rules/emberdeck.md` for Claude Code, and the text between emberdeck's markers in `AGENTS.md` or
  `AGENTS.override.md` for Codex.
- **recommended settings**: the Stop hook of each [agent](../project.md#term:agent), the prompt rule of each agent
  before a person's confirmation, and the GitHub workflow, which `emberdeck install` writes only with the user's
  consent.
- **owned**: written by `emberdeck install`, overwritten by it, and removed by it or by `emberdeck uninstall`: a file
  that carries emberdeck's marker line, the [instruction block](#term:instruction%20block) between its markers, and an
  entry of `.claude/settings.json` or `.codex/hooks.json` in exactly a form an emberdeck version generates.
- **installed**: present in a repository as `emberdeck install` wrote it; whether emberdeck is installed is read from
  its marked rules file or its [instruction block](#term:instruction%20block).
- **active**: [installed](#term:installed) and also loaded and run by the [agent](../project.md#term:agent) or by
  GitHub, which needs steps only the person can do, such as trusting the repository in each agent.
- **turn**: an [agent](../project.md#term:agent)'s work from a person's message to the stop that the Stop hooks let
  pass, every stop a hook blocked on the way included.
- **open reviews**: what blocks a merge and is reported once in a [turn](#term:turn): a document that is not
  [buildable](../trust/trust.md#term:buildable), a flag, a file with [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration) or a [code
  record](../code-linkage/code-linkage.md#term:code%20record) that is not reviewed, or a
  [bundle](../project.md#term:bundle) without [concept documents](../project.md#term:concept%20document).
- **bundle**: the directory of OKF documents that holds one product's specification; `docs/` by default.
- **concept document**: a `.md` file of a [bundle](#term:bundle) other than `index.md` and `log.md`.[^okf]
- **item**: a rule, decision or requirement of a [concept document](#term:concept%20document); it has an ID.
- **agent**: an AI coding agent that writes, reviews or builds from a [bundle](#term:bundle).
- **dependency**: a [concept document](../project.md#term:concept%20document) of the [bundle](../project.md#term:bundle)
  that another one links to; a link to itself, to `index.md` or `log.md`, to an image or out of the bundle is
  none.[^trust]
- **closure**: every [concept document](../project.md#term:concept%20document) reachable from a document through
  [dependencies](#term:dependency), at any depth, itself excluded.[^trust]
- **record**: the file `.emberdeck/record/<document path>.json` of the [bundle](../project.md#term:bundle) that holds
  one confirmation.[^trust]
- **confirmed**: a document whose [record](#term:record) applies to its current content and whose `status` and
  `verified` agree with that record.[^trust]
- **buildable**: a [confirmed](#term:confirmed) document an [agent](../project.md#term:agent) may work from: its
  [bundle](../project.md#term:bundle) has no [finding](../validation/validation.md#term:finding) other than record,
  metadata and code findings, every other document it or any term definition of the bundle links to is buildable, and
  every document holding a term definition has a [record](#term:record) that saw the current term definitions.[^trust]
- **token**: the value `emberdeck status` gives for a document and `emberdeck confirm` requires, naming exactly the
  content a review covers.[^trust]
- **kept document**: a [concept document](../project.md#term:concept%20document) that meets the first two conditions of
  [OKF conformance](validation.md#88c25be8-9602-4946-ab53-39b564620afb) as the product reads them: a frontmatter that
  [Report a missing or unparsable frontmatter](okf-conformance.md#d616d956-8b61-4857-9954-1389d9fa3f71) does not report,
  with a non-empty `type`. The format checks read every kept document, whatever other OKF
  [findings](validation.md#term:finding) it has, and no value of its frontmatter that has an OKF finding other than a
  [stricter reading](validation.md#term:stricter%20reading); a check that cannot be decided without such a value is not
  made ([Only decidable checks](validation.md#6e60ffba-3f99-440d-8242-4ea92e53d377)). A concept document that is not
  kept is left to its OKF findings, which already fail the check.[^tests]
- **format document**: a [kept document](#term:kept%20document) whose `type` is `Project`, `Domain` or `Feature`, the
  types the format places in a [bundle](../project.md#term:bundle);[^norm] a Project, Domain or Feature document is a
  format document of that type. Only format documents hold sections, [items](../project.md#term:item), use cases and
  terms in the format's sense.
- **item text**: an [item](../project.md#term:item)'s or a use case's `##` heading and what follows it up to the next
  heading of level 1 or 2, as the phase 3 plan bounds an item;[^phase3] the item's fields, each a bullet
  `- <Name>: <text>` not nested in another list item, as the format's item template writes them,[^norm] and the use
  case's actor, steps and extensions are read there; a numbered list holds no field.
- **reference**: a link whose destination, resolved from its document, is a path in the
  [bundle](../project.md#term:bundle) with a fragment that is a UUID as RFC 9562 writes one, groups of 8, 4, 4, 4 and 12
  hexadecimal digits joined by hyphens, of any version and in any case.[^rfc9562] It names the
  [item](../project.md#term:item) of the document at that path whose ID is the fragment, and none when two items there
  have it.
- **term link**: a link whose destination, resolved from its document, is its own document or a path in the
  [bundle](../project.md#term:bundle), with a fragment `term:<key>`. It names the term that the document at that path
  defines whose label, in lower case and with each run of white space read as one space, is `<key>` once
  percent-decoded, and none when that document defines no such term.[^norm]
- **log entry**: a list item at the top level of a list under a `YYYY-MM-DD` date heading ([Report malformed log
  files](#ca20ed71-736b-4bc9-9403-4097c42b9ee5)) of a `log.md` that has no OKF [finding](validation.md#term:finding)
  other than a [stricter reading](validation.md#term:stricter%20reading). The entries of any other `log.md` are not
  read; its OKF findings already fail the check.
- **finding**: one violation that `emberdeck check` reports, with the file, the line, the check and a message; the [open
  reviews](../delivery/delivery.md#term:open%20reviews) that `emberdeck check --strict` reports besides are not
  findings.
- **decidable check**: a check whose result follows from the [bundle](../project.md#term:bundle)'s text alone, without
  judgement.
- **stricter reading**: a check of something the OKF v0.2 text does not state, or that emberdeck reads more strictly
  than the text does.

## Item 1

## Create files with the user's permissions

- ID: 1cffc6ad-0e87-4ffe-8489-eef4febb1a89
- Statement: The product MUST give a file that `install` creates the permissions the user's new files get.
- Rationale: An atomic write ([Check every target before writing](#dae96543-45a9-42bf-91ba-faea62812b41)) goes through a
  temporary file, whose permissions are private to the user; a [skill](delivery.md#term:skill) or setting created with
  them would differ from every other file of the repository. Permissions of the product's own choosing could instead let
  anyone modify an [installed](delivery.md#term:installed) file: CWE-276, incorrect default permissions.[^cwe276]


## Item 2

## Fail on an unreadable scan

- ID: dd46ac72-361a-4b1a-b5e0-959af7039cec
- Statement: The product MUST exit 2, with a reason on standard error naming the path at fault, its bytes that are not
  UTF-8 escaped so that it reads as no other path, when a file or directory of the scan cannot be read, a `.gitignore`
  file that cannot be read whole included, when a path it scans or lists as left out, or the path of a [code
  record](code-linkage.md#term:code%20record), is not UTF-8, or when `.emberdeck` is not a directory or
  `.emberdeck/config.json` is not a regular file, a symbolic link being neither.
- Rationale: A partial scan must not look like a complete one.[^phase3] Output names a path in a JSON string, exchanged
  as UTF-8,[^rfc8259] and a code record left out would drop the [code links](code-linkage.md#term:code%20link) it holds
  without a review ([Removed code links are held](code-linkage.md#714ee319-1761-4a9d-ad71-9d44c20c0851)). The reason
  names what fails, a path that is not UTF-8 escaped as [Paths that are not
  UTF-8](../validation/validation.md#87496f59-108b-461f-9010-aca5a5ca9ad9) names it (owner, 2026-11-28).[^tests]


## Item 3

## Refuse a stale code review

- ID: 23831160-ef49-43d1-9129-e6d0a4e33236
- Statement: The product MUST refuse `emberdeck confirm <path>` for a file and exit 1, with a reason on standard error
  naming the refused actor, the documents that are not [buildable](../trust/trust.md#term:buildable) or else the file,
  when the token differs, when the file has a `code-token`, `code-id` or `code-kind`
  finding, when a requirement it declares sits in a document that is not
  buildable, or when the actor is not one `confirm` accepts for a document.
- Rationale: Carries out [Code is reviewed against buildable
  documents](code-linkage.md#22568818-d3f8-46e3-9fc5-57fe87e3e47f). The reason names what it refuses (owner,
  2026-11-28).[^tests]


