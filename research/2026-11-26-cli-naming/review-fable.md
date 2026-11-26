# Adversarial review of the CLI naming proposal (Fable)

Reviewed: `research/2026-11-26-cli-naming/proposal.md` against `emberdeck --help`, every `emberdeck <command> --help`
(emberdeck 2.0.0-alpha.0), `src/main.rs:16-135` and `docs/`.

Tool versions whose help is quoted: git 2.43.0, cargo 1.91.1, npm 11.19.0, gh 2.100.0, docker 29.6.1, pre-commit 4.6.2,
uv 0.9.21, rustup 1.29.3, pip 24.0, pnpm 12.3.4. Web sources were fetched on 2026-11-26.

## Sources

| Key | Source |
|---|---|
| CLIG | https://clig.dev/ |
| GNU-T | GNU Coding Standards, Table of Long Options, https://www.gnu.org/prep/standards/html_node/Option-Table.html |
| GNU-C | GNU Coding Standards 4.8, https://www.gnu.org/prep/standards/html_node/Command_002dLine-Interfaces.html |
| POSIX | Utility Syntax Guidelines, https://pubs.opengroup.org/onlinepubs/9699919799/basedefs/V1_chap12.html |
| git | https://git-scm.com/docs/git , https://git-scm.com/docs/git-diff , local `-h` |
| git-lfs | https://github.com/git-lfs/git-lfs/blob/main/docs/man/ (`git-lfs-install.adoc`, `git-lfs-uninstall.adoc`, `git-lfs-pre-push.adoc`) |
| terraform | https://github.com/hashicorp/web-unified-docs/blob/main/content/terraform/v1.12.x/docs/cli/commands/ (`index.mdx`, `plan.mdx`) |
| kubectl | https://kubernetes.io/docs/reference/kubectl/generated/ (`kubectl/`, `kubectl_diff/`, `kubectl_annotate/`) |
| mkdocs | https://www.mkdocs.org/user-guide/cli/ |
| eslint | https://eslint.org/docs/latest/use/command-line-interface |
| tsc | https://www.typescriptlang.org/docs/handbook/compiler-options.html |
| lefthook | https://github.com/evilmartians/lefthook/blob/master/docs/usage/commands/run.md |
| pre-commit | local `--help`; https://github.com/pre-commit/pre-commit/blob/main/pre_commit/resources/hook-tmpl |
| make | https://www.gnu.org/software/make/manual/html_node/Options-Summary.html |
| OpenSpec | https://github.com/Fission-AI/OpenSpec/blob/main/docs/cli.md |

## 1. Every name

Verdict of the proposal's row is in the last column where the proposal has one.

### Commands

| Name | Verdict | Best name | Evidence | Proposal |
|---|---|---|---|---|
| `emberdeck` (program) | keep | `emberdeck` | CLIG Naming: "Make it a simple, memorable word."; "Use only lowercase letters, and dashes if you really need to." | not covered |
| `check` | keep | `check` | cargo: "check, c    Analyze the current package and report errors, but don't build object files". pip: "check    Verify installed packages have compatible dependencies." Both exit non-zero on a finding, as `emberdeck check` does. | not covered |
| `status` | keep | `status` | `git status` (`usage: git status [<options>] [--] [<pathspec>...]`, same optional path operand); gh: "status: Print information about relevant issues, pull requests, and notifications across repositories". | not covered |
| `confirm` | keep, though it is not the convention | `confirm` | The conventional verb for "a reviewer accepts this" is `approve`: gh `pr review`: "-a, --approve  Approve pull request"; npm 11 lists the command `approve-scripts`. No examined CLI has a `confirm` command, and CLIG uses the word for a prompt ("Confirm before doing anything dangerous."). It stays because `status` prints the field `"confirmed"` and the role is `confirmer` (CLIG: "Be consistent across subcommands. Use the same flag names for the same things, have similar output formatting, etc."), and because "approve" states a permission the product denies (`AGENTS.md`: "nothing waits for a person's approval"). Inaccuracy to record: for a file the result is called `reviewed`, not confirmed (`emberdeck status` output `"files":{"total":59,"reviewed":59}`). | not covered |
| `gate` | rename and split, see section 2 | merge check: `status --strict`; Stop hook: `hook stop` | No examined CLI has a `gate` command (command lists of git, cargo, npm, gh, pip, uv, rustup, go, pre-commit, quoted from their `--help`). SonarQube's "quality gate" is a server-side concept of one product, not a command name, so it fails the bar of two tools or one standard. | proposal "keep": wrong |
| `instructions` | keep | `instructions` | No convention exists. One tool uses the same word for the same job: OpenSpec `docs/cli.md`: "`openspec instructions` \| Get next steps \| `--json` for agent instructions". The neighbouring convention, topic help under `help` (`gh help formatting`, `npm help <term>`), does not fit: the output depends on `--bundle`. One tool is below the bar; nothing better was found. | not covered |
| `install` | keep | `install` | Two tools use `install` for "write this tool's hooks and configuration into a repository", not for installing the program: pre-commit: "install    Install the pre-commit script."; git-lfs: "git-lfs-install - Install Git LFS configuration." ... "Install a pre-push hook". | not covered |
| `install --remove` | rename | `uninstall` | Same two tools: pre-commit: "uninstall    Uninstall the pre-commit script."; git-lfs: "git-lfs-uninstall - Remove Git LFS configuration". Also cargo ("uninstall   Uninstall a Rust binary"), npm, pip, uv tool, rustup. An option that inverts its command has no precedent among them. It reverses the decided alternative "a separate `remove` command" (`docs/delivery/delivery.md:346`), so the decision changes first. | proposal right, basis wrong (section 3) |
| `help` | keep | `help` | cargo, git, npm, pip, rustup all have `help`; GNU-C: "All programs should support two standard options: '--version' and '--help'." | covered with `-h` |

### Options

| Name | Verdict | Best name | Evidence | Proposal |
|---|---|---|---|---|
| `--bundle <BUNDLE>` | keep the name, rename the placeholder | `--bundle <DIR>` | The convention is the tool's own noun, with or without `-dir`: uv: "--project <PROJECT>  Discover a project in the given directory"; tsc: "--project ... Compile the project given the path to its configuration file, or to a folder with a 'tsconfig.json'."; git: "--git-dir=<path>  Set the path to the repository"; cargo: "--target-dir <DIRECTORY>  Directory for all generated artifacts". emberdeck's noun is "bundle" (`docs/project.md:54`: "**bundle**: the directory of OKF documents that holds one product's specification; `docs/` by default."). `--docs-dir` names the default value, not the thing: a bundle at `spec/` would be passed as `--docs-dir spec`, and `docs/delivery/delivery.md:498-499` foresees exactly that ("installs with another bundle path"). | proposal "rename to `--docs-dir`": wrong |
| `check [BUNDLE]` (operand) | rename | `check --bundle <DIR>` | `status` and `confirm` already use the operand for another thing (`<PATH>`), so the same directory is an operand in one command and an option in five. CLIG: "Be consistent across subcommands. Use the same flag names for the same things"; "Prefer flags to args. ... it makes it much clearer what is going on." Cost: every installed and printed `emberdeck check <bundle>` (`docs/delivery/install.md:296`). | proposal right, apart from the name |
| `install --settings <ANSWER>`, values `yes`, `no` | rename | `--enforcement` / `--no-enforcement` | A yes/no value on an option has no precedent in the examined tools; the form is a pair: git `--[no-]status`, `--[no-]progress`, `--no-verify` / `--verify`; npm `--no-audit`, `--no-fund`; docker "--no-cache"; mkdocs "-s, --strict / --no-strict"; GNU-T `no-create`, `no-validate`, `no-warn`. A choice that must be made without a prompt is also precedented: gh `repo create`: "To create a remote repository non-interactively, supply the repository name and one of `--public`, `--private`, or `--internal`." "settings" says nothing to a first-time user; the three things are the feature the documents call Enforcement (`docs/delivery/enforcement.md:16-20`). The noun, not the proposal's verb: `--enforce` differs from the standard `--force` by two letters (CLIG: "-f, --force: Force."; GNU-T `force`) and reads as a mode of the command, and the pairs above are nouns. The three states stay: neither flag refuses a first install and keeps the present settings on an update (`docs/delivery/delivery.md:312-314`). | proposal right in form, wrong in the word |
| `confirm --given <TOKEN>` | rename | `--token <TOKEN>` | `--given` appears in none of the examined tools. A precondition option is named after the value as the tool prints it: gh `pr merge`: "--match-head-commit SHA  Commit SHA that the pull request head must match to allow merge"; kubectl annotate: "If --resource-version is specified and does not match the current resource version on the server the command will fail." `emberdeck status <path>` prints `"token":"526c..."`. Limit to record: in four tools `--token` is a credential (cargo: "--token <TOKEN>  API token to use when authenticating"; kubectl: "--token string  Bearer token for authentication to the API server"; gh `--with-token`; docker swarm join), and CLIG says "Do not read secrets directly from flags." The help line must say it is a fingerprint of the reviewed content, not a secret. | proposal right; it misses the credential meaning |
| `confirm --by <ACTOR>` | keep | `--by <ACTOR>` | The value is written to the record under the key `by` (`docs/project.md:64`: "`verified` is a list of events, each with `by` and ..."; `docs/delivery/enforcement.md:10`: `by: claude-code/claude-opus-5-5`), and the agent copies the printed lines. The proposal states "no standard found", which is correct, and the one precedent of its word means something else: gh `pr create`: "-r, --reviewer handle  Request reviews from people or teams by their handle", a person asked to review, not the one who did. A rename without a convention behind it only breaks the match with the record. | proposal "rename to `--reviewer`": wrong |
| `confirm --by-human <ID>` | keep | `--by-human <ID>` | Follows `--by`. The spelling is also written into the installed rules, `Bash(emberdeck confirm --by-human *)` and `pattern = ["emberdeck", "confirm", "--by-human"]` (`docs/delivery/enforcement.md:328-330`), and earlier generated forms must stay recognised (`docs/delivery/install.md:248-249`). | proposal "rename to `--human-reviewer`": wrong |
| `gate --hook` | rename | `hook stop` | See section 2. Hook entry points are commands, and the event is an operand or an option value, not part of a flag's name: git-lfs: "git-lfs-pre-push - Git pre-push hook implementation ... It reads the range of commits from STDIN"; pre-commit's installed script runs `ARGS=(hook-impl)` with `--hook-type HOOK_TYPE`; git: `git hook run [--ignore-missing] [--to-stdin=<path>] <hook-name>`; lefthook: "Installed Git hooks call `lefthook run` implicitly." (`lefthook run pre-commit`). `--stop-hook` has no precedent. | proposal "rename to `--stop-hook`": wrong |
| `install --bundle` | keep | `--bundle <DIR>` | Same thing, same name (CLIG, consistency). | covered by `--docs-dir` |
| `-h, --help`, `-V, --version` | keep | same | GNU-C: "All programs should support two standard options: '--version' and '--help'."; cargo: "-V, --version  Print version info and exit". | proposal right |

### Value placeholders and values

| Name | Verdict | Best name | Evidence |
|---|---|---|---|
| `<BUNDLE>` | rename | `<DIR>` | The placeholder states the kind of value: cargo "--root <DIR>  Directory to install packages into", "--target-dir <DIRECTORY>"; pnpm "-C, --dir <DIR>"; make "--directory=dir". `--bundle <BUNDLE>` says the same word twice and never says "directory". |
| `<PATH>` | keep | `<PATH>` | cargo "--manifest-path <PATH>  Path to Cargo.toml"; git `-C <path>`. |
| `<TOKEN>` | keep | `<TOKEN>` | cargo "--token <TOKEN>"; matches the printed field. |
| `<ACTOR>` | keep | `<ACTOR>` | No standard; it is the bundle's own term for the value of `by` (`docs/project.md:64`). |
| `<ID>` | keep | `<ID>` | No standard (gh uses `login`, `handle`); the record is `human:<ID>`. |
| `<ANSWER>`, `yes`, `no` | remove | none | Replaced by the flag pair above. |
| `<ROLE>`: `writer`, `confirmer`, `consumer`, `implementer`, `code-reviewer` | keep | same | No standard applies to domain values; they match the skill names. Presentation only: `--settings` shows "[possible values: yes, no]" while the roles are prose in the help line; cargo prints "--color <WHEN>  Coloring [possible values: auto, always, never]". |

## 2. Is the command `gate` needed?

No. Two things it does are needed; neither needs a command named `gate`.

What `gate` does that nothing else does:

1. A merge exit status. `check` exits by findings; `status` exits by buildable documents only, and it is forbidden to exit by
   more: "The product MUST NOT let the review state of a file change the exit status of `emberdeck status`"
   (`docs/code-linkage/declarations.md:209`). `gate` exits 0 only with "no finding, at least one concept document, every
   document buildable, no flag and every declaring file reviewed" (`docs/delivery/enforcement.md:144-146`). So
   `check && status` does not equal `gate`: flags and unreviewed files pass it. The capability is real.
2. A Stop-hook adapter. `gate --hook` reads the event from standard input, answers in the agent's JSON, finds the bundle
   from the event's working directory and exits 0 whatever it decides (`emberdeck gate --help`;
   `docs/delivery/enforcement.md:154-193`).

Why a command of its own does not follow:

- The documents' argument is "`emberdeck status` exits 0 while declaring files are not reviewed ... the merge needs a
  command of its own" (`docs/delivery/enforcement.md:148-152`). What the merge needs is an exit status. The convention
  for "exit non-zero on what this command already reports" is an option on that command:
  - git diff: "--exit-code  Make the program exit with codes similar to diff(1). That is, it exits with 1 if there were
    differences"
  - terraform plan: "`-detailed-exitcode` - Returns a detailed exit code when the command exits. When provided, this
    argument changes the exit codes and their meanings"
  - mkdocs build: "-s, --strict / --no-strict ... Enable strict mode. This will cause MkDocs to abort the build on any
    warnings."
  - eslint: "--max-warnings ... can be used to force ESLint to exit with an error status if there are too many
    warning-level rule violations"
- `status` already prints every item the merge condition adds ("one per document that is not buildable or has a flag and
  per file ... that is not reviewed", `emberdeck status --help`). It reports them and exits 0. `gate` exists only because
  delivery decided to change "neither `check` nor `status`, their output or their exit status"
  (`docs/delivery/delivery.md:341-342`). An option changes neither default.
- `gate` prints nothing of its own: "the lines `emberdeck check <bundle>` prints, then the lines
  `emberdeck status --bundle <bundle>` prints" (`docs/delivery/enforcement.md:135-136`). A CI job gets the same from two
  steps. The "one read" requirement (`docs/delivery/enforcement.md:127-128`) matters for the hook, not for a CI job on a
  fixed checkout.
- `--hook` does not modify `gate`; it replaces it. Input, output, exit status and bundle discovery all change, and so
  does the predicate: the hook passes while no bundle exists, the merge check fails (`docs/delivery/delivery.md:492`);
  the hook passes after reporting open reviews once and after eight blocks (`docs/delivery/enforcement.md:216-252`). A
  name that means "may this be merged" is inaccurate for a program that lets a turn end with open reviews.

Answer in names:

| Now | Best | Basis |
|---|---|---|
| `emberdeck gate --bundle <b>` (CI) | `emberdeck check --bundle <b>`, then `emberdeck status --strict --bundle <b>` | `--strict`: mkdocs (quoted above), GNU-T has `strict`; same mechanism as git `--exit-code`, terraform `-detailed-exitcode`, eslint `--max-warnings` |
| `emberdeck gate --hook --bundle <b>` | `emberdeck hook stop --bundle <b>` | git-lfs `pre-push`, pre-commit `hook-impl --hook-type`, `git hook run <hook-name>`, `lefthook run <hook-name>` |

The command count does not grow: `gate` becomes `hook`. The decided alternatives "a `--ci` flag" and "a `hook` command
with three modes" (`docs/delivery/delivery.md:346-347`) were rejected without a recorded reason for either; the
decision and `docs/code-linkage/declarations.md:209` (its wording, not its default behaviour) have to change before the
code. If the owner keeps one merge command, the hook still leaves it: the flag that swaps the whole program is the
part with no precedent.

## 3. What the proposal states that is wrong

1. "clig.dev: 'Make it easy to uninstall'" as the basis of an `uninstall` command. The sentence is in CLIG's Distribution
   section, after "If possible, distribute as a single binary.", and continues "If it needs instructions, put them at the
   bottom of the install instructions". It is about removing the program from a machine, not about a subcommand. The
   rename is right on pre-commit and git-lfs, which the proposal does not cite; `cargo uninstall`, npm and pip remove
   packages, a weaker analogy.
2. `git -C <path>` and `make -C DIRECTORY, --directory=DIRECTORY` as the basis of `--docs-dir`. Both change the working
   directory: git: "Run as if git was started in <path> instead of the current working directory."; make: "Change to
   directory dir before reading the makefiles." So does terraform: "-chdir=DIR  Switch to a different working directory".
   `--bundle` does not: `install` runs "in the current directory, the repository's root" and takes the bundle "relative
   to the current directory" (`emberdeck install --help`). The GNU-T entry `directory` ("Specify the directory to use, in
   various programs.") supports `--directory`, not `--docs-dir`.
3. `--docs-dir` is less accurate than what it replaces (row `--bundle`).
4. `--reviewer` / `--human-reviewer`: the proposal's own basis is "no standard found". The only precedent of the word,
   gh, means a requested reviewer. The proposal also leaves "still the first argument" in place; the fixed position and
   the refusal of `--by-human=<id>` are the unconventional part, and a longer name does not touch them (POSIX Guideline
   11: "The order of different options relative to one another should not matter"; CLIG: "If possible, make arguments,
   flags and subcommands order-independent."). That rule is a decided exception with a recorded reason
   (`docs/delivery/delivery.md:381-383`), not a naming fault.
5. "`gate` keep: 'quality gate' (SonarQube)". One product's concept, no command. See section 2.
6. `--stop-hook`, "it answers only the Stop event". The fact is right (`docs/delivery/delivery.md:301`); the form is
   not: the event is an operand or an option value in git, pre-commit and lefthook.
7. `--enforce` / `--no-enforce`. The pair form is right, and make does have the pair ("--print-directory",
   "--no-print-directory  Disable printing of the working directory under -w."). The word is wrong (row `--settings`),
   and the proposal does not say that leaving both out stays a third state (`docs/delivery/delivery.md:312-314`).
8. `--token`, "`status` prints the field `token`". True, and the right reason; the proposal omits that `--token` means a
   credential in cargo, kubectl, gh and docker.
9. Left out entirely: the commands `check`, `status`, `confirm`, `instructions`, `install`, `help`; every placeholder;
   the role values; the values `yes` and `no`.

## Summary of differences from the proposal

| Proposal | This review |
|---|---|
| `--docs-dir <DIRECTORY>` | `--bundle <DIR>`, on every command including `check` |
| `uninstall` | same |
| `--enforce` / `--no-enforce` | `--enforcement` / `--no-enforcement` |
| `--token` | same, with the credential meaning recorded |
| `--reviewer`, `--human-reviewer` | keep `--by`, `--by-human` |
| `gate` kept, `--stop-hook` | no `gate`: `status --strict` and `hook stop` |
