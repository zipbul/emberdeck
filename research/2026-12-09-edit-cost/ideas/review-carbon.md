# Review of Sketch Store Proposal ([final-sketch-store.md](file:///home/revil/projects/zipbul/emberdeck-handoff/edit-cost/ideas/final-sketch-store.md))

## 1. Summary Check Against Requirements 1–9

| Req | Requirement | Status | Summary |
|---|---|---|---|
| **1** | No search tool (`grep`, `rg`, `find`, `git grep`, etc.) or document trace leads an agent through sketch content | **Fails** | `[Measured]` `XOR 0xFF + zlib` leaks plaintext in DEFLATE stored blocks whenever binary/arbitrary input (Req 5) holds `0xFF`-inverted ASCII (`grep`, `git grep`, `git grep -a`, `strings` all match). `[Judgment]` Citing `emberdeck:sketch:<id>` in documents forces confirming agents ([confirmation.md](file:///home/revil/projects/zipbul/emberdeck/src/instructions/norm/confirmation.md#L13)) to read sketch content and exposes titles/URIs in footnotes; redirecting `$XDG_CACHE_HOME` inside a sandboxed workspace exposes a plaintext full-text index. |
| **2** | Survives Git history rewrites (`rebase`, `squash`, `force push`) | **Partial** | `[Judgment]` Committed files survive history rewrites on one branch, **but** `[Measured]` `emberdeck sketch pack` causes binary `CONFLICT (rename/rename)` failures during `git merge` and `git rebase` across branches, where `--ours`/`--theirs` silently drops packed sketches. |
| **3** | Record shows which documents or items a sketch concerned | **Partial** | `[Judgment]` Revisions can store `related documents` and `related items`, but `update` does not specify snapshot vs. delta semantics, document paths are not normalized to bundle-relative form, and moved/renamed documents break `list --for <doc>`. |
| **4** | Every person and every copy sees the same record | **Fails** | `[Measured]` Repositories using `docs/** eol=lf` in `.gitattributes` (the candidate named in [enforcement.md](file:///home/revil/projects/zipbul/emberdeck/docs/delivery/enforcement.md#L547-L550)) permanently corrupt `100%` (`20/20`) of zlib objects containing `0x0D 0x0A`. `[Judgment]` Design 5's additive-only cache (*"reading only objects not yet seen"*) retains phantom sketches and heads after `git switch` / `reset` / `rebase`. |
| **5** | Anything may be a sketch (idea, discussion, junk, trace, binary data) | **Fails** | `[Measured]` Binary inputs containing `0xFF`-inverted ASCII leak plaintext (Req 1). `[Judgment]` Binary sketches have no lossless export (`export <id> --okf` targets UTF-8 Markdown per [SPEC.md](file:///home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md#L155)), `show <id>` dumps raw binary to stdout, and chunks in the untyped `objects/` pool can collide with revision parsing. |
| **6** | File-based feature for any product and user; independent of Git workflows | **Fails** | `[Judgment]` Hardcodes `docs/` instead of `--bundle <dir>`; saving a sketch before creating `docs/project.md` creates `docs/` and triggers 3 blocking `format-bundle` findings in `emberdeck hook stop`; `$XDG_CACHE_HOME` fails in Codex/Claude Code sandboxes (`EPERM`) and is unset/non-standard on macOS and Windows. |
| **7** | No limit from the number or size of sketches | **Fails** | `[Judgment]` Design 4 writes all objects/folded packs into *one pack file* with no size cap, failing GitHub's 100 MiB file limit; Design 7 forces `emberdeck check` (and every Stop hook) to decompress and hash *every* historical byte ($O(\text{total bytes})$) with no decompression-bomb cap (`CWE-400`); cold-cache scans must decompress multi-gigabyte binary chunks to find revisions. |
| **8** | Reached only through emberdeck | **Holds (with fix)** | `[Measured]` Content is unreadable directly on disk except for the stored-block leak in Defect 1 and `file` identifying raw `zlib compressed data`. |
| **9** | A sketch can be updated again and again | **Partial** | `[Judgment]` Append-only revision DAG supports repeated updates, but `emberdeck sketch merge <id>` takes no content or metadata arguments to resolve two divergent heads, multi-head behavior on `update`/`export`/`list --status` is undefined, and mutable `emberdeck:sketch:<id>` citations break document confirmations after updates. |

---

## 2. Defects, Failing Cases, and Fixes

### Defect 1 — `XOR 0xFF` before `zlib` leaks plaintext in DEFLATE stored blocks on binary data (`[Measured]`)
- **Violates**: Requirement 1, Requirement 5, and Design 1's claim ([final-sketch-store.md](file:///home/revil/projects/zipbul/emberdeck-handoff/edit-cost/ideas/final-sketch-store.md#L22-L24)): *"each byte XOR 0xFF and then compressed as a zlib stream (no gzip header), so no stored block can carry the original text"*.
- **Measured test**:
  - For plain UTF-8 text (`UNIQUE_SKETCH_SECRET_TOKEN_99421...`), `XOR 0xFF + zlib` produced no matches under `grep -rn`, `grep -rna`, `rg -uuu -a -z`, or `zgrep -rn`.
  - However, `XOR 0xFF` is self-inverse (`(b ^ 0xFF) ^ 0xFF == b`). Under Requirement 5 (*"junk, a trace, binary data"*), we created a 4 KiB binary payload containing incompressible random bytes surrounding `0xFF`-inverted ASCII (`b ^ 0xFF` of `LEAKED_STORED_BLOCK_PLAINTEXT_MARKER`) and encoded it with `XOR 0xFF + zlib`. `XOR 0xFF` restored the plain ASCII bytes and `zlib` wrote them verbatim into an uncompressed DEFLATE stored block (`BTYPE=00`):
    - `grep -rn LEAKED_STORED_BLOCK .` → **exit 0** (`binary file ./docs/.emberdeck/sketches/objects/70/e3bfd4... matches`)
    - `git grep LEAKED_STORED_BLOCK` → **exit 0**
    - `git grep -a LEAKED_STORED_BLOCK` → **exit 0** (prints `LEAKED_STORED_BLOCK_PLAINTEXT_MARKER`)
    - `strings docs/.emberdeck/sketches/objects/70/e3bfd4...` → **exit 0** (prints `9LEAKED_STORED_BLOCK_PLAINTEXT_MARKER`)
    - `file docs/.emberdeck/sketches/objects/2d/2c30ab...` → identifies every object as `zlib compressed data` (`0x78 0x9c` header).
- **Failing case**: Saving any binary dump, memory/packet trace, test fixture, or archive that contains `0xFF`-masked strings alongside high-entropy bytes causes `grep` and `git grep` in the repository to surface sketch content.
- **Fix**: Compress *first* (`zlib`), then XOR the compressed stream with a deterministic pseudorandom keystream `SHA-256("emberdeck-sketch-v1" || object_sha256 || block_counter_u64_le)` (using `sha2`, already in [Cargo.toml](file:///home/revil/projects/zipbul/emberdeck/Cargo.toml#L17)), preceded by a 6-byte magic header containing a NUL byte (`b"EDSK\x00\x01"`). `[Measured]`: Tested on an adversarial binary payload containing both plain ASCII and `0xFF`-inverted ASCII surrounded by random bytes; `grep -rna`, `rg -uuu -a -z`, and `strings` returned zero matches, and `file` reported opaque `data`.

---

### Defect 2 — Packing across two Git branches triggers binary `CONFLICT (rename/rename)` (`[Measured]`)
- **Violates**: Requirement 2, Requirement 4, and Design 4's claim ([final-sketch-store.md](file:///home/revil/projects/zipbul/emberdeck-handoff/edit-cost/ideas/final-sketch-store.md#L34-L36)): *"Packs from two branches can coexist: an object found in two packs is the same object. A later pack may fold earlier packs."*
- **Measured test**: Tested real `git merge` across two branches `branchA` and `branchB` in three scenarios:
  1. **Two branches folding an earlier pack (concatenated zlib objects)**: Both branches folded `pack-000.pack` plus their own new sketch into `pack-AAA.pack` and `pack-BBB.pack`. `git merge branchA` failed (`rc=1`):
     `CONFLICT (rename/rename): docs/.emberdeck/sketches/packs/pack-000.pack renamed to .../pack-BBB.pack in HEAD and to .../pack-AAA.pack in branchA.`
  2. **Two branches folding an earlier pack (single-stream `XOR 0xFF + zlib`)**: Failed (`rc=1`) with the exact same binary `CONFLICT (rename/rename)`.
  3. **First pack ever (no prior pack to fold)**: `main` held one 100 KB loose binary chunk + 10 small chunks; `branchA` and `branchB` each added one small note and ran `pack` (removing the loose files and writing `pack-first-A.pack` and `pack-first-B.pack`). Git's `ort` similarity rename detector (`>50%` byte overlap) matched the deleted 100 KB loose chunk to both new pack files and failed `git merge` (`rc=1`) with `CONFLICT (rename/rename): docs/.emberdeck/sketches/objects/ac/31dd9d... renamed to .../pack-first-B.pack in HEAD and to .../pack-first-A.pack in branchA`.
- **Failing case**: Two developers or agent worktrees pass the loose-object threshold on separate branches and merge or rebase. Git halts on a binary rename conflict; resolving with `--ours` or `--theirs` permanently destroys the other branch's new sketches because their loose files were already deleted.
- **Fix**: Delete Design 4 (`Packs` and `emberdeck sketch pack`). Immutable content-addressed loose files never delete or rename committed paths, so two branches always merge and rebase cleanly with zero conflicts.

---

### Defect 3 — `emberdeck sketch pack` multiplies `.git` size up to `3.91×`, breaks random access, and hits GitHub's 100 MiB file limit (`[Measured]` + `[Judgment]`)
- **Violates**: Requirement 7 and Known Limits' claim ([final-sketch-store.md](file:///home/revil/projects/zipbul/emberdeck-handoff/edit-cost/ideas/final-sketch-store.md#L52)): *"The repository grows by every byte ever stored; packs and chunk reuse reduce it, nothing removes it."*
- **Measured test**: Simulated 5 rounds of committing 200 loose ~4 KiB objects (~2.34 MiB total compressed) in a Git repository and measured `.git/objects` before and after `git gc`:
  - **Loose objects only (never running `pack`)**: working tree `2,341.4 KiB`, `.git/objects` after `git gc` = **`2,525.9 KiB` (`1.00×`)**.
  - **`pack` without folding earlier packs**: `.git/objects` after `git gc` = **`4,976.6 KiB` (`1.97×`)**.
  - **`pack` folding earlier packs (concatenated zlib streams)**: `.git/objects` before `gc` = `9,617.2 KiB`, after `git gc` = **`4,984.1 KiB` (`1.97×`)**.
  - **`pack` folding earlier packs (single-stream `XOR 0xFF + zlib`, literal *"in the same encoding"*)**: `.git/objects` after `git gc` = **`9,877.6 KiB` (`3.91×` after 5 packs — quadratic $O(P \cdot N)$ bloat)**.
  Because Git history retains every committed loose blob and every superseded pack blob, and Git's `xdelta` cannot delta one multi-megabyte pack blob against thousands of deleted small blobs (or against a re-compressed single-stream pack whose dictionary shifted), `emberdeck sketch pack` *increases* repository size by `2×` to $O(P \cdot N)$.
- **Additional `[Judgment]` failures in Design 4**:
  1. **100 MiB single-file limit (Fails Req 7)**: Writing all objects / folded packs into *one pack file* has no upper size bound; once sketches exceed 100 MiB, GitHub rejects `git push`.
  2. **No random access**: Encoding an entire pack *"in the same encoding"* (one `XOR 0xFF + zlib` stream) prevents seeking to an object offset from the TOC; reading one 250-byte revision requires decompressing the entire pack.
  3. **Concurrency race**: Design 4 unlinks loose files without taking `.emberdeck/lock` ([storage.rs](file:///home/revil/projects/zipbul/emberdeck/src/storage.rs#L20)), racing with concurrent `save`/`update`/`check` runs (`ENOENT`).
- **Fix**: Remove Design 4 (`Packs` and `pack`) completely; rely on Git's own `.git/objects/pack/` for repository compression.

---

### Defect 4 — `.gitattributes` `eol=lf` permanently corrupts binary sketch objects (`[Measured]`)
- **Violates**: Requirement 4, Requirement 6.
- **Measured test**:
  - Across 30,000 `XOR 0xFF + zlib` text chunks (5 B to 2,000 B), `git clone -c core.autocrlf=true` and `* text=auto` corrupted `0/30,000` objects because DEFLATE output contained enough control bytes (`0x00` or `0x01..0x1f`) to trigger Git's `convert_is_binary` heuristic.
  - However, `31/5,000` (`0.62%`) of 512 B objects (and `>63%` of 64 KiB objects, `~100%` of `>=1 MiB` objects) contain the 2-byte sequence `0x0D 0x0A` (`\r\n`) in their compressed stream. When `.gitattributes` contains `docs/** eol=lf` (which in Git implies `text` unconditionally, bypassing `convert_is_binary`—and is **the exact attribute candidate proposed in emberdeck's own [enforcement.md](file:///home/revil/projects/zipbul/emberdeck/docs/delivery/enforcement.md#L547-L550)**), `git add` + `git commit` converted `0x0D 0x0A` to `0x0A`, **permanently corrupting `20/20` (`100%`) of those objects in the Git object database** so every clone failed `zlib` decompression.
- **Failing case**: A repository adopts `docs/** eol=lf` (or `* eol=lf`) to protect document fingerprints ([enforcement.md](file:///home/revil/projects/zipbul/emberdeck/docs/delivery/enforcement.md#L542-L551)) and commits ~200 sketch chunks or one >100 KiB sketch; compressed objects containing `0x0D 0x0A` break `emberdeck check` on every machine.
- **Fix**: Have emberdeck automatically write `<bundle>/.emberdeck/sketches/.gitattributes` containing `* binary` whenever creating the sketch directory (`[Measured]`: `30/30` `0x0D 0x0A`-bearing objects survived `git commit` and `git clone -c core.autocrlf=true` under a root `docs/** eol=lf`), and start every object with the NUL-bearing header `b"EDSK\x00\x01"`.

---

### Defect 5 — Untyped shared `objects/` pool allows chunk/revision spoofing, cross-sketch head erasure, and $O(\text{total bytes})$ cold scans (`[Judgment]` + `[Measured]`)
- **Violates**: Requirement 5, Requirement 7, Design 3, Design 7.
- **Analysis (`[Judgment]`)**: Design 1 names chunks by the raw *"SHA-256 of its plain bytes, under `objects/<first two hex>/<rest>`"*, and Design 2 stores revisions as *"one small object of the same encoding"* in the same store without a Git-style object-type header (`blob`/`revision`) or separate directory.
- **Failing cases**:
  1. **Chunk misparsed as revision (Fails Req 5)**: A user saves a sketch containing a JSON fixture or discussion example of a revision object (fitting in one chunk). When `emberdeck check` or cache rebuild scans `objects/`, that data chunk parses as a revision. If its example chunk hashes do not exist, Design 7 (*"every revision names only existing objects"*) fails `emberdeck check` and blocks every turn via `emberdeck hook stop`; if they do exist, it injects a phantom sketch or head.
  2. **Cross-sketch parent link erases heads**: Design 3 defines a sketch's heads as *"its revisions that no other revision names as previous"*, while Design 7 checks only *"that every revision names only existing objects"*. If revision $R_2$ of sketch $B$ lists head revision $R_1$ of sketch $A$ (or a chunk hash!) in `previous`, `emberdeck check` passes because $R_1$ exists, yet $R_1$ ceases to be unreferenced—leaving sketch $A$ with **zero heads** so it vanishes from `list` and `show`. Conversely, listing a revision hash in `chunks` splices internal revision bytes into sketch content.
  3. **Full-store decompression on CI / cold cache (Fails Req 7)**: On CI ([emberdeck.yml](file:///home/revil/projects/zipbul/emberdeck/src/install/emberdeck.yml) runs `emberdeck check --strict` with an empty cache), discovering which sketches exist or rebuilding metadata requires reading and decompressing every gigabyte of binary data chunks just to tell revisions from chunks.
- **Fix**: Separate namespaces and hash domains:
  - Store revisions at `<bundle>/.emberdeck/sketches/revisions/<sketch-uuid>/<rev-sha256>` (hashed over `"revision\0" || canonical_bytes`).
  - Store content blobs at `<bundle>/.emberdeck/sketches/blobs/<first-2-hex>/<rest>` (hashed over `"blob\0" || plain_bytes`).
  - In `emberdeck check`, require every `previous` hash of a revision in `revisions/<id>/` to exist in **the same** `revisions/<id>/` directory, and every content hash to exist in `blobs/`. `[Measured]`: Separating `revisions/<id>/` reduces cited-sketch lookup to `0.006 ms`, `show <id>` to `0.07 ms`, and `list` over 3,000 revisions to `39.2 ms` (in Python) while reading `0` bytes of `blobs/`.

---

### Defect 6 — Design 7 contradicts Design 8, turns `emberdeck check` / `hook stop` into an $O(\text{all bytes})$ + `CWE-400` bottleneck, and breaks confirmation via mutable `emberdeck:sketch:<id>` citations (`[Judgment]` + `[Measured]`)
- **Violates**: Requirement 1, Requirement 7, Requirement 9, and internal consistency between Design 7 and Design 8.
- **Failing cases**:
  1. **Design 7 vs. Design 8 contradiction**: Design 8 ([final-sketch-store.md](file:///home/revil/projects/zipbul/emberdeck-handoff/edit-cost/ideas/final-sketch-store.md#L46-L48)) claims *"Reading the bundle … never enter[s] the sketch store; only the sketch commands do"*, whereas Design 7 ([final-sketch-store.md](file:///home/revil/projects/zipbul/emberdeck-handoff/edit-cost/ideas/final-sketch-store.md#L43-L45)) requires `emberdeck check` to verify every sketch object, revision, and cited sketch.
  2. **Stop-hook timeout & `CWE-400` decompression bomb (Fails Req 7)**: `emberdeck check` currently runs in `0.05 s` ([enforcement.md](file:///home/revil/projects/zipbul/emberdeck/docs/delivery/enforcement.md#L482)), executes 2–3 times per document edit ([writer.md](file:///home/revil/projects/zipbul/emberdeck/src/instructions/writer.md#L19-L31)), and runs at every turn end in `emberdeck hook stop` (60 s timeout). Decompressing and SHA-256-hashing *every* historical sketch blob on every `emberdeck check` scales linearly with all historical trace/binary data ever saved (`[Measured]`: even in-memory C `libz` + OpenSSL SHA-256 without disk I/O or pure-Rust `miniz_oxide`/`sha2` overhead takes `7.4 s` per 10 GiB; cold disk I/O + pure-Rust hashing over tens of gigabytes breaches interactive and hook budgets). Moreover, Design 7 sets no decompressed-size bound when decoding zlib streams, allowing a 1 MiB DEFLATE bomb to allocate GiBs of RAM (`CWE-400`, which [okf-conformance.md](file:///home/revil/projects/zipbul/emberdeck/docs/validation/okf-conformance.md#L134-L136) explicitly prevents for YAML).
  3. **Document citation breaks Req 1 and confirmation soundness**: Under [confirmation.md](file:///home/revil/projects/zipbul/emberdeck/src/instructions/norm/confirmation.md#L13), a confirming agent MUST read every cited source (*"every claim that cites a source is supported by it, as read at confirmation"*). Citing `emberdeck:sketch:<id>` forces agents reviewing documents directly into reading sketch content (**violating Req 1**), prints the sketch title and URI in document footnotes ([format-checks.md](file:///home/revil/projects/zipbul/emberdeck/docs/validation/format-checks.md#L137-L143)), and points to a **mutable** sketch ID (Req 9) whose content or head count can change after confirmation without invalidating the document's record ([trust.md](file:///home/revil/projects/zipbul/emberdeck/docs/trust/trust.md#L60-L63)).
- **Fix**:
  - Keep sketches uncited by format documents (when a sketch is adopted into product decisions, export/promote the settled decision record, OR if citing sketches is kept, require an immutable revision pin `emberdeck:sketch:<id>@<rev-hash>` and explicitly specify confirmation semantics).
  - Cap every zlib decompression stream at a fixed `MAX_BLOB_BYTES` (e.g., `4 MiB` per blob segment) to eliminate `CWE-400`.
  - Have `emberdeck check` decode and hash only `revisions/` headers plus `stat()` existence of referenced `blobs/` ($O(\text{revisions})$, milliseconds regardless of blob byte volume); put full blob hash scrubbing in `emberdeck sketch check` and verify-on-read in `show`/`export`.

---

### Defect 7 — Saving a sketch before a bundle exists breaks `emberdeck hook stop`, and hardcoding `docs/` breaks `--bundle` (`[Judgment]`)
- **Violates**: Requirement 6.
- **Failing cases**:
  1. **Pre-bundle Stop-hook block**: Before specification documents are written, `docs/` does not exist, and `emberdeck hook stop` passes turns via [enforcement.md](file:///home/revil/projects/zipbul/emberdeck/docs/delivery/enforcement.md#L288-L291) (`5e79890c`, *Pass while no bundle exists*, checked in [main.rs](file:///home/revil/projects/zipbul/emberdeck/src/main.rs#L230-L236) by `symlink_metadata(bundle)` returning `NotFound`). Running `emberdeck sketch save` during initial product discovery creates `docs/.emberdeck/sketches/`, so `docs/` now exists with zero `.md` files. At the end of that turn, `emberdeck hook stop` evaluates `docs/` and **blocks the agent up to 8 times** with 3 `format-bundle` findings (`index.md`, `log.md`, `project.md` missing in [structure.rs](file:///home/revil/projects/zipbul/emberdeck/src/format/structure.rs#L26-L36)).
  2. **Custom bundle paths**: Line 18 hardcodes `docs/.emberdeck/sketches/` and Design 6 omits `--bundle <dir>` from all `sketch` subcommands, breaking repositories configured with `emberdeck install --bundle <dir>`.
- **Fix**: Store sketches under `<bundle>/.emberdeck/sketches/`, accept `--bundle <dir>` (default `docs`) on all `emberdeck sketch` commands, and treat a bundle directory containing no `.md` files and no `.emberdeck` entries other than `sketches` (and `lock`) as an unwritten bundle in `emberdeck hook stop`.

---

### Defect 8 — `$XDG_CACHE_HOME/emberdeck/<repository>/` serves phantom sketches on branch switches, fails in agent sandboxes, and lacks OS portability (`[Judgment]`)
- **Violates**: Requirement 1, Requirement 4, Requirement 6.
- **Failing cases**:
  1. **Stale phantom heads across branch switches (Fails Req 4)**: Design 5 ([final-sketch-store.md](file:///home/revil/projects/zipbul/emberdeck-handoff/edit-cost/ideas/final-sketch-store.md#L37-L39)) updates the cache *"by reading only objects not yet seen"*. After saving or updating sketches on branch `topic` and running `git switch main` (or `git reset --hard`), no new objects appear, so the cache never purges `topic`'s objects: `list` and `find` return sketches and heads that do not exist on `main`, and `show` errors on missing chunk files.
  2. **Sandbox `EPERM` & workspace leak (Fails Req 1 & Req 6)**: Emberdeck's primary agents are Claude Code and Codex ([project.md](file:///home/revil/projects/zipbul/emberdeck/docs/project.md#L45)). Codex's default `workspace-write` sandbox denies writes to `~/.cache`. If cache failure is fatal, `sketch` commands fail in sandboxes; if a user/CI sets `XDG_CACHE_HOME=$PWD/.cache` to stay inside the writable workspace, the plaintext full-text index is written inside the repository where `grep` and `rg -uu` surface all sketch text (**violating Req 1**).
  3. **OS & worktree collisions**: `$XDG_CACHE_HOME` is unset by default on Linux and non-standard on macOS/Windows, and `<repository>` is undefined without Git (Req 6), colliding across same-named directories or `git worktree` checkouts and racing under concurrent subagents without locking.
- **Fix**: Delete Design 5 (the external cache and full-text index) entirely. With `revisions/` separated from `blobs/` (Defect 5), on-the-fly reading requires zero persistent cache (see §3 below).

---

### Defect 9 — No lossless export for binary sketches, unsafe binary `show`, and incomplete CLI contracts (`merge`, `--by`, snapshot semantics, paths) (`[Judgment]`)
- **Violates**: Requirement 3, Requirement 5, Requirement 9.
- **Failing cases**:
  1. **Binary sketches have no way out (Fails Req 5 & Known Limit 3)**: Known Limit 3 states *"`export` is the way out"*, yet Design 6 offers only `export <id> --okf` (*"writes a sketch as an OKF document"*). OKF v0.2 §4 ([SPEC.md](file:///home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md#L155)) defines every concept document as a **UTF-8 Markdown file**, which cannot natively represent raw binary files (PNG, PDF, `.tar.gz`, binary traces), while `show <id>` printing metadata + raw binary bytes to stdout corrupts both terminals/agent streams and file redirection.
  2. **`merge <id>` cannot resolve conflicting heads (Fails Req 9)**: Design 6 specifies `emberdeck sketch merge <id>` with no input flags. Because Requirement 8 forbids direct file editing, when two heads differ in content (including binary data) or metadata (`status`, `title`, `conclusion`), `merge <id>` has no input for the merged payload or metadata. Multi-head behavior for `update`, `export`, and `list --status` is likewise undefined.
  3. **Missing actor arguments, revision field inheritance, and path normalization (Fails Req 3)**:
     - Design 2 records `actor` in every revision, but Design 6 omits `--by <actor>` and `--by-human <id>` (breaking emberdeck's actor consent enforcement in [enforcement.md](file:///home/revil/projects/zipbul/emberdeck/docs/delivery/enforcement.md#L488-L500)).
     - Design 2 does not specify canonical serialization (needed for deterministic SHA-256 revision IDs and schema versioning, cf. [storage.rs](file:///home/revil/projects/zipbul/emberdeck/src/storage.rs#L103-L127)) or that an `update` revision carries a full metadata snapshot (inheriting unchanged fields from its parent so `related documents`/`items` are not dropped).
     - `related documents` paths are not specified as normalized bundle-relative paths resolved from `cwd` (cf. [declarations.md](file:///home/revil/projects/zipbul/emberdeck/docs/code-linkage/declarations.md#L292-L298)), so `list --for docs/project.md` vs. `list --for project.md` mismatches across working directories.
- **Fix**:
  - Make `emberdeck sketch export <id> [-o <path>]` export exact raw payload bytes by default, reserving `--okf` for UTF-8 sketches (or emitting an OKF `.md` file alongside the raw asset file linked via `resource`).
  - Make `show <id> [--rev <rev-hash>]` print JSON/structured metadata plus UTF-8 body text, and for non-UTF-8/binary content print metadata, byte size, media type, and blob hash without dumping raw binary to stdout.
  - Give `save`, `update`, and `merge` explicit inputs (`--file <path>` or stdin, `--by <actor>` / `--by-human <id>`, metadata flags, and `--take <rev-hash>` shortcut on `merge`); refuse `update` and `export` (without `--rev`) when `>1` head exists; store full metadata snapshots in canonical JSON with a `schema` integer and bundle-relative document paths.

---

### Defect 10 — Unneeded parts (Rolling-hash CDC, Packs, `$XDG_CACHE_HOME` index) fight `ENGINEERING.md` D6/D12 mutation testing (`[Measured]` + `[Judgment]`)
- **Unneeded parts**:
  1. **Packs (`Design 4`)**: Harmful in Git (`1.97×–3.91×` `.git` bloat, binary `rename/rename` merge conflicts, >100 MiB push failures).
  2. **Rolling-hash CDC (`Design 1`)**: `[Measured]` Across 50 Markdown sketches (~15 KiB each, 10 updates each = 550 revisions), 4 KiB rolling-hash CDC saved only `17.7%` (`2,287.3 KiB` vs. `2,780.1 KiB` whole-blob) while creating **`43%` more loose files** (`1,429` vs. `1,000`), because small chunks lose cross-chunk `zlib` dictionary compression (and at restic/borg's 512 KiB–8 MiB target sizes, every normal sketch is 1 chunk anyway). Splitting only at fixed **4 MiB** boundaries (10 lines of slice arithmetic) caps every file well below GitHub's 100 MiB limit, deduplicates identical payloads across metadata updates, and deduplicates unchanged 4 MiB prefix blocks of appended trace logs without a rolling-hash state machine.
  3. **`$XDG_CACHE_HOME` full-text/head cache (`Design 5`)**: `[Measured]` Even in interpreted Python (compiled Rust is 5–15× faster), with `revisions/<sketch-id>/` separated from `blobs/`, cacheless `show <id>` took **`0.07 ms`**, cacheless `list` across 1,000 sketches (3,000 revisions) took **`39.2 ms`**, and cacheless `find <words>` decompressing and scanning 1,000 text sketches (`15 MB`) on the fly took **`22.6 ms`** (skipping binary media-type blobs).
- **Engineering conflict (`[Judgment]`)**: Under [ENGINEERING.md](file:///home/revil/projects/zipbul/emberdeck/ENGINEERING.md#L17-L44) **D6** (*no missed mutants in `cargo mutants`*) and **D12** (*tests assert only observable outcomes specified by a requirement Statement; internal design stays out of requirements per [project.md](file:///home/revil/projects/zipbul/emberdeck/docs/project.md#L168-L177)*), rolling-hash polynomial cut-points, pack thresholds/folding heuristics, and invisible `$XDG_CACHE_HOME` cache hit/miss branches produce identical observable CLI output when mutated—creating unkillable mutants unless internal algorithms are improperly written into product specification requirements.

---

## 3. Simpler Design Meeting All Requirements 1–9

Everything lives under `<bundle>/.emberdeck/sketches/` with `<bundle>/.emberdeck/sketches/.gitattributes` containing `* binary`:

1. **Object encoding**: `b"EDSK\x00\x01"` (6-byte header; NUL at byte 4 forces binary classification everywhere) followed by `zlib(plain_bytes)` XORed with `SHA-256("emberdeck-sketch-v1" || domain_sha256 || counter_u64_le)` (zero new cryptographic dependencies; `flate2` with pure-Rust `miniz_oxide` is the only crate addition to [Cargo.toml](file:///home/revil/projects/zipbul/emberdeck/Cargo.toml#L9-L20)). Decoding enforces an uncompressed ceiling of `4 MiB` per object (`CWE-400`).
2. **Two directories, no packs, no CDC, no external cache**:
   - `blobs/<first-2-hex>/<rest>`: content sliced at fixed `4 MiB` boundaries, named by `SHA-256("blob\0" || slice_bytes)`. Most sketches are 1 blob; huge binary traces split deterministically into $\le 4\text{ MiB}$ files.
   - `revisions/<sketch-uuid>/<rev-sha256>`: canonical JSON revision snapshot named by `SHA-256("revision\0" || json_bytes)`, holding `schema`, `sketch`, `previous` (hashes in the same `revisions/<sketch-uuid>/` directory), `at`, `by`, `blobs` (ordered list of blob hashes), `size`, `utf8` (boolean), and optional snapshot fields (`title`, `media_type`, `status`, `conclusion`, `reason`, `reopen_if`, bundle-relative `documents`, `items`).
3. **Operations**:
   - **Heads**: revisions in `revisions/<sketch-uuid>/` not named in `previous` by any sibling revision in that directory.
   - **`list` / `show` / `find`**: `list` reads only `revisions/*/*` (never `blobs/`); `show <id>` reads only `revisions/<id>/*` and head `blobs` (printing metadata only, not raw bytes, when `utf8 == false`); `find <words>` scans revision metadata plus `blobs` of heads where `utf8 == true` directly in memory.
   - **`export`**: `export <id> [-o <path>]` writes exact raw bytes; `export <id> --okf` exports UTF-8 sketches as OKF.
   - **`check` & `hook stop`**: `emberdeck check` verifies all `revisions/*/*` decode, match their hashes, reference same-sketch parents and existing `blobs/` files (`stat()`), and `emberdeck hook stop` continues to pass pre-bundle repositories whose `<bundle>` holds only `.emberdeck/sketches`. `emberdeck sketch check` additionally verifies every blob's decompressed SHA-256.

---

## 4. Verdict: **Accept with the listed fixes**

- **Why not accept as is**: As written, the proposal fails **Requirement 1** on binary data (`[Measured]` stored-block plaintext leak) and on document confirmation traces, fails **Requirement 2 / 4** when two branches run `pack` (`[Measured]` binary `CONFLICT (rename/rename)`) or when `.gitattributes` uses `docs/** eol=lf` (`[Measured]` `100%` corruption of `0x0D 0x0A`-bearing objects) or when switching branches under the additive XDG cache, fails **Requirement 5** by providing no lossless binary export, fails **Requirement 6** in pre-bundle repositories (`hook stop` blocks) and agent sandboxes (`$XDG_CACHE_HOME`), fails **Requirement 7** via unbounded single pack files (>100 MiB) and $O(\text{all bytes})$ `emberdeck check` runs without a `CWE-400` cap, and makes **two empirically false claims** about `Packs` (`[Measured]`: packing grows `.git/objects` by `1.97×–3.91×` rather than reducing it, and packs across branches do not coexist cleanly in Git merges).
- **Why accept with the listed fixes (rather than reject)**: The proposal's core architectural choice—storing sketches in-tree under `<bundle>/.emberdeck/sketches/` as immutable, whitened-and-compressed content-addressed files linked by a per-sketch append-only revision DAG with unindexed multi-head merges—is sound and uniquely satisfies Requirements 1–9 without Git-ref workflows or conflict-prone shared index files. Applying Fixes 1–10 removes three entire subsystems (rolling-hash CDC, Packs, and the `$XDG_CACHE_HOME` index), eliminates every measured failure, and aligns cleanly with emberdeck's existing verification, hook, and mutation-testing rules.
