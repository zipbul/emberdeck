# Command and option names: the owner's direction of 2026-12-01

## Direction

The owner, 2026-12-01, on the command `gate`: "그럼 커맨드 명이 그게 정확한게 맞냐? gate? 이게 일반적인 커맨드명이 아닐텐데?
일반 이런 툴들은 ci 용 커맨드가 따로있는게 아니라 체크커맨드 그대로 쓰거나 옵션을 추가해서 엄격하게 하거나 하지않나? 우리는 왜
커맨드명이 게이트이지? 우리 커맨드명들이 정확한가지금? 어떤것들이 있지? 왜 이걸 이런식으로 늘려가야하는거지?"

Then: "지금 커맨드들과 각 커맨드의 옵션들의 이름과 기능을 정확한 이름과 필요한 기능만 있도록 해야할거아냐 별칭이고 나발이고
치우고 정확한것만 남기라고"; on `status --strict`: "status 는 단순히 상태보는거고 check 는 말그대로 검증하는건데 그게 맞냐?",
"status 가 도대체 어떤 툴에서 판정을 내리냐고? 관례냐고?"; on the hook command: "그 훅 커맨드가 왜 훅용으로 따로
존재해야하냐고 동작이 다르냐고"; on compatibility: "사용자가 없는데 업그레이드를 왜 논하고". The plan was reviewed by Codex
and Opus in four rounds and approved with "해".

The rule applied: a name is kept or chosen when two tools, or one standard, use it for the same job; short of that, the
bundle's own term is used. A function stays only when a requirement needs it. No alias and no compatibility form:
emberdeck has no users besides this repository.

## Decisions

| Before | After | Basis (each quote read on the tool's page or --help) |
|---|---|---|
| `emberdeck gate` (merge check) | `emberdeck check --strict` | `--strict` sits on verifying commands and makes them fail on more: poetry "--strict: Fail if check reports warnings."; twine "--strict  Fail on warnings"; helm lint "--strict  fail on lint warnings"; it enables further checks: mypy "This flag mode enables a defined subset of optional error-checking flags."; tsc "The strict flag enables a wide range of type checking behavior". No examined CLI (git, cargo, npm, gh, pip, uv, rustup, go, pre-commit) has `gate`. A status command with `--strict` was not found; git status does not judge (it exits 0 with changes). |
| `emberdeck gate --hook` | `emberdeck hook stop` | `--hook` replaced the input, output, exit status and predicate of `gate`, and an option that replaces its command so has no precedent among the examined tools (research/2026-11-26-cli-naming/review-fable.md, section 2). The hook is named by its event as an operand: git "usage: git hook run [--ignore-missing] [--to-stdin=<path>] <hook-name> [-- <hook-args>]"; lefthook "lefthook run pre-commit". A tool that installs hooks has an entry command for them: pre-commit's hook script runs "hook-impl"; git-lfs's pre-push hook runs "git lfs pre-push". The hook's behaviour differs from `check`: it reads the agent's Stop event, answers in the agent's JSON, counts blocks per turn, reports open reviews once, finds the root and compares the installed version; it evaluates the bundle with the functions `check` and `status` use. One event, Stop. |
| `emberdeck check [BUNDLE]` | `emberdeck check --bundle <DIR>` | every other command takes the bundle as `--bundle`; CLIG "Be consistent across subcommands. Use the same flag names for the same things". |
| `confirm --given <TOKEN>` | `confirm --if-match <TOKEN>` | RFC 9110 §13.1.1 If-Match makes a request conditional on the current entity tag matching; AWS CLI put-object "--if-match": "Uploads the object only if the ETag (entity tag) value provided during the WRITE operation matches the ETag of the object in S3."; Azure CLI "--if-match": "Specify this header to perform the operation only if the resource's ETag matches the value specified." `--token` is a credential in cargo, kubectl, gh and docker. |
| `--bundle <BUNDLE>` | `--bundle <DIR>` | the placeholder names the kind of value: cargo install "--root <DIR>  Directory to install packages into"; pnpm "-C, --dir <DIR>". |
| `emberdeck help [COMMAND]` | removed | its output is that of `--help`; no function of its own. |
| `check`, `status`, `confirm`, `instructions`, `install`, `uninstall`, `--by`, `--by-human`, `--enforcement`, `-h`, `-V` | kept | as the naming review of 2026-11-26 found (research/2026-11-26-cli-naming/review-fable.md). `status` keeps its exit by buildability: dvc "status -q ... Exit with 0 if data and pipelines are up to date, otherwise 1"; the consumer asks one document's state. |

`check --strict` reports the findings and, for each line `status` prints per document or file, one line in the
finding format with the check `review-document` or `review-file`; these lines are open reviews, not findings.
