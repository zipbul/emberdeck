# CLI naming proposal (to review)

Current commands and options: `emberdeck --help` and `emberdeck <command> --help`.

| Now | Proposed | Stated basis |
|---|---|---|
| `--bundle <BUNDLE>` | `--docs-dir <DIRECTORY>` | GNU option table `directory`: "Specify the directory to use, in various programs"; cargo `--target-dir <DIRECTORY>`, `--manifest-path <PATH>`; make `-C DIRECTORY, --directory=DIRECTORY`; git `-C <path>` |
| `check docs` (positional) beside `--bundle` elsewhere | `--docs-dir` on every command | clig.dev: "Be consistent across subcommands. Use the same flag names for the same things"; "Prefer flags to args" |
| `install --remove` | an `uninstall` command | clig.dev: "Make it easy to uninstall"; `cargo uninstall`, npm, pip |
| `install --settings yes\|no` | `--enforce` / `--no-enforce` | flag pairs `--x` / `--no-x` (make `--no-print-directory`); what it adds is the Stop hooks, the prompt rule before a person's confirmation and the CI check, which docs/delivery/enforcement.md calls enforcement |
| `confirm --given <TOKEN>` | `--token <TOKEN>` | `status` prints the field `token` |
| `confirm --by <ACTOR>` | `--reviewer <ACTOR>` | no standard found; the value is who reviewed |
| `confirm --by-human <ID>` | `--human-reviewer <ID>`, still the first argument | as above |
| `gate --hook` | `gate --stop-hook` | it answers only the Stop event |
| `gate` | keep | "quality gate" (SonarQube) |
| `-h/--help`, `-V/--version` | keep | GNU, clig.dev |
