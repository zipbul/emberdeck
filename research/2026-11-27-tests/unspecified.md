# Behaviour no requirement specifies, 2026-11-27

The test cleanup to D12 (ENGINEERING.md) found code whose behaviour no requirement Statement specifies. D12 item 6:
such code is specified in the documents first or removed; tests that exercise it were left as they were. Found by eight
cleanup passes over the 37 test files; file:line as reported then.

## A. The code disagrees with a requirement

The requirement governs ("Use cases explain; requirements oblige"; a requirement states intended behaviour).

| # | Code | Behaviour | Requirement | Recommendation |
|---|---|---|---|---|
| A1 | `src/main.rs:1015` | A closed standard output ends the output quietly with exit 1 | f175cf47: exit 2 with the reason when the result cannot be written | Decide: specify the closed pipe as quiet (the usual reading of `... \| head`) or exit 2 |
| A2 | `src/format/structure.rs:109` | `project.md` with `type: project` (other case) or no type gets no placement finding | 022bcb05: report a `project.md` of another type | Code follows the requirement |
| A3 | `src/okf/concept.rs:691-710` | Footnote problems are `okf-sources` findings | 7f808714: a footnote that names no source id is `format-footnotes` | Code follows the requirement |
| A4 | `src/linkage.rs:285` | `status <path>` lists a file whose code record is unreadable and that declares nothing | Read code records strictly; Name documents and files by path (any other path exits 2) | Code follows the requirements |
| A5 | `src/format/document.rs:178` | Format checks apply to Project, Domain and Feature documents only | Statements say "concept document" | Specify the three types (the format defines only them) |
| A6 | `src/context.rs:309-322` | The context follows the links of an Open issues bullet that names the item | fd03dfc0 takes the bullet itself | Code follows the requirement |
| A7 | `src/okf.rs:123-130` | An index entry pointing at a concept with an OKF finding is not checked | eb8ccdf2 | Code follows the requirement |

## B. Code that nothing reads

| # | Code | Recommendation |
|---|---|---|
| B1 | `src/okf/index.rs:85`, `Bundle.indexes` (`src/okf.rs:133`): the index model | Remove |
| B2 | `src/okf/log.rs:172`: log entry text, `title`, `links` | Remove what no check reads |
| B3 | `src/storage.rs:69` `is_unreadable`: only picks a message's wording | Remove |
| B4 | `src/trust/graph.rs:48` `reach`: internal; `unbuildable` (`:125`) only feeds a message | Keep only what a specified result needs |

## C. Behaviour to specify, keeping the code

Each group would become one or a few requirements, citing the source the behaviour follows where there is one.

- **OKF reading.** Link resolution (`src/okf/link.rs`: relative and root paths, dot segments, fragments and queries,
  schemes refused, percent-decoding, escaping the root, directory links); line endings LF, CRLF and CR, lines counted
  from them, columns in bytes (`src/text.rs`); YAML limits: one document, nesting depth 64, 100,000 nodes, a quoted
  scalar under a tag, a non-string scalar kept as written (`src/okf/frontmatter.rs`); a document with an OKF finding
  left out of the bundle, one with strict findings only kept (`src/okf.rs:198`).
- **Strict readings.** `team:<id>` authors, `usage_window` order and both missing ends, `usage_count` limits (u64,
  i64 through an alias), unique parameter names, executor and attester resources, an unquoted, anchored or tagged
  `okf_version` (`src/okf/concept.rs`, `src/okf/index.rs`).
- **The log.** No frontmatter, an unclosed frontmatter stopping the check, the title rule, prose and code as other
  content, a date with no entries, nested lists, the order compared with the last date in order (`src/okf/log.rs`).
- **The format.** A `###` heading ends an item and a use case's extensions; fields outside an item; the keyword check
  skips footnote definitions and code; an invalid ID takes no part in uniqueness; a UUID fragment of any version and
  case is a reference; the parents of an ID repeated in one document; the first section of a repeated ID as its
  context.
- **Trust.** The wording of refusals; A2 naming a new or dropped dependency; what the term set fingerprint holds
  (documents a term links, reference definitions, the defining document's path, a term linking its own document); a
  document that does not parse; a one-event list form of `verified`; `.emberdeck/record` as a link refused; the mode of
  record files; an upper-case hex fingerprint refused.
- **Code linkage.** `.emberdeck/lock` must be a regular file; the listing independent of file order; an invalid
  configuration stopping the code scan and refusing `confirm <file>`; how paths are written in output; the state,
  kind and document of a flag; findings sorted by path, line and check; a binary file decided by its first 8,000 bytes.
- **Gate and hook.** An empty `session_id` or `cwd` read as absent; a non-boolean `stop_hook_active` read as false;
  the sentence "This is block N of 8"; the reason for a bundle that cannot be evaluated; nothing on standard output
  when `check` exits 2; a bundle path or file path that is not UTF-8 exits 2; a running version that is not SemVer.
- **Install.** The bundle path normalised (`docs/`, `./docs`, `a/../docs`) and `.` refused; tolerance of the marker
  line; a regular file where a directory of an owned path should be; a rewritten file keeping its mode; JSON written
  with two-space indentation and a final newline; an end marker before the start marker; instruction files that are
  not UTF-8; settings members of another JSON type; a block naming no bundle path; the line text of each setting
  (`does`), `"unanswered"`, the reason naming the bundle.
- **Command line.** `--version`, usage on stderr and exit 2 without a command, each command's `--help`.
- **Instructions.** The output of a role does not depend on the bundle's state (`tests/instructions.rs`, a reading of
  cfbbea59).

## D. Surviving mutants

The full `cargo mutants` run after the cleanup missed 48 mutants. 17 changed a specified outcome and are now caught by
new assertions. 31 change only what no Statement fixes:

- **Message words, 26.** `Setting::does` (2), the reasons of settings not applied (`install.rs:1063:56`, `:1095`),
  `ItemKind::name` (2), `sections` (2), `text::quoted` (2), the two wordings of `okf-type` (`concept.rs:371`, 3)
  and of a repeated source id (`:406`), the stricter label on a non-scalar `okf_version` (`index.rs:136`), serde's
  `expecting` (`json.rs:21`, `storage.rs:173`), A2 naming a changed dependency (`trust.rs:124`), `unknown` (2),
  `failed` ("xyzzy"), the exact cause of a record directory that cannot be made (`main.rs:1410`), the hook reason
  for a bundle without concept documents and the counts that are zero (`gate.rs:414-428`, 4).
- **Nothing observable, 3.** `Child.source` (`markdown.rs:485`); the flag's `document` path (`lib.rs:271`);
  unreserved characters left unencoded in a fix hint (`link.rs:38`).
- **Behaviour, 2.** A byte order mark before `---` in `index.md` and `log.md` (`frontmatter.rs:46`); the finding for
  a field outside an item (`document.rs:690`, `stray`).
