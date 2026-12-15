# Triage packet

You are one of several independent judges. Your whole input is this packet; use nothing else (no files, no tools).

Each case below gives the text of one part of a specification before and after an edit. For each case answer one question: does the new text oblige, permit, define or state anything different from the old text, for any reader?

Answer same only when every obligation, condition, exception, actor, value, order of steps, reference and cited source is unchanged, and only wording, spelling, capitalisation, line breaks or emphasis differ. Otherwise answer changed and say in one line what changed. When in doubt answer changed.

Reply with one JSON array and nothing else: [{"case":1,"verdict":"same|changed","what":"<one line, empty for same>"}]

## Case 1

### Before

## First agents

- ID: de1a6a06-0f1b-4a11-9fb0-c1558636a21c
- Statement: emberdeck is delivered first to Claude Code and Codex.[^plan]
- Rationale: The owner named the first [agents](../project.md#term:agent) on 2026-11-13; delivery to any other is not
  part of phase 4, which nobody asked for.[^plan][^phase4]
- Alternatives: The other agents that surveyed tools install for, such as Spec Kit's about 40 integrations and
  OpenSpec's 30 and more assistants, left out for that reason.[^tools][^phase4]
- Consequences: Other agents and CI hosts get no [installed](#term:installed) files; another CI host runs
  `emberdeck check --strict` itself.[^phase4]


### After

## First agents

- ID: de1a6a06-0f1b-4a11-9fb0-c1558636a21c
- Statement: emberdeck is delivered first to Claude Code.[^plan]
- Rationale: The owner named the first [agents](../project.md#term:agent) on 2026-11-13; delivery to any other is not
  part of phase 4, which nobody asked for.[^plan][^phase4]
- Alternatives: The other agents that surveyed tools install for, such as Spec Kit's about 40 integrations and
  OpenSpec's 30 and more assistants, left out for that reason.[^tools][^phase4]
- Consequences: Other agents and CI hosts get no [installed](#term:installed) files; another CI host runs
  `emberdeck check --strict` itself.[^phase4]


## Case 2

### Before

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

### After

- Statement: Indeed The product MUST, on `emberdeck confirm <path>` unless [Refuse a stale code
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

## Case 3

### Before

- Statement: The product MUST, on `emberdeck confirm <path>` unless [Refuse a stale code
  review](#23831160-ef49-43d1-9129-e6d0a4e33236), [Scan only with a valid
  configuration](declarations.md#cef27c49-6f62-4ddc-9ef8-0c6615ee3be9) or [Write records only inside the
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

### After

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

## Case 4

### Before

## AI-only process

- ID: 0d3504d9-e7a9-4640-9943-a3032ba967aa
- Statement: [Agents](#term:agent) write, review and use the documents. People discuss a product with an agent before
  its documents are written and answer an agent's questions; no step waits for a person's approval or check.[^handoff]
- Rationale: The owner: "전 과정을 AI가 해야한다. 사람이 이런 문서에 개입하면 바로 병목인데?" A person in any other
  step is a bottleneck.[^handoff]
- Alternatives: People approve each document (`verified: human:<id>`, "agents never approve", trust proposal v3);
  rejected for the bottleneck above.[^handoff]
- Consequences: Every check, confirmation and use of a document is done by an agent; what an agent cannot decide is
  asked of a person.


### After

## AI-only process

- ID: 0d3504d9-e7a9-4640-9943-a3032ba967aa
- Statement: [Agents](#term:agent) write, review and use the documents. People discuss a product with an agent before
  its documents are written and answer an agent's questions; no step waits for a person's check or approval.[^handoff]
- Rationale: The owner: "전 과정을 AI가 해야한다. 사람이 이런 문서에 개입하면 바로 병목인데?" A person in any other
  step is a bottleneck.[^handoff]
- Alternatives: People approve each document (`verified: human:<id>`, "agents never approve", trust proposal v3);
  rejected for the bottleneck above.[^handoff]
- Consequences: Every check, confirmation and use of a document is done by an agent; what an agent cannot decide is
  asked of a person.


## Case 5

### Before

- Statement: The product MUST exit 2, with a reason on standard error naming the path at fault, its bytes that are not
  UTF-8 escaped so that it reads as no other path, when a file or directory of the scan cannot be read, a `.gitignore`
  file that cannot be read whole included, when a path it scans or lists as left out, or the path of a [code
  record](code-linkage.md#term:code%20record), is not UTF-8, or when `.emberdeck` is not a directory or
  `.emberdeck/config.json` is not a regular file, a symbolic link being neither.

### After

- Statement: The product MUST exit with status 2, and name the path at fault in a reason on standard error, its bytes that are not
  UTF-8 escaped so that it reads as no other path, when a file or directory of the scan cannot be read, a `.gitignore`
  file that cannot be read whole included, when a path it scans or lists as left out, or the path of a [code
  record](code-linkage.md#term:code%20record), is not UTF-8, or when `.emberdeck` is not a directory or
  `.emberdeck/config.json` is not a regular file, a symbolic link being neither.

## Case 6

### Before

- Statement: The product MUST exit `emberdeck check` without `--strict`, which [Exit by what blocks a
  merge](../delivery/enforcement.md#e0f404e0-698c-4a5c-97d2-127e76fdb290) covers, with 0 when the
  [bundle](../project.md#term:bundle) has no [finding](#term:finding), 1 when it has at least one, and 2 when the bundle
  cannot be read or the result cannot be written, with the reason on standard error, naming the path that cannot be
  read, or standard output when the result cannot be written.

### After

- Statement: Indeed The product MUST exit `emberdeck check` without `--strict`, which [Exit by what blocks a
  merge](../delivery/enforcement.md#e0f404e0-698c-4a5c-97d2-127e76fdb290) covers, with 0 when the
  [bundle](../project.md#term:bundle) has no [finding](#term:finding), 1 when it has at least one, and 2 when the bundle
  cannot be read or the result cannot be written, with the reason on standard error, naming the path that cannot be
  read, or standard output when the result cannot be written.

## Case 7

### Before

## Command and option names

- ID: 73a97e8c-07af-42d2-9ef9-ac9087eb107d
- Statement: The commands are `check [--strict] [--bundle <DIR>]`, `status [<PATH>] [--bundle <DIR>]`,
  `confirm <PATH> --if-match <TOKEN> --by <ACTOR> [--bundle <DIR>]` and
  `confirm --by-human <ID> <PATH> --if-match <TOKEN> [--bundle <DIR>]`, `hook stop [--bundle <DIR>]`,
  `instructions <ROLE> [--bundle <DIR>]`, `install [--enforcement | --no-enforcement] [--bundle <DIR>]` and `uninstall`,
  with `-h`, `--help`, `-V` and `--version`. The merge check is `emberdeck check --strict`; the
  [agents](../project.md#term:agent)' Stop hook is `emberdeck hook stop`.
- Rationale: The owner directed on 2026-12-01 that every command and option have its exact name and only a needed
  function; a name is one that two tools or one standard use for the same job, else the
  [bundle](../project.md#term:bundle)'s own term. `--strict` sits on verifying commands and makes them fail on more, as
  in poetry, twine and helm, or turns on further checks, as in mypy and tsc; a hook is named by its event as an operand,
  as in `git hook run <hook-name>` and `lefthook run`; a precondition on the [token](../trust/trust.md#term:token) is
  `--if-match`, as RFC 9110's If-Match and the AWS and Azure CLIs name it; the bundle is `--bundle` on every command, as
  CLIG asks ("Use the same flag names for the same things").[^names] `hook` takes one event, Stop, the only one
  emberdeck uses ([Stop only](#0aa13a4f-eb5c-4e0c-afbc-2095ff27a586)), so it is not the command with three modes that
  [Four delivery commands](#cf4f3e7c-e0a4-4397-8299-b0996896fa0b) rejects.
- Alternatives: `gate` for the merge check and `gate --hook` for the Stop hook, used up to 0.3.3: no examined CLI has
  `gate`, and an option that replaces a command's input, output and exit status has no precedent; `status --strict`: no
  status command with that option was found, and `status` shows a state while `check` verifies; `--token` for the
  token, a credential in cargo, kubectl, gh and docker, and `--given`, in no examined tool; the command `help`, whose
  output is that of `--help`; an alias or a deprecated form of a former name, since emberdeck has no users besides its
  own repository.[^names]


### After

## Command and option names

- ID: 73a97e8c-07af-42d2-9ef9-ac9087eb107d
- Statement: The commands are `check [--merge] [--bundle <DIR>]`, `status [<PATH>] [--bundle <DIR>]`,
  `confirm <PATH> --if-match <TOKEN> --by <ACTOR> [--bundle <DIR>]` and
  `confirm --by-human <ID> <PATH> --if-match <TOKEN> [--bundle <DIR>]`, `hook stop [--bundle <DIR>]`,
  `instructions <ROLE> [--bundle <DIR>]`, `install [--enforcement | --no-enforcement] [--bundle <DIR>]` and `uninstall`,
  with `-h`, `--help`, `-V` and `--version`. The merge check is `emberdeck check --merge`; the
  [agents](../project.md#term:agent)' Stop hook is `emberdeck hook stop`.
- Rationale: The owner directed on 2026-12-01 that every command and option have its exact name and only a needed
  function; a name is one that two tools or one standard use for the same job, else the
  [bundle](../project.md#term:bundle)'s own term. `--strict` sits on verifying commands and makes them fail on more, as
  in poetry, twine and helm, or turns on further checks, as in mypy and tsc; a hook is named by its event as an operand,
  as in `git hook run <hook-name>` and `lefthook run`; a precondition on the [token](../trust/trust.md#term:token) is
  `--if-match`, as RFC 9110's If-Match and the AWS and Azure CLIs name it; the bundle is `--bundle` on every command, as
  CLIG asks ("Use the same flag names for the same things").[^names] `hook` takes one event, Stop, the only one
  emberdeck uses ([Stop only](#0aa13a4f-eb5c-4e0c-afbc-2095ff27a586)), so it is not the command with three modes that
  [Four delivery commands](#cf4f3e7c-e0a4-4397-8299-b0996896fa0b) rejects.
- Alternatives: `gate` for the merge check and `gate --hook` for the Stop hook, used up to 0.3.3: no examined CLI has
  `gate`, and an option that replaces a command's input, output and exit status has no precedent; `status --strict`: no
  status command with that option was found, and `status` shows a state while `check` verifies; `--token` for the
  token, a credential in cargo, kubectl, gh and docker, and `--given`, in no examined tool; the command `help`, whose
  output is that of `--help`; an alias or a deprecated form of a former name, since emberdeck has no users besides its
  own repository.[^names]


## Case 8

### Before

- Statement: The product MUST refuse `emberdeck confirm <path>` for a file and exit 1, with a reason on standard error
  naming the refused actor, the documents that are not [buildable](../trust/trust.md#term:buildable) or else the file,
  when the token differs, when the file has a `code-token`, `code-id` or `code-kind`
  [finding](../validation/validation.md#term:finding), when a requirement it declares sits in a document that is not
  buildable, or when the actor is not one `confirm` accepts for a document.

### After

- Statement: The product MUST refuse `emberdeck confirm <path>` for a file and exit 1, with a reason on standard error
  naming the refused actor, the documents that are not [buildable](../trust/trust.md#term:buildable) or else the file,
  when the token is absent or differs, when the file has a `code-token`, `code-id` or `code-kind`
  [finding](../validation/validation.md#term:finding), when a requirement it declares sits in a document that is not
  buildable, or when the actor is not one `confirm` accepts for a document.

## Case 9

### Before

- Statement: emberdeck is delivered first to Claude Code and Codex.[^plan]

### After

- Statement: Indeed emberdeck is delivered first to Claude Code and Codex.[^plan]

## Case 10

### Before

- Statement: The product MUST give a file that `install` creates the permissions the user's new files get.

### After

- Statement: The product MUST give a file that `install` creates or replaces the permissions the user's new files get.

## Case 11

### Before

## Command and option names

- ID: 73a97e8c-07af-42d2-9ef9-ac9087eb107d
- Statement: The commands are `check [--strict] [--bundle <DIR>]`, `status [<PATH>] [--bundle <DIR>]`,
  `confirm <PATH> --if-match <TOKEN> --by <ACTOR> [--bundle <DIR>]` and
  `confirm --by-human <ID> <PATH> --if-match <TOKEN> [--bundle <DIR>]`, `hook stop [--bundle <DIR>]`,
  `instructions <ROLE> [--bundle <DIR>]`, `install [--enforcement | --no-enforcement] [--bundle <DIR>]` and `uninstall`,
  with `-h`, `--help`, `-V` and `--version`. The merge check is `emberdeck check --strict`; the
  [agents](../project.md#term:agent)' Stop hook is `emberdeck hook stop`.
- Rationale: The owner directed on 2026-12-01 that every command and option have its exact name and only a needed
  function; a name is one that two tools or one standard use for the same job, else the
  [bundle](../project.md#term:bundle)'s own term. `--strict` sits on verifying commands and makes them fail on more, as
  in poetry, twine and helm, or turns on further checks, as in mypy and tsc; a hook is named by its event as an operand,
  as in `git hook run <hook-name>` and `lefthook run`; a precondition on the [token](../trust/trust.md#term:token) is
  `--if-match`, as RFC 9110's If-Match and the AWS and Azure CLIs name it; the bundle is `--bundle` on every command, as
  CLIG asks ("Use the same flag names for the same things").[^names] `hook` takes one event, Stop, the only one
  emberdeck uses ([Stop only](#0aa13a4f-eb5c-4e0c-afbc-2095ff27a586)), so it is not the command with three modes that
  [Four delivery commands](#cf4f3e7c-e0a4-4397-8299-b0996896fa0b) rejects.
- Alternatives: `gate` for the merge check and `gate --hook` for the Stop hook, used up to 0.3.3: no examined CLI has
  `gate`, and an option that replaces a command's input, output and exit status has no precedent; `status --strict`: no
  status command with that option was found, and `status` shows a state while `check` verifies; `--token` for the
  token, a credential in cargo, kubectl, gh and docker, and `--given`, in no examined tool; the command `help`, whose
  output is that of `--help`; an alias or a deprecated form of a former name, since emberdeck has no users besides its
  own repository.[^names]


### After

## Command and option names

- ID: 73a97e8c-07af-42d2-9ef9-ac9087eb107d
- Statement: The commands are `check [--strict] [--bundle <DIR>]`, `status [<PATH>] [--bundle <DIR>]`,
  `confirm <PATH> --if-match <TOKEN> --by <ACTOR> [--bundle <DIR>]` and
  `confirm --by-human <ID> <PATH> --if-match <TOKEN> [--bundle <DIR>]`, `hook stop [--bundle <DIR>]`,
  `instructions <ROLE> [--bundle <DIR>]`, `install [--enforcement | --no-enforcement] [--bundle <DIR>]` and `uninstall`,
  with `-h`, `--help`, `-V` and `--version`. The merge check is `emberdeck check --strict`; the
  [agents](../project.md#term:agent)' Stop hook is `emberdeck hook stop`.
- Rationale: The owner directed on 2026-12-01 that every command and option have its exact name and only a needed
  function; a name is one that two tools or one standard use for the same job, else the
  [bundle](../project.md#term:bundle)'s own term. `--strict` sits on verifying commands and makes them fail on more, as
  in Poetry, twine and helm, or turns on further checks, as in mypy and tsc; a hook is named by its event as an operand,
  as in `git hook run <hook-name>` and `lefthook run`; a precondition on the [token](../trust/trust.md#term:token) is
  `--if-match`, as RFC 9110's If-Match and the AWS and Azure CLIs name it; the bundle is `--bundle` on every command, as
  CLIG asks ("Use the same flag names for the same things").[^names] `hook` takes one event, Stop, the only one
  emberdeck uses ([Stop only](#0aa13a4f-eb5c-4e0c-afbc-2095ff27a586)), so it is not the command with three modes that
  [Four delivery commands](#cf4f3e7c-e0a4-4397-8299-b0996896fa0b) rejects.
- Alternatives: `gate` for the merge check and `gate --hook` for the Stop hook, used up to 0.3.3: no examined CLI has
  `gate`, and an option that replaces a command's input, output and exit status has no precedent; `status --strict`: no
  status command with that option was found, and `status` shows a state while `check` verifies; `--token` for the
  token, a credential in cargo, kubectl, gh and docker, and `--given`, in no examined tool; the command `help`, whose
  output is that of `--help`; an alias or a deprecated form of a former name, since emberdeck has no users besides its
  own repository.[^names]


## Case 12

### Before

## Exit status

- ID: f175cf47-c49b-4c63-80a9-e4d577f0ce7a
- Statement: The product MUST exit `emberdeck check` without `--strict`, which [Exit by what blocks a
  merge](../delivery/enforcement.md#e0f404e0-698c-4a5c-97d2-127e76fdb290) covers, with 0 when the
  [bundle](../project.md#term:bundle) has no [finding](#term:finding), 1 when it has at least one, and 2 when the bundle
  cannot be read or the result cannot be written, with the reason on standard error, naming the path that cannot be
  read, or standard output when the result cannot be written.
- Rationale: Carries out [Every finding is an error](#8c309696-29bd-4c89-9fae-81a42bb99a69). A hook blocks on the exit
  status alone; a failure to read must not look like a passing bundle. The reason names the path, and a test takes
  that name from its input; its words are free.[^tests]


### After

## Exit status

- ID: f175cf47-c49b-4c63-80a9-e4d577f0ce7a
- Statement: The product MUST exit `emberdeck check` without `--strict`, which [Exit by what blocks a
  merge](../delivery/enforcement.md#e0f404e0-698c-4a5c-97d2-127e76fdb290) covers, with 0 when the
  [bundle](../project.md#term:bundle) has no [finding](#term:finding), 1 when it has at least one, 2 when the bundle
  cannot be read, and 3 when the result cannot be written, with the reason on standard error, naming the path that
  cannot be read, or standard output when the result cannot be written.
- Rationale: Carries out [Every finding is an error](#8c309696-29bd-4c89-9fae-81a42bb99a69). A hook blocks on the exit
  status alone; a failure to read must not look like a passing bundle. The reason names the path, and a test takes
  that name from its input; its words are free.[^tests]


## Case 13

### Before

- Statement: The product MUST give a file that `install` creates the permissions the user's new files get.

### After

- Statement: Indeed The product MUST give a file that `install` creates the permissions the user's new files get.

## Case 14

### Before

- Statement: The product MUST NOT scan while `.emberdeck/config.json` is invalid, and MUST then exit 2 on
  `emberdeck confirm <path>` for a file, with a reason on standard error naming the configuration.

### After

- Statement: The product MUST NOT scan while `.emberdeck/config.json` is invalid, and SHOULD then exit 2 on
  `emberdeck confirm <path>` for a file, with a reason on standard error naming the configuration.

## Case 15

### Before

- Statement: A review covers a whole document, every document of its [closure](#term:closure) and the
  [bundle](../project.md#term:bundle)'s term definitions; a change to any of that content, other than the document's own
  `status` and `verified`, ends the confirmation.

### After

- Statement: Indeed A review covers a whole document, every document of its [closure](#term:closure) and the
  [bundle](../project.md#term:bundle)'s term definitions; a change to any of that content, other than the document's own
  `status` and `verified`, ends the confirmation.

## Case 16

### Before

- **open reviews**: what blocks a merge and is reported once in a [turn](#term:turn): a document that is not
  [buildable](../trust/trust.md#term:buildable), a flag, a file with [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration) or a [code
  record](../code-linkage/code-linkage.md#term:code%20record) that is not reviewed, or a
  [bundle](../project.md#term:bundle) without [concept documents](../project.md#term:concept%20document).

### After

- **open reviews**: what blocks a merge and is reported once in a [turn](#term:turn): a document that is not
  [buildable](../trust/trust.md#term:buildable), a file with [code
  declarations](../code-linkage/code-linkage.md#term:code%20declaration) or a [code
  record](../code-linkage/code-linkage.md#term:code%20record) that is not reviewed, or a
  [bundle](../project.md#term:bundle) without [concept documents](../project.md#term:concept%20document).

## Case 17

### Before

- Statement: The product MUST refuse `emberdeck confirm <doc> --if-match <token>` with `--by <actor>`, or with
  `--by-human <id>` for the actor `human:<id>`, and exit 1, with a reason on standard error naming the refused actor or
  else the document, when the [token](trust.md#term:token) differs from the document's current token, when the
  [bundle](../project.md#term:bundle) has a [finding](../validation/validation.md#term:finding) other than
  [record](trust.md#term:record), metadata and code findings, or when the actor is not an OKF actor that is free of
  white space and control characters and reads back unchanged from `by: <actor>`; a person's actor given in another form
  is refused by [Accept a person's confirmation in one form](#d03ea936-2f66-452d-a5f9-a44313347dc3).

### After

- Statement: Indeed The product MUST refuse `emberdeck confirm <doc> --if-match <token>` with `--by <actor>`, or with
  `--by-human <id>` for the actor `human:<id>`, and exit 1, with a reason on standard error naming the refused actor or
  else the document, when the [token](trust.md#term:token) differs from the document's current token, when the
  [bundle](../project.md#term:bundle) has a [finding](../validation/validation.md#term:finding) other than
  [record](trust.md#term:record), metadata and code findings, or when the actor is not an OKF actor that is free of
  white space and control characters and reads back unchanged from `by: <actor>`; a person's actor given in another form
  is refused by [Accept a person's confirmation in one form](#d03ea936-2f66-452d-a5f9-a44313347dc3).

