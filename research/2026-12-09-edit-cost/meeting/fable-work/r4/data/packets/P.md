# Pair packet (rule 8a)

You are one of several independent judges. Your whole input is this packet; use nothing else (no files, no tools, no knowledge of how the product is built).

Rule 8a of the specification's format: "When one requirement makes an exception to another, the general requirement's Statement excludes the exception's case and references the requirement that covers it; no two Statements may oblige contradicting outcomes for the same case."

Each pair below gives two requirements, and the definitions of the terms they link. For each pair, judge from the two Statements alone (a Rationale explains; it does not oblige):
1. Is there a concrete case, one invocation in one state, to which both Statements apply?
2. If so, do they oblige different observable outcomes for it, such as different exit statuses?
3. If so, does either Statement exclude the other's case and reference the other requirement?
Do not assume an order of checks, or a precedence, that neither Statement states.

Verdict, one of: no-common-case; same-outcome; excluded (a common case with different outcomes, and one Statement excludes it by reference to the other); fault (a common case with different outcomes that neither Statement excludes).

Reply with one JSON array and nothing else: [{"pair":1,"verdict":"no-common-case|same-outcome|excluded|fault","case":"<the common case, or empty>","why":"<one sentence>"}]

## Pair 1

### Requirement 23831160 (code-linkage/code-review.md)

## Refuse a stale code review

- ID: 23831160-ef49-43d1-9129-e6d0a4e33236
- Statement: The product MUST refuse `emberdeck confirm <path>` for a file and exit 1, with a reason on standard error
  naming the refused actor, the documents that are not [buildable](../trust/trust.md#term:buildable) or else the file,
  when the token differs, when the file has a `code-token`, `code-id` or `code-kind`
  [finding](../validation/validation.md#term:finding), when a requirement it declares sits in a document that is not
  buildable, or when the actor is not one `confirm` accepts for a document.
- Rationale: Carries out [Code is reviewed against buildable
  documents](code-linkage.md#22568818-d3f8-46e3-9fc5-57fe87e3e47f). The reason names what it refuses (owner,
  2026-11-28).[^tests]


### Requirement cef27c49 (code-linkage/declarations.md)

## Scan only with a valid configuration

- ID: cef27c49-6f62-4ddc-9ef8-0c6615ee3be9
- Statement: The product MUST NOT scan while `.emberdeck/config.json` is invalid, and MUST then exit 2 on
  `emberdeck confirm <path>` for a file, with a reason on standard error naming the configuration.
- Rationale: Carries out [Scan the bundle's parent](code-linkage.md#c26bf4f0-a60f-4abc-a7b3-22b5e4434641): the scan
  leaves out what the exclusion list names, which an invalid configuration does not give, and a scan without it must not
  look like the intended one. `emberdeck check` reports the configuration ([Report an invalid
  configuration](#702912d0-30a0-4764-bb13-89ce8acd8554)) and `emberdeck status` exits 2 ([Exit by
  buildability](../trust/confirmation.md#09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)).


### Definitions of the terms they link

- **buildable**: a [confirmed](#term:confirmed) document an [agent](../project.md#term:agent) may work from: its
  [bundle](../project.md#term:bundle) has no [finding](../validation/validation.md#term:finding) other than record,
  metadata and code findings, every other document it or any term definition of the bundle links to is buildable, and
  every document holding a term definition has a [record](#term:record) that saw the current term definitions.[^trust]
- **finding**: one violation that `emberdeck check` reports, with the file, the line, the check and a message; the [open
  reviews](../delivery/delivery.md#term:open%20reviews) that `emberdeck check --strict` reports besides are not
  findings.

## Pair 2

### Requirement bf185aa7 (code-linkage/code-review.md)

## Record a code review

- ID: bf185aa7-23ee-4ff3-9144-453d50c2e51b
- Statement: The product MUST, on `emberdeck confirm <path>` unless [Refuse a stale code
  review](#23831160-ef49-43d1-9129-e6d0a4e33236), [Scan only with a valid
  configuration](declarations.md#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9), [Fail on an unreadable
  scan](declarations.md#dd46ac72-361a-4b1a-b5e0-959af7039cec), [Name documents and files by
  path](../trust/confirmation.md#bf70ea66-5ce2-43f0-826c-aadc52212bf2) or [Write records only inside the
  bundle](../trust/confirmation.md#552a6ebb-7d7d-490d-9991-9a43cebb438b) requires it to exit instead, write the file's
  [code record](code-linkage.md#term:code%20record) by atomic replacement with the file's current [code
  links](code-linkage.md#term:code%20link), or, when it has none, the file being gone, out of the scan or declaring
  nothing, remove its code record and each directory under `.emberdeck/code` that this leaves empty, and exit 0, or,
  when the receipt of [Print a receipt for a code review](#d3117938-fab9-47ac-81c7-5674c38e1c6d) cannot be written to
  standard output, exit 2, with a reason on standard error naming standard output, the record staying written or
  removed; of confirmations that overlap, each MUST be checked again as those requirements check it, under the
  [bundle](../project.md#term:bundle)'s `.emberdeck/lock`, against the state the one before it left; when the record
  cannot be written or removed it MUST exit 2, with a reason on standard error naming the first path it cannot make,
  write or remove, and leave the previous record or none.
- Rationale: Carries out [Removed code links are held](code-linkage.md#714ee319-1761-4a9d-ad71-9d44c20c0851): only a
  review clears a removed code link. A record with no code link attests nothing and is the only reason its path stays
  listed; removing it leaves the path as that of any file that declares nothing, so a confirmation that finds the record
  already removed is refused for its path ([Name documents and files by
  path](../trust/confirmation.md#bf70ea66-5ce2-43f0-826c-aadc52212bf2)).[^records] The reason names what fails (owner,
  2026-11-28).[^tests] The receipt is printed after the record is written or removed, so a closed output leaves that
  done, and the exit status says that no receipt was printed, as [Record a
  review](../trust/confirmation.md#7f401cac-4f15-4f26-b92e-f38fc9cebbac) does for a document.


### Requirement cef27c49 (code-linkage/declarations.md)

## Scan only with a valid configuration

- ID: cef27c49-6f62-4ddc-9ef8-0c6615ee3be9
- Statement: The product MUST NOT scan while `.emberdeck/config.json` is invalid, and MUST then exit 2 on
  `emberdeck confirm <path>` for a file, with a reason on standard error naming the configuration.
- Rationale: Carries out [Scan the bundle's parent](code-linkage.md#c26bf4f0-a60f-4abc-a7b3-22b5e4434641): the scan
  leaves out what the exclusion list names, which an invalid configuration does not give, and a scan without it must not
  look like the intended one. `emberdeck check` reports the configuration ([Report an invalid
  configuration](#702912d0-30a0-4764-bb13-89ce8acd8554)) and `emberdeck status` exits 2 ([Exit by
  buildability](../trust/confirmation.md#09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)).


### Definitions of the terms they link

- **code link**: a requirement and a file that declares it.
- **code record**: the file `.emberdeck/code/<path>.json` of the [bundle](../project.md#term:bundle) that holds the last
  review of one file's [code links](#term:code%20link), `<path>` being relative to the scanned directory.[^phase3]
- **bundle**: the directory of OKF documents that holds one product's specification; `docs/` by default.

## Pair 3

### Requirement 105b6ba6 (trust/confirmation.md)

## Refuse a stale or unchecked review

- ID: 105b6ba6-c1a5-4b66-960e-1988006cdc9d
- Statement: The product MUST refuse `emberdeck confirm <doc> --if-match <token>` with `--by <actor>`, or with
  `--by-human <id>` for the actor `human:<id>`, and exit 1, with a reason on standard error naming the refused actor or
  else the document, when the [token](trust.md#term:token) differs from the document's current token, when the
  [bundle](../project.md#term:bundle) has a [finding](../validation/validation.md#term:finding) other than
  [record](trust.md#term:record), metadata and code findings, or when the actor is not an OKF actor that is free of
  white space and control characters and reads back unchanged from `by: <actor>`; a person's actor given in another form
  is refused by [Accept a person's confirmation in one form](#d03ea936-2f66-452d-a5f9-a44313347dc3).
- Rationale: Follows [Actors](../project.md#5bb17ce6-b2a7-473f-8bed-439c3632fd67), carries out [Whole documents and
  their closure](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5), follows [Repairs outside
  B0](trust.md#2f70c965-d8c0-4454-a5b9-bb7cbea58260) and [Code findings outside
  B0](../code-linkage/code-linkage.md#b564d608-93e6-4faf-bb03-99fb3c197f8b). The [agent](../project.md#term:agent)
  writes the actor as a plain YAML value in `verified`, so an actor that does not read back unchanged could never match
  the record.[^trust] Refusals go to standard error,[^output] and a reason names what it refuses (owner,
  2026-11-28).[^tests]


### Requirement 552a6ebb (trust/confirmation.md)

## Write records only inside the bundle

- ID: 552a6ebb-7d7d-490d-9991-9a43cebb438b
- Statement: The product MUST exit 2 on `emberdeck confirm`, for a document and for a file, without writing or removing
  a [record](trust.md#term:record), when `.emberdeck` or a directory of the
  [record](../code-linkage/code-linkage.md#term:code%20record)'s path exists as a symbolic link or as anything but a
  directory, and, for a file, when `.emberdeck/lock` exists as a symbolic link or as anything but a regular file, with a
  reason on standard error naming that path.
- Rationale: A record or the lock written through a symbolic link would land wherever the link points, outside the
  [bundle](../project.md#term:bundle): the weakness CWE-59 names.[^cwe59] The lock is the file that serialises the
  confirmations of a file ([Record a code review](../code-linkage/code-review.md#bf185aa7-23ee-4ff3-9144-453d50c2e51b)),
  and a path that is not a directory holds no record.


### Definitions of the terms they link

- **code record**: the file `.emberdeck/code/<path>.json` of the [bundle](../project.md#term:bundle) that holds the last
  review of one file's [code links](#term:code%20link), `<path>` being relative to the scanned directory.[^phase3]
- **bundle**: the directory of OKF documents that holds one product's specification; `docs/` by default.
- **agent**: an AI coding agent that writes, reviews or builds from a [bundle](#term:bundle).
- **record**: the file `.emberdeck/record/<document path>.json` of the [bundle](../project.md#term:bundle) that holds
  one confirmation.[^trust]
- **token**: the value `emberdeck status` gives for a document and `emberdeck confirm` requires, naming exactly the
  content a review covers.[^trust]
- **finding**: one violation that `emberdeck check` reports, with the file, the line, the check and a message; the [open
  reviews](../delivery/delivery.md#term:open%20reviews) that `emberdeck check --strict` reports besides are not
  findings.

## Pair 4

### Requirement 1cffc6ad (delivery/install.md)

## Create files with the user's permissions

- ID: 1cffc6ad-0e87-4ffe-8489-eef4febb1a89
- Statement: The product MUST give a file that `install` creates the permissions the user's new files get.
- Rationale: An atomic write ([Check every target before writing](#dae96543-45a9-42bf-91ba-faea62812b41)) goes through a
  temporary file, whose permissions are private to the user; a [skill](delivery.md#term:skill) or setting created with
  them would differ from every other file of the repository. Permissions of the product's own choosing could instead let
  anyone modify an [installed](delivery.md#term:installed) file: CWE-276, incorrect default permissions.[^cwe276]


### Requirement cef27c49 (code-linkage/declarations.md)

## Scan only with a valid configuration

- ID: cef27c49-6f62-4ddc-9ef8-0c6615ee3be9
- Statement: The product MUST NOT scan while `.emberdeck/config.json` is invalid, and MUST then exit 2 on
  `emberdeck confirm <path>` for a file, with a reason on standard error naming the configuration.
- Rationale: Carries out [Scan the bundle's parent](code-linkage.md#c26bf4f0-a60f-4abc-a7b3-22b5e4434641): the scan
  leaves out what the exclusion list names, which an invalid configuration does not give, and a scan without it must not
  look like the intended one. `emberdeck check` reports the configuration ([Report an invalid
  configuration](#702912d0-30a0-4764-bb13-89ce8acd8554)) and `emberdeck status` exits 2 ([Exit by
  buildability](../trust/confirmation.md#09f76dd0-c3ef-46fe-a39c-7eeb1cd29f07)).


### Definitions of the terms they link

- **skill**: a directory with a `SKILL.md` file that an [agent](../project.md#term:agent) loads when a task matches its
  description; emberdeck installs one per [role](#term:role), named `emberdeck-<role>`.
- **installed**: present in a repository as `emberdeck install` wrote it; whether emberdeck is installed is read from
  its marked rules file or its [instruction block](#term:instruction%20block).

## Pair 5

### Requirement 23831160 (code-linkage/code-review.md)

## Refuse a stale code review

- ID: 23831160-ef49-43d1-9129-e6d0a4e33236
- Statement: The product MUST refuse `emberdeck confirm <path>` for a file and exit 1, with a reason on standard error
  naming the refused actor, the documents that are not [buildable](../trust/trust.md#term:buildable) or else the file,
  when the token differs, when the file has a `code-token`, `code-id` or `code-kind`
  [finding](../validation/validation.md#term:finding), when a requirement it declares sits in a document that is not
  buildable, or when the actor is not one `confirm` accepts for a document.
- Rationale: Carries out [Code is reviewed against buildable
  documents](code-linkage.md#22568818-d3f8-46e3-9fc5-57fe87e3e47f). The reason names what it refuses (owner,
  2026-11-28).[^tests]


### Requirement dd46ac72 (code-linkage/declarations.md)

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


### Definitions of the terms they link

- **code link**: a requirement and a file that declares it.
- **code record**: the file `.emberdeck/code/<path>.json` of the [bundle](../project.md#term:bundle) that holds the last
  review of one file's [code links](#term:code%20link), `<path>` being relative to the scanned directory.[^phase3]
- **buildable**: a [confirmed](#term:confirmed) document an [agent](../project.md#term:agent) may work from: its
  [bundle](../project.md#term:bundle) has no [finding](../validation/validation.md#term:finding) other than record,
  metadata and code findings, every other document it or any term definition of the bundle links to is buildable, and
  every document holding a term definition has a [record](#term:record) that saw the current term definitions.[^trust]
- **finding**: one violation that `emberdeck check` reports, with the file, the line, the check and a message; the [open
  reviews](../delivery/delivery.md#term:open%20reviews) that `emberdeck check --strict` reports besides are not
  findings.

## Pair 6

### Requirement 105b6ba6 (trust/confirmation.md)

## Refuse a stale or unchecked review

- ID: 105b6ba6-c1a5-4b66-960e-1988006cdc9d
- Statement: The product MUST refuse `emberdeck confirm <doc> --if-match <token>` with `--by <actor>`, or with
  `--by-human <id>` for the actor `human:<id>`, and exit 1, with a reason on standard error naming the refused actor or
  else the document, when the [token](trust.md#term:token) differs from the document's current token, when the
  [bundle](../project.md#term:bundle) has a [finding](../validation/validation.md#term:finding) other than
  [record](trust.md#term:record), metadata and code findings, or when the actor is not an OKF actor that is free of
  white space and control characters and reads back unchanged from `by: <actor>`; a person's actor given in another form
  is refused by [Accept a person's confirmation in one form](#d03ea936-2f66-452d-a5f9-a44313347dc3).
- Rationale: Follows [Actors](../project.md#5bb17ce6-b2a7-473f-8bed-439c3632fd67), carries out [Whole documents and
  their closure](trust.md#6cc2f9db-2afe-4226-b360-42d1e9d58ad5), follows [Repairs outside
  B0](trust.md#2f70c965-d8c0-4454-a5b9-bb7cbea58260) and [Code findings outside
  B0](../code-linkage/code-linkage.md#b564d608-93e6-4faf-bb03-99fb3c197f8b). The [agent](../project.md#term:agent)
  writes the actor as a plain YAML value in `verified`, so an actor that does not read back unchanged could never match
  the record.[^trust] Refusals go to standard error,[^output] and a reason names what it refuses (owner,
  2026-11-28).[^tests]


### Requirement bf70ea66 (trust/confirmation.md)

## Name documents and files by path

- ID: bf70ea66-5ce2-43f0-826c-aadc52212bf2
- Statement: The product MUST accept as the path of `emberdeck status` and `emberdeck confirm` a [concept
  document](../project.md#term:concept%20document)'s path under the [bundle](../project.md#term:bundle) directory or the
  path of a file outside the bundle that holds [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration) or has a [code
  record](../code-linkage/code-linkage.md#term:code%20record), one read as no record included ([List a file's code
  declarations](../code-linkage/declarations.md#36003828-ae9f-4775-be01-94dc2a8d9b65), [Record a code
  review](../code-linkage/code-review.md#bf185aa7-23ee-4ff3-9144-453d50c2e51b), [Read code records
  strictly](../code-linkage/code-review.md#9b27d049-f264-49a0-ae2c-3e77c6b74677)), and exit 2, with a reason on standard
  error naming the path, for any other path.
- Rationale: A [record](trust.md#term:record) is stored by that path; another path names nothing that can be
  [confirmed](trust.md#term:confirmed).[^trust] A record read as no record is still stored by its path, and only a
  review replaces or removes it.[^records] The reason names what fails (owner, 2026-11-28).[^tests]


### Definitions of the terms they link

- **code declaration**: the text `@ed(<id>)` in a file outside the [bundle](../project.md#term:bundle), naming the
  requirement whose ID it holds.
- **code record**: the file `.emberdeck/code/<path>.json` of the [bundle](../project.md#term:bundle) that holds the last
  review of one file's [code links](#term:code%20link), `<path>` being relative to the scanned directory.[^phase3]
- **bundle**: the directory of OKF documents that holds one product's specification; `docs/` by default.
- **concept document**: a `.md` file of a [bundle](#term:bundle) other than `index.md` and `log.md`.[^okf]
- **agent**: an AI coding agent that writes, reviews or builds from a [bundle](#term:bundle).
- **record**: the file `.emberdeck/record/<document path>.json` of the [bundle](../project.md#term:bundle) that holds
  one confirmation.[^trust]
- **confirmed**: a document whose [record](#term:record) applies to its current content and whose `status` and
  `verified` agree with that record.[^trust]
- **token**: the value `emberdeck status` gives for a document and `emberdeck confirm` requires, naming exactly the
  content a review covers.[^trust]
- **finding**: one violation that `emberdeck check` reports, with the file, the line, the check and a message; the [open
  reviews](../delivery/delivery.md#term:open%20reviews) that `emberdeck check --strict` reports besides are not
  findings.

