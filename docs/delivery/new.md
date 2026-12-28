---
type: Feature
title: Create documents
description: Creating the documents of a bundle and the skeletons of their items, each with a new ID, with `emberdeck new`.
sources:
  - id: usability
    resource: https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
    title: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16
verified:
  by: claude-code/claude-opus-5-6
  at: 2026-12-28T15:33:38Z
---

# Purpose

An [agent](../project.md#term:agent) that starts a [bundle](../project.md#term:bundle) or adds to one should neither
copy templates nor make an ID by hand. `emberdeck new` creates the documents at the paths the format names, adds the
skeletons of their [items](../project.md#term:item) and issues the IDs; agents fill the content.[^usability]

Not in scope: what a filled document holds ([Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea)); the
refusal to confirm a document that still holds a placeholder ([Confirmation](../trust/confirmation.md)).

# Decisions

## Start a bundle only with the Project document

- ID: 2f72121e-ab85-4233-95ae-355c3ec87f13
- Statement: `emberdeck new domain` and `emberdeck new feature` write only into a [bundle](../project.md#term:bundle)
  whose root holds `project.md`, `index.md` and `log.md`, and create none of these files; `emberdeck new project` starts
  a bundle.
- Rationale: A command run in the wrong place or with a wrong `--bundle` then starts no stray bundle.[^usability]
- Alternatives: Write the missing `index.md` and `log.md` and go on: the bundle would still lack `project.md`, which
  [Report missing bundle files](../validation/format-checks.md#c8657507-9bb6-4adf-9185-2d5099774871)
  reports.[^usability]

# Use cases

## Create a document

- Actor: an agent

1. The agent runs `emberdeck new project`, `emberdeck new domain <path>` or `emberdeck new feature <domain> <name>`,
   with `--bundle <bundle>`; the product writes the document as a draft, adds its entries to `index.md` and `log.md` and
   prints what it created ([Create the Project document](#89d22e48-e132-4232-8018-5606362d4ee2), [Create a Domain
   document](#a87f039f-7828-4168-afc0-51b161cd89db), [Create a Feature document](#5af0d1b7-a88b-44c7-9eed-08109d37a85d),
   [Write skeletons the check accepts](#60cb74c7-d51c-4112-ad69-b8eb3ce24a13), [Add only the new
   entry](#bc52e2cb-fb8b-40c9-b012-8b025f3b6897), [Print what was created](#0bcf4221-3d87-4608-a171-3da6867ee749)).
   - Example: `emberdeck new feature billing refund --bundle docs` writes `docs/billing/refund.md` and prints
     `{"paths":["docs/billing/refund.md","docs/index.md","docs/log.md"],"ids":[]}`.
2. The agent runs `emberdeck new <kind> <document> --bundle <bundle>` for each rule, decision and requirement; the
   product adds a skeleton with a new ID to the document and prints the ID ([Add an item
   skeleton](#6885623e-6dbb-4f3a-a6d2-bcecbbde207d), [Write skeletons the check
   accepts](#60cb74c7-d51c-4112-ad69-b8eb3ce24a13), [Add only the new entry](#bc52e2cb-fb8b-40c9-b012-8b025f3b6897),
   [Print what was created](#0bcf4221-3d87-4608-a171-3da6867ee749)).
   - Example: `emberdeck new requirement docs/billing/refund.md --bundle docs` adds a requirement to
     `docs/billing/refund.md`.
3. The agent fills every placeholder.

Extensions:

- 1a. The document exists: the product refuses ([Create only what does not
  exist](#5d8c8eae-3940-416e-a4db-0da1b763d36f)); resume at 2.
- 1b. The parent domain has no document: the product refuses ([Refuse a document without its
  parent](#90d66f08-e32f-4a71-8831-b3a88e153277)); the agent creates that document first; resume at 1.
- 1c. In this step or the next, an argument names no place or no document the command can write: the product refuses
  ([Refuse a path it cannot use](#12607c97-7a91-44ad-a53f-fa45ecf35511)); the agent corrects the command; resume at the
  same step.
- 1d. In this step or the next, a file cannot be read or written: the product leaves the bundle as it was ([Write
  nothing when a step fails](#ed5eed5e-b37b-44c3-8eb5-2e587ea97f7f)); the agent tells the person; the use case ends.
- 1e. `new domain` or `new feature` runs in a bundle whose root lacks `project.md`, `index.md` or `log.md`: the product
  refuses ([Refuse a bundle without its three files](#54e2491d-9a06-4a94-95c7-48b68357359e)); the agent runs
  `emberdeck new project` when `project.md` is missing and otherwise writes the missing file; resume at 1.
- 1f. In this step or the next, what the product adds to a file would stand in a code or HTML block left open there: the
  product refuses ([Refuse to add inside an open block](#138ea4c0-8b7a-42d3-839b-b6e7f6437481)); the agent closes the
  block; resume at the same step.

# Requirements

## Create the Project document

- ID: 89d22e48-e132-4232-8018-5606362d4ee2
- Statement: The product MUST, on `emberdeck new project`, write the [bundle](../project.md#term:bundle)'s `project.md`,
  the skeleton of a [Project document](../validation/validation.md#term:format%20document), holding the declaration of
  BCP 14 ([Report misplaced BCP 14 keywords](../validation/format-checks.md#ff184bab-dac8-498d-a3ef-ffbcacd1704b)) and
  no [item](../project.md#term:item), with `status: draft`, and its `index.md` and `log.md` where they do not exist, a
  new `log.md` opening with the heading `Bundle log`, making the bundle's directory and each directory above it that does
  not exist.
- Rationale: Carries out [Start a bundle only with the Project document](#2f72121e-ab85-4233-95ae-355c3ec87f13) and
  [Agents write the fields](../trust/trust.md#36f451e2-6179-45d6-98f4-f5d63be6e29c). These are the files every bundle
  holds ([Report missing bundle
  files](../validation/format-checks.md#c8657507-9bb6-4adf-9185-2d5099774871)), and the heading is that of the template
  of `log.md`.[^usability]

## Create a Domain document

- ID: a87f039f-7828-4168-afc0-51b161cd89db
- Statement: The product MUST, on `emberdeck new domain <path>`, `<path>` being the domain's directory relative to the
  [bundle](../project.md#term:bundle), write the skeleton of a [Domain
  document](../validation/validation.md#term:format%20document), holding no [item](../project.md#term:item), with
  `status: draft` to `<path>/<name>.md`, `<name>` being the last segment of `<path>`.
- Rationale: Carries out [Agents write the fields](../trust/trust.md#36f451e2-6179-45d6-98f4-f5d63be6e29c). The path is
  the one [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea) names, a subdomain under its parent
  domain.[^usability]

## Create a Feature document

- ID: 5af0d1b7-a88b-44c7-9eed-08109d37a85d
- Statement: The product MUST, on `emberdeck new feature <domain> <name>`, `<domain>` being the domain's directory
  relative to the [bundle](../project.md#term:bundle), write the skeleton of a [Feature
  document](../validation/validation.md#term:format%20document), holding no [item](../project.md#term:item), with
  `status: draft` to `<domain>/<name>.md`.
- Rationale: Carries out [Agents write the fields](../trust/trust.md#36f451e2-6179-45d6-98f4-f5d63be6e29c). The path is
  the one [Document format](../project.md#d90b643f-c086-41c8-9b40-24d15228edea) names.[^usability]

## Add an item skeleton

- ID: 6885623e-6dbb-4f3a-a6d2-bcecbbde207d
- Statement: The product MUST, on `emberdeck new <kind> <document>`, add at the end of the document's section of that
  kind, which it adds where there is none, but before footnote definitions that stand there, the skeleton of an
  [item](../project.md#term:item) with a new lowercase UUIDv4 as its ID, `<kind>` being `rule` or `decision` for a
  [Project, Domain or Feature document](../validation/validation.md#term:format%20document) of the
  [bundle](../project.md#term:bundle), or `requirement` for a Feature document, and `<document>` its path as
  `emberdeck status` takes it ([Name documents and files by
  path](../trust/confirmation.md#bf70ea66-5ce2-43f0-826c-aadc52212bf2)).
- Rationale: Carries out [Four delivery commands](command-line.md#cf4f3e7c-e0a4-4397-8299-b0996896fa0b): the tool issues
  the ID, so [agents](../project.md#term:agent) make none.[^usability] What it does for a requirement in a Project or a
  Domain document is left out here: it is an Open issue of [Format checks](../validation/format-checks.md).

## Write skeletons the check accepts

- ID: 60cb74c7-d51c-4112-ad69-b8eb3ce24a13
- Statement: The product MUST write as a placeholder ([One form for a
  placeholder](delivery.md#7e2398f0-1c9b-4721-9418-5642b24c2d71)) every text that an [agent](../project.md#term:agent)
  fills: a document's title, description and Purpose, an [item](../project.md#term:item)'s title and each field its kind
  requires but `ID`, and in `index.md` the title and the description of the document's entry and the heading of a group
  the product starts, so that neither the skeleton nor its entries in `index.md` and `log.md` give an OKF or a format
  [finding](../validation/validation.md#term:finding).
- Rationale: Carries out [Placeholders are refused, not reported as
  findings](../trust/trust.md#3e901404-8bb0-4c21-826d-eb5c7aead32b).[^usability]

## Create only what does not exist

- ID: 5d8c8eae-3940-416e-a4db-0da1b763d36f
- Statement: The product MUST refuse `emberdeck new project`, `emberdeck new domain` and `emberdeck new feature`,
  writing nothing, with exit 1 and a reason on standard error naming the document, when the document to create, or a
  symbolic link in its place, exists.
- Rationale: Carries out [Agents write the fields](../trust/trust.md#36f451e2-6179-45d6-98f4-f5d63be6e29c), since no
  document an [agent](../project.md#term:agent) wrote is overwritten, and [Exit status of every
  command](command-line.md#2af915b3-42b2-40eb-a817-732eec4096aa).[^usability]

## Refuse a document without its parent

- ID: 90d66f08-e32f-4a71-8831-b3a88e153277
- Statement: The product MUST refuse `emberdeck new feature` and, for a subdomain, `emberdeck new domain`, writing
  nothing, with exit 1 and a reason on standard error naming each missing document, when `<domain>`, or a directory of
  the [bundle](../project.md#term:bundle) above `<domain>` or `<path>`, has no [Domain
  document](../validation/validation.md#term:format%20document).
- Rationale: Carries out [Exit status of every command](command-line.md#2af915b3-42b2-40eb-a817-732eec4096aa). A
  document there would give the [finding](../validation/validation.md#term:finding) of [Report domain directories
  without their document](../validation/format-checks.md#fdaa13fc-d4bd-49a1-9c00-ec4c5de9e874).[^usability]

## Refuse a bundle without its three files

- ID: 54e2491d-9a06-4a94-95c7-48b68357359e
- Statement: The product MUST refuse `emberdeck new domain` and `emberdeck new feature`, writing nothing, with exit 1,
  when the [bundle](../project.md#term:bundle)'s root does not hold `project.md`, `index.md` or `log.md`, with a reason
  on standard error naming each missing file and, when `project.md` is one, the command
  `emberdeck new project --bundle <bundle>`, with the bundle path as the command took it.
- Rationale: Carries out [Start a bundle only with the Project document](#2f72121e-ab85-4233-95ae-355c3ec87f13), [Exit
  status of every command](command-line.md#2af915b3-42b2-40eb-a817-732eec4096aa) and [What a message names is a
  promise](command-line.md#487e2a12-ddb9-43d4-88ed-cd47ec18b0ca).

## Add only the new entry

- ID: bc52e2cb-fb8b-40c9-b012-8b025f3b6897
- Statement: The product MUST add an entry that links each document `emberdeck new` creates to the
  [bundle](../project.md#term:bundle)'s `index.md` and an entry for its creation to `log.md`, under the heading of the
  day in UTC, which it starts where there is none, and keep every other byte of a file it changes, also what another
  `emberdeck new` writes at the same time.
- Rationale: Carries out [Agents write the fields](../trust/trust.md#36f451e2-6179-45d6-98f4-f5d63be6e29c): what
  [agents](../project.md#term:agent) wrote stays theirs, also where several write documents at once.[^usability]

## Write nothing when a step fails

- ID: ed5eed5e-b37b-44c3-8eb5-2e587ea97f7f
- Statement: The product MUST, when `emberdeck new` fails at any step, printing its result included, leave the
  [bundle](../project.md#term:bundle) as it was but for the file `.emberdeck/lock`, and replace each file it changes
  whole, so that no reader meets half a file.
- Rationale: A command that failed can then be run again as it was given.[^usability] It holds under each candidate of
  the Open issue of [Code review](../code-linkage/code-review.md) that names it.

## Print what was created

- ID: 0bcf4221-3d87-4608-a171-3da6867ee749
- Statement: The product MUST print, when `emberdeck new` succeeds, one JSON line on standard output with `paths`, the
  path of each `.md` file it created or changed, as `emberdeck status` prints a document's ([Report each document's
  state](../trust/confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)), and `ids`, each ID it issued, empty when none.
- Rationale: An [agent](../project.md#term:agent) reads from the line which files to fill and the IDs to
  [reference](../validation/validation.md#term:reference).[^usability]

## Refuse a path it cannot use

- ID: 12607c97-7a91-44ad-a53f-fa45ecf35511
- Statement: The product MUST refuse `emberdeck new`, writing nothing, with exit 2 and a reason on standard error naming
  the argument, when `<path>` or `<domain>` leads outside the [bundle](../project.md#term:bundle) or through a symbolic
  link, or names the bundle's root, its `.emberdeck` directory or a path under it, when `<name>` is not one path segment
  or is the last segment of `<domain>`, when the document to create would be an `index.md` or a `log.md`, or when
  `<document>` is no [Project, Domain or Feature document](../validation/validation.md#term:format%20document) of the
  bundle.
- Rationale: Carries out [Exit status of every command](command-line.md#2af915b3-42b2-40eb-a817-732eec4096aa): a
  document there would be outside the bundle or none of its documents ([Read the
  bundle](../validation/check.md#69b0a9d7-d12e-4f53-8d68-6530f5a12945), [Symbolic links are reported, not
  followed](../validation/validation.md#478b9bd1-dcfb-4e90-8221-570a4704c607), [Reserved
  filenames](../validation/validation.md#fdc80f0b-b210-4b5c-8386-3bd34847a7dd)) or out of its place ([Report format
  documents out of place](../validation/format-checks.md#022bcb05-7c58-4c40-972d-b1421a22cffc)).[^usability]

## Refuse to add inside an open block

- ID: 138ea4c0-8b7a-42d3-839b-b6e7f6437481
- Statement: The product MUST refuse `emberdeck new`, writing nothing, with exit 1 and a reason on standard error naming
  the file, when what it adds to the document, the `index.md` or the `log.md` would stand in a code or HTML block left
  open there.
- Rationale: Carries out [Exit status of every command](command-line.md#2af915b3-42b2-40eb-a817-732eec4096aa). What is
  added would become part of the block, and the command report an [item](../project.md#term:item) or an entry that
  nobody reads as one.

[^usability]: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
