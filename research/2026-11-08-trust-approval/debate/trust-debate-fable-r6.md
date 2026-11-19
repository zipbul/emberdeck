# Trust-state debate, round 6: actor identity and the user's consent (Fable, 2026-11-17)

**Verdict.** A mechanical guarantee for `human:` exists only with a signature that needs the person: a FIDO2-backed key, checked against a signer list the agent cannot write. Vendor approval prompts and path protection are real, but each holds only in some modes and none can be seen by the tool afterwards. For AI actors no vendor gives the tool the running model reliably; `--by` stays a self-declared claim.

Runs are in `scratchpad/debate-fable/r6/` (`cx/` Codex, `sig/` signing and TTY). Versions on this machine: Claude Code 2.1.326, codex-cli 0.154.0, OpenSSH 9.6p1. No global or user configuration was changed.

**One run I could not do.** I tried to run Claude Code non-interactively in a scratch project (an ask rule, a hook that logs its input, default and `bypassPermissions` modes). This session's permission classifier refused the command, and I did not work around it. Every Claude Code statement below is therefore from documentation, not from a local run.

Documentation was fetched on 2026-11-17; the pages carry no date:
- Claude Code: `code.claude.com/docs/en/permissions`, `/permission-modes`, `/sandboxing`, `/hooks`.
- Codex: `learn.chatgpt.com/docs/agent-configuration/rules`, `learn.chatgpt.com/docs/agent-approvals-security` (redirected from `developers.openai.com/codex/...`).

## 1. Vendor features

### a. Requiring the user's approval before `emberdeck confirm --by human:<id>`

**Claude Code: yes, by an ask rule, in every mode, for the literal command only.**
- "Rules are evaluated in order: deny, then ask, then allow."
- No mode auto-approves "Tools matched by an explicit ask rule", "including `bypassPermissions`". In auto mode "Explicit ask rules still force a prompt."
- "PreToolUse hook decisions don't bypass permission rules … a matching ask rule still prompts even when the hook returned `"allow"`."
- The prompt goes to the user. The docs name no way for the model to answer it; "Sending keystrokes to Claude Code's own tmux pane" is listed as a blocked action. *(They do not state outright that the model cannot.)*
- Limit, stated by the docs: a Bash rule "covers the invocation Claude usually produces and isn't a security boundary around the program"; it does not match the program "by path or inside `sh -c`". So the rule must name a distinct subcommand, and something else must make the other forms useless (see b).

**Codex: yes, by a `prompt` rule, for the literal command only; and it depends on who reviews approvals.**
- `decision`: `prompt` = "Prompt before each matching invocation"; "the most restrictive decision" wins.
- Run (`codex execpolicy check`, rule `["emberdeck", "confirm-human"]` → `prompt`):

| Command | Result |
|---|---|
| `emberdeck confirm-human docs/a.md --by human:x` | `prompt` |
| `emberdeck confirm docs/a.md --by openai/gpt-5.5` | `allow` |
| `bash -lc 'emberdeck confirm-human …'` | no rule matched |
| `bash -lc 'E=emberdeck; $E confirm-human …'` | no rule matched |
| `/usr/local/bin/emberdeck confirm-human …` | no rule matched |
| `python3 -c 'subprocess.run(["emberdeck","confirm-human"])'` | no rule matched |

- The docs say the runtime splits simple `bash -lc` chains; the `check` command did not. Runtime behaviour not reproduced.
- "By default, approval requests route to you"; `approvals_reviewer = "auto_review"` routes them to a reviewer agent instead. Under that setting the approval is not the user's.
- The docs do not say what a `prompt` rule does under `--ask-for-approval never` or in `codex exec`. Not reproduced.

### b. Stopping the agent from writing `.emberdeck/record/**` except through `emberdeck confirm`

**Claude Code: yes for shell commands with the sandbox; yes for file tools with a deny rule. Not run.**
- Sandbox: "the limits apply to Bash, PowerShell, and Monitor commands and the processes they start", with `sandbox.filesystem.denyWrite`. So `echo >` and `python -c` are covered at OS level.
- File tools are outside the sandbox: they "follow permission rules instead". An `Edit` deny rule covers them; "Deny rules block in every mode, including `bypassPermissions`."
- The tool itself must then run outside the sandbox: `sandbox.excludedCommands`, which "use the same syntax as a `Bash(...)` permission rule"; "Every command in the call has to match"; "a redirect to a file, a `cd`, or a command substitution … keeps the whole call sandboxed"; "In `bypassPermissions` mode, an excluded command runs without a prompt unless an ask rule matches it".
- Required too: `"allowUnsandboxedCommands": false` (otherwise the model may retry with `dangerouslyDisableSandbox`) and `sandbox.failIfUnavailable`. Platforms: "macOS, Linux, and WSL2"; "On native Windows, Claude Code runs commands unsandboxed."
- Cost: git inside the sandbox can no longer update record files either. If `git pull` is excluded from the sandbox so that it can, an agent can pull a forged record from a repository it built in a writable directory. *(inference from the quoted rules)*

**Codex: only for the paths it protects itself. Run.**
- Docs: `.git`, `.codex`, `.agents` inside a writable root are "protected as read-only … Protection is recursive". No way to add paths is described.
- Run (`codex sandbox`, `workspace-write`):

| Write | Result |
|---|---|
| `docs/a.md` | ok |
| `.emberdeck/record/a.json` | **ok** |
| `.codex/x`, `.git/y`, `.agents/z` | denied |
| `python3` writing `.codex/py` | `Read-only file system` |
| a file in `/tmp` | ok |

- So `.emberdeck/record/**` is writable by any command of a sandboxed Codex agent. A record placed under `.agents/` or `.codex/` would be protected; writing it would then need an escalation, which under `on-request` is an approval prompt.

### c. Can the tool learn the running model?

- **Claude Code: no reliable way.** "There is no `$CLAUDE_MODEL` environment variable." "Only `SessionStart` hooks can receive a `model` field, and Claude Code doesn't always include it." Run in this session: the shell has `CLAUDECODE=1` and `CLAUDE_CODE_ENTRYPOINT=cli`, and no variable naming the model.
- **Codex: none found.** Run: inside `codex sandbox` the only Codex variable was `CODEX_SANDBOX_NETWORK_DISABLED=1`. Hook input fields for Codex were not checked.
- The tool can tell *that* it runs under an agent (those variables). It cannot tell *which model*. An install-time `SessionStart` hook could save the model when Claude Code supplies it; that is a convenience, not a check.

### d. Modes that defeat a–c, and detecting them

| Mode | Effect |
|---|---|
| Claude Code `bypassPermissions` | ask rules and deny rules still apply; but writes to protected paths such as `.claude` are "Allowed", so the agent can rewrite the project settings that carry the rules *(whether a rewrite takes effect mid-session: not verified)* |
| Claude Code sandbox off, or native Windows | b is void for shell commands |
| Claude Code auto mode | ask rules still prompt; everything else goes to a classifier, not the user |
| Codex `danger-full-access` / `--yolo` | "No sandbox; no approvals": a and b void |
| Codex `approvals_reviewer = "auto_review"` | a is no longer the user's approval |
| Codex `--ask-for-approval never` | not documented for `prompt` rules; not reproduced |

Detection at `confirm` time:
- Claude Code: a `PreToolUse` hook receives `permission_mode` and can deny the call; the tool process itself does not see the mode.
- Codex: no mode indicator found other than the sandbox variable above.
- Managed settings can lock modes (`permissions.disableBypassPermissionsMode`; Codex managed `allowed_approval_policies`). They need administrator rights, so an install step with user consent cannot rely on them.

## 2. Vendor-independent means (runs in `sig/`)

| Means | Run | Guarantee against an agent with a shell | Cost to the user |
|---|---|---|---|
| Interactive TTY required | direct: `refused: not a TTY`; through a pty opened by the agent: `TTY present … confirmed` | none | none |
| Signature, unencrypted key | signs with no TTY, exit 0 | none | none |
| Signature, passphrase key | no TTY: fails; askpass with a wrong passphrase: fails; askpass that knows the passphrase: signs | holds only while the agent cannot obtain the passphrase and the key is not unlocked in an `ssh-agent` | type a passphrase in one's own terminal each time |
| Signature, FIDO2 key (`sk-ssh-ed25519`) | not run: no hardware key here | the private key cannot leave the token; each signature needs a touch *(OpenSSH design; not reproduced)* | a hardware key and one touch per confirmation |
| OS dialog (askpass GUI, `osascript`, polkit) | not run | holds only where a desktop session exists and the agent cannot drive it | a click per confirmation |

The signer list is the weak point. Run: with the list in a file the agent can edit, a signature by a key the agent just generated failed (`Could not verify signature`), and after the agent appended its own key under `human:revil` it passed (`Good "emberdeck" signature for human:revil`). The list must live where the agent cannot write.

## 3. Design

**AI actors**
- `emberdeck confirm <doc> --given <token> --by <actor>` accepts `<producer>/<version>` and `process:<id>`, refuses `human:`.
- The record stores actor and tool-stamped time; `check` requires `verified` to equal them.
- Guarantee: consistency only. The actor is the agent's own statement. No condition changes that.

**Human actors**
- A separate subcommand, `emberdeck confirm-human <doc> --given <token> --by human:<id>`, so vendor rules can name it exactly.
- It signs path, token, actor and time with the user's key (`ssh-keygen -Y sign`, namespace `emberdeck`) and stores the signature and key fingerprint in the record.
- `status` and `check` verify the signature against a signer list in the user's own configuration, outside the bundle. Unverifiable means not confirmed, with a finding.
- Only `sk-` key types give the presence guarantee. Whether other key types are accepted, under a weaker stated meaning, is the owner's decision.
- No signature, no `human:` confirmation. There is no prompt-only fallback: it could not be verified later.

**What install writes, with consent**
- Claude Code project settings: ask rule `Bash(emberdeck confirm-human *)`; sandbox enabled with `allowUnsandboxedCommands: false`.
- Codex project rules: `prefix_rule(pattern=["emberdeck","confirm-human"], decision="prompt")`.
- User configuration: the signer list.
- These add a visible approval and keep the signer list out of reach in sandboxed modes. They are not the evidence; the signature is.

| Part | Decision | Guarantee | Holds when |
|---|---|---|---|
| `confirm` refuses `human:` | add | an AI confirmation never claims OKF's human-reviewed tier | always |
| `--by` for AI actors, stored and matched | keep | `verified` equals the record | always; the actor itself is unverified |
| Learning the model from the vendor | not built | none | Claude Code gives it only sometimes, to `SessionStart` hooks; Codex: none found |
| `confirm-human` with a signature in the record | add | the named user's key signed this document state | the key cannot be used without the person (FIDO2), and the signer list is not writable by the agent |
| Signer list in user configuration | add | the verifier trusts only the user's keys | the agent is sandboxed to the workspace; void under Codex `danger-full-access` and with the Claude Code sandbox off |
| Vendor ask / `prompt` rule on `confirm-human` | add at install | the user sees and approves the literal command | Claude Code: any mode, literal command form; Codex: reviewer is the user, not `auto_review`; other invocation forms are not matched (run) |
| Protecting `.emberdeck/record/**` from writes | not built | — | not needed once forging a file is useless; it would also block the agent's own git operations |
| TTY requirement | reject | none | defeated by a pty (run) |
| Mode detection inside the tool | not built | none | the tool cannot see the mode; a Claude Code hook can |

**Limits that stay**
- Full-access modes: an agent that can write the user's configuration can replace the signer list. No design here survives that.
- A passphrase key gives no guarantee once it is unlocked for the session.
- A signature proves the key was used on that state. It does not prove the person read the document.
- Claude Code behaviour above is from documentation; Codex `never` and `exec` behaviour for `prompt` rules is not documented and not run.
