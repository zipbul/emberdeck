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
  at: 2026-12-22T10:42:22Z
---

# Purpose

A new user of emberdeck learns nothing of how to start a [bundle](../project.md#term:bundle), and an
[agent](../project.md#term:agent) that writes one copies templates and makes every ID by hand. `emberdeck new` creates
the documents at the paths the format names, adds the skeletons of their [items](../project.md#term:item) and issues the
IDs; agents fill the content.[^usability]

Not in scope: what a filled document holds ([Document format v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea));
the refusal to confirm a document that still holds a placeholder ([Confirmation](../trust/confirmation.md)).

# Decisions

## Start a bundle only with the Project document

- ID: 2f72121e-ab85-4233-95ae-355c3ec87f13
- Statement: `emberdeck new domain` and `emberdeck new feature` write only into a [bundle](../project.md#term:bundle)
  whose root holds `project.md`, `index.md` and `log.md`, and create none of these files; `emberdeck new project` starts
  a bundle.
- Rationale: Tools that work inside a project refuse to run outside one, as `cargo add`, `uv add`, `git commit` and
  `ng generate` do, so a command run in the wrong place or with a wrong `--bundle` starts no stray bundle (owner,
  2026-12-22).[^usability]
- Alternatives: Write the missing `index.md` and `log.md` and go on, as `npm install` writes a missing `package.json`:
  the bundle would still lack `project.md`, a [finding](../validation/validation.md#term:finding) ([Report missing
  bundle files](../validation/format-checks.md#c8657507-9bb6-4adf-9185-2d5099774871)), and a wrong `--bundle` would
  start a bundle where none was meant.[^usability]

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

- 1a. The document exists: the product refuses and writes nothing ([Create only what does not
  exist](#5d8c8eae-3940-416e-a4db-0da1b763d36f)); resume at 2.
- 1b. The parent domain has no document: the product refuses and writes nothing ([Refuse a document without its
  parent](#90d66f08-e32f-4a71-8831-b3a88e153277)); the agent creates that document first; resume at 1.
- 1c. In this step or the next, an argument leads outside the bundle or names no document the command can write: the
  product refuses and writes nothing ([Refuse a path it cannot use](#12607c97-7a91-44ad-a53f-fa45ecf35511)); the agent
  corrects the command; resume at the same step.
- 1d. In this step or the next, a file cannot be read or written: the product leaves the bundle as it was ([Write
  nothing when a step fails](#ed5eed5e-b37b-44c3-8eb5-2e587ea97f7f)); the agent tells the person; the use case ends.
- 1e. `new domain` or `new feature` runs in a bundle whose root lacks `project.md`, `index.md` or `log.md`: the
  product refuses and writes nothing ([Refuse a bundle without its three
  files](#54e2491d-9a06-4a94-95c7-48b68357359e)); the agent runs `emberdeck new project` when `project.md` is missing
  and otherwise writes the missing file; resume at 1.

# Requirements

## Create the Project document

- ID: 89d22e48-e132-4232-8018-5606362d4ee2
- Statement: The product MUST, on `emberdeck new project`, write the [bundle](../project.md#term:bundle)'s `project.md`,
  the skeleton of a [Project document](../validation/format-checks.md#term:format%20document), holding no item, with
  `status: draft`, and its `index.md` and `log.md` where they do not exist, making the bundle's directory when it does
  not exist, a command that [Create only what does not exist](#5d8c8eae-3940-416e-a4db-0da1b763d36f) refuses excepted.
- Rationale: Carries out [Four delivery commands](delivery.md#cf4f3e7c-e0a4-4397-8299-b0996896fa0b) and [Agents write
  the fields](../trust/trust.md#36f451e2-6179-45d6-98f4-f5d63be6e29c). These are the files every bundle holds ([Report
  missing bundle files](../validation/format-checks.md#c8657507-9bb6-4adf-9185-2d5099774871)).[^usability]

## Create a Domain document

- ID: a87f039f-7828-4168-afc0-51b161cd89db
- Statement: The product MUST, on `emberdeck new domain <path>`, `<path>` being the domain's directory relative to the
  [bundle](../project.md#term:bundle), write the skeleton of a [Domain
  document](../validation/format-checks.md#term:format%20document), holding no item, with `status: draft` to
  `<path>/<name>.md`, `<name>` being the last segment of `<path>`, a command that [Create only what does not
  exist](#5d8c8eae-3940-416e-a4db-0da1b763d36f), [Refuse a document without its
  parent](#90d66f08-e32f-4a71-8831-b3a88e153277), [Refuse a bundle without its three
  files](#54e2491d-9a06-4a94-95c7-48b68357359e) or [Refuse a path it cannot use](#12607c97-7a91-44ad-a53f-fa45ecf35511)
  refuses excepted.
- Rationale: Carries out [Four delivery commands](delivery.md#cf4f3e7c-e0a4-4397-8299-b0996896fa0b) and [Agents write
  the fields](../trust/trust.md#36f451e2-6179-45d6-98f4-f5d63be6e29c). The path is the one [Document format
  v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea) names, a subdomain under its parent domain.[^usability]

## Create a Feature document

- ID: 5af0d1b7-a88b-44c7-9eed-08109d37a85d
- Statement: The product MUST, on `emberdeck new feature <domain> <name>`, `<domain>` being the domain's directory
  relative to the [bundle](../project.md#term:bundle), write the skeleton of a [Feature
  document](../validation/format-checks.md#term:format%20document), holding no item, with `status: draft` to
  `<domain>/<name>.md`, a command that [Create only what does not exist](#5d8c8eae-3940-416e-a4db-0da1b763d36f), [Refuse
  a document without its parent](#90d66f08-e32f-4a71-8831-b3a88e153277), [Refuse a bundle without its three
  files](#54e2491d-9a06-4a94-95c7-48b68357359e) or [Refuse a path it cannot use](#12607c97-7a91-44ad-a53f-fa45ecf35511)
  refuses excepted.
- Rationale: Carries out [Four delivery commands](delivery.md#cf4f3e7c-e0a4-4397-8299-b0996896fa0b) and [Agents write
  the fields](../trust/trust.md#36f451e2-6179-45d6-98f4-f5d63be6e29c). The path is the one [Document format
  v17](../project.md#d90b643f-c086-41c8-9b40-24d15228edea) names.[^usability]

## Add an item skeleton

- ID: 6885623e-6dbb-4f3a-a6d2-bcecbbde207d
- Statement: The product MUST, on `emberdeck new <kind> <document>`, `<kind>` being `rule`, `decision` or `requirement`
  and `<document>` the path of a [Project, Domain or Feature
  document](../validation/format-checks.md#term:format%20document) of the [bundle](../project.md#term:bundle), written
  as `emberdeck status` takes it ([Name documents and files by
  path](../trust/confirmation.md#bf70ea66-5ce2-43f0-826c-aadc52212bf2)), add to the document's section of that kind,
  which it adds where there is none, the skeleton of an [item](../project.md#term:item) with a new lowercase UUIDv4 as
  its ID, an argument that [Refuse a path it cannot use](#12607c97-7a91-44ad-a53f-fa45ecf35511) refuses excepted.
- Rationale: Carries out [Four delivery commands](delivery.md#cf4f3e7c-e0a4-4397-8299-b0996896fa0b) and [Agents write
  the fields](../trust/trust.md#36f451e2-6179-45d6-98f4-f5d63be6e29c): the tool issues the ID, so
  [agents](../project.md#term:agent) make none, and `emberdeck check` still catches a malformed one ([Report malformed
  or repeated IDs](../validation/format-checks.md#79bf5dce-4a62-4c99-ad14-41e41c48f620)).[^usability]

## Write skeletons the check accepts

- ID: 60cb74c7-d51c-4112-ad69-b8eb3ce24a13
- Statement: The product MUST write every text of a skeleton that an [agent](../project.md#term:agent) fills as a
  placeholder ([One form for a placeholder](../project.md#7e2398f0-1c9b-4721-9418-5642b24c2d71)), so that neither the
  skeleton nor its `index.md` and `log.md` entries give a [finding](../validation/validation.md#term:finding) of
  `emberdeck check`, those of a [confirmed](../trust/trust.md#term:confirmed) document whose
  [record](../trust/trust.md#term:record) an added [item](../project.md#term:item) no longer lets apply, by changing its
  content or by flagging it, excepted ([Apply a record to unchanged
  content](../trust/trust-conditions.md#4313997c-c4e7-442d-8b83-5029bf0ed54c), [Match status to the
  record](../trust/trust-conditions.md#703bf2a0-3e57-48e1-b229-cfadeb22cd12), [Match verified to the
  record](../trust/trust-conditions.md#cf4dcd10-4f34-4643-ae06-d306617cb46f)).
- Rationale: Carries out [Placeholders are refused, not reported as
  findings](../trust/confirmation.md#3e901404-8bb0-4c21-826d-eb5c7aead32b).[^usability]

## Create only what does not exist

- ID: 5d8c8eae-3940-416e-a4db-0da1b763d36f
- Statement: The product MUST refuse `emberdeck new project`, `emberdeck new domain` and `emberdeck new feature`,
  writing nothing, with exit 1 and a reason on standard error naming the document, when the document to create exists,
  an argument that [Refuse a path it cannot use](#12607c97-7a91-44ad-a53f-fa45ecf35511) refuses excepted.
- Rationale: Carries out [Agents write the fields](../trust/trust.md#36f451e2-6179-45d6-98f4-f5d63be6e29c): no document
  an [agent](../project.md#term:agent) wrote is overwritten.[^usability]

## Refuse a document without its parent

- ID: 90d66f08-e32f-4a71-8831-b3a88e153277
- Statement: The product MUST refuse `emberdeck new domain` for a subdomain and `emberdeck new feature`, writing
  nothing, with exit 1 and a reason on standard error naming each missing document, when a directory on the path from
  the [bundle](../project.md#term:bundle)'s root to `<domain>`, `<domain>` included, or to `<path>` without its last
  segment, has no [Domain document](../validation/format-checks.md#term:format%20document), an argument that [Refuse a
  path it cannot use](#12607c97-7a91-44ad-a53f-fa45ecf35511) refuses excepted.
- Rationale: A domain directory without its document is a [finding](../validation/validation.md#term:finding) ([Report
  domain directories without their
  document](../validation/format-checks.md#fdaa13fc-d4bd-49a1-9c00-ec4c5de9e874)).[^usability]

## Refuse a bundle without its three files

- ID: 54e2491d-9a06-4a94-95c7-48b68357359e
- Statement: The product MUST refuse `emberdeck new domain` and `emberdeck new feature`, writing nothing, with exit 1
  and a reason on standard error naming each of `project.md`, `index.md` and `log.md` that the
  [bundle](../project.md#term:bundle)'s root does not hold and, when `project.md` is one, the command
  `emberdeck new project --bundle <bundle>`, with the bundle path as the command took it ([What a message names is a
  promise](../project.md#487e2a12-ddb9-43d4-88ed-cd47ec18b0ca)), when the root does not hold one of them, an argument
  that [Refuse a path it cannot use](#12607c97-7a91-44ad-a53f-fa45ecf35511) refuses excepted.
- Rationale: Carries out [Start a bundle only with the Project
  document](#2f72121e-ab85-4233-95ae-355c3ec87f13) and [Exit status of every
  command](../project.md#2af915b3-42b2-40eb-a817-732eec4096aa): a rule refuses a request whose command line and paths
  the command can use.

## Add only the new entry

- ID: bc52e2cb-fb8b-40c9-b012-8b025f3b6897
- Statement: The product MUST add, for each document `emberdeck new` creates, an entry that links it to the
  [bundle](../project.md#term:bundle)'s `index.md` and an entry for its creation to `log.md`, and keep every other byte
  of a file it changes: `index.md`, `log.md` or the document an [item](../project.md#term:item) goes into, what another
  `emberdeck new` wrote meanwhile included, for which it works under the bundle's `.emberdeck/lock`.
- Rationale: Carries out [Agents write the fields](../trust/trust.md#36f451e2-6179-45d6-98f4-f5d63be6e29c): what
  [agents](../project.md#term:agent) wrote stays theirs, also where several write documents at the same time. The lock
  is that of [Record a code review](../code-linkage/code-review.md#bf185aa7-23ee-4ff3-9144-453d50c2e51b).[^usability]

## Write nothing when a step fails

- ID: ed5eed5e-b37b-44c3-8eb5-2e587ea97f7f
- Statement: The product MUST write each file of `emberdeck new` whole and atomically and, when any step fails, printing
  the result included, leave the [bundle](../project.md#term:bundle) as it was, `.emberdeck/lock` ([Add only the new
  entry](#bc52e2cb-fb8b-40c9-b012-8b025f3b6897)) excepted.
- Rationale: A command that failed can then be run again as it was given.[^usability] Its exit status is that of [Exit
  status of every command](../project.md#2af915b3-42b2-40eb-a817-732eec4096aa).

## Print what was created

- ID: 0bcf4221-3d87-4608-a171-3da6867ee749
- Statement: The product MUST print, when `emberdeck new` succeeds, one JSON line on standard output with `paths`, the
  path of each `.md` file it created or changed, as `emberdeck status` prints a document's ([Report each document's
  state](../trust/confirmation.md#a2cfcf1b-448b-4fcd-950f-f66615c9ae0b)), and `ids`, each ID it issued, empty when none.
- Rationale: An [agent](../project.md#term:agent) reads from the line which files to fill and the IDs to
  [reference](../validation/format-checks.md#term:reference).[^usability]

## Refuse a path it cannot use

- ID: 12607c97-7a91-44ad-a53f-fa45ecf35511
- Statement: The product MUST refuse `emberdeck new`, writing nothing, with exit 2 and a reason on standard error naming
  the argument, when a `<path>`, `<domain>`, `<name>` or `<document>` leads outside the
  [bundle](../project.md#term:bundle), `<path>` or `<domain>` names the bundle's root ([Report format documents out of
  place](../validation/format-checks.md#022bcb05-7c58-4c40-972d-b1421a22cffc)), its `.emberdeck` directory or a path
  under it ([Read the bundle](../validation/validation.md#69b0a9d7-d12e-4f53-8d68-6530f5a12945)), `<name>` is not one
  path segment or is the last segment of `<domain>` ([Report format documents out of
  place](../validation/format-checks.md#022bcb05-7c58-4c40-972d-b1421a22cffc)), the document to create would be an
  `index.md` or `log.md` ([Reserved filenames](../validation/okf-conformance.md#fdc80f0b-b210-4b5c-8386-3bd34847a7dd)),
  or `<document>` is no [Project, Domain or Feature document](../validation/format-checks.md#term:format%20document) of
  the bundle.
- Rationale: Carries out [Exit status of every command](../project.md#2af915b3-42b2-40eb-a817-732eec4096aa): the command
  cannot use such an argument. It writes the documents of its bundle only.[^usability]

[^usability]: Usability for a first user, agy support and uniform commands, the discussion of 2026-12-16 https://github.com/zipbul/emberdeck/blob/main/research/2026-12-16-usability/record.md
