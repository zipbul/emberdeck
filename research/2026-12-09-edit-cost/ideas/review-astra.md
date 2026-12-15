The [proposal](</home/revil/projects/zipbul/emberdeck-handoff/edit-cost/ideas/final-sketch-store.md>) does not satisfy its requirements as written. Its useful core is immutable revisions with stable sketch IDs, explicit ancestry, and disposable caches. The main problems are stronger guarantees than the storage can provide, incorrect cache maintenance, incomplete retrieval semantics, and storage complexity that does not establish unlimited scale.

I distinguish **Measured** results, **Analysis** of the proposal and documented behavior, and **Judgment** about design choices.

| Requirement | Assessment |
|---|---|
| 1. No search surfaces sketches | **Fails.** The proposed encoding can contain original text; arbitrary tools can decode it. |
| 2. Survives any Git rewrite | **Fails.** Rewrites can remove the files that constitute the only authoritative record. |
| 3. Records affected documents/items | **Incomplete.** Associations are optional, and document identity across moves is unresolved. |
| 4. Everyone sees the same record | **Fails literally.** Copies can diverge; additionally, the cache algorithm can produce different views of identical files. |
| 5. Anything can be a sketch | **Partial.** Byte storage works, but binary search, display, merge, and export are unspecified. |
| 6. File-based and independent of Git workflows | **Partial.** Local storage can work without Git; sharing, retention, bundle location, and cache identity need clarification. |
| 7. No number or size limit | **Not established.** Flat manifests, potentially unbounded packs, and whole-history scans introduce growing resource requirements. |
| 8. Access only through emberdeck | **Fails as an enforced guarantee.** The encoding is publicly reversible, caches may expose text, and export explicitly permits outside access. |
| 9. Repeated updates | **Partial.** The revision structure supports updates, but concurrent updates, merge choices, and historical retrieval need definition. |

**What I tested**

The filesystem was read-only. Tests used Python and anonymous in-memory files; no repository or proposal files were changed. Installed versions were zlib 1.3, Git 2.43.0, ripgrep 16.0.0, GNU grep 3.11, and GNU find 4.9.0.

| Test | Measured result |
|---|---|
| XOR-then-zlib encoding | A 65,536-byte binary fixture encoded to 65,562 bytes and still contained `SKETCH_CONTENT_7c82` literally, at offset 207. |
| Search of that encoded fixture | `grep -aFo`, `rg -a -o -F`, and `find … -exec grep …` printed the marker. `grep -lF` and `rg -lF` also reported the file. |
| Reversibility | Decompressing and XORing recovered the exact input. |
| Gzip distinction | A gzip decoder rejected the zlib stream. That narrow claim holds; it does not establish search isolation. |
| Same plaintext, different encoding | Compressing the same 13,000 bytes at levels 1, 6, and 9 produced different stored bytes, of lengths 121, 65, and 65. |
| Git file merge | `git merge-file -p` refused the differing binary encodings with “Cannot merge binary files.” |
| Git text conversion | With an illustrative `* text` attribute, `git hash-object --path … --stdin` produced a different hash from `--no-filters` for an encoded object containing CRLF. |
| Flat revision manifest | An illustrative JSON revision containing one million SHA-256 hex chunk references occupied 67,000,073 bytes, or 38,012,827 bytes after the proposed encoding. |
| Cache maintenance model | Applying the proposal’s unseen-objects-only rule across a checkout reversal retained the newer head; rebuilding from the older checkout produced the older head. This tested the algorithm described, not an implementation. |
| Shared text index | Git merged non-overlapping additions cleanly; concurrent additions at the same append position conflicted. |

The encoding fixture used deterministic random bytes with seed `314159`, with the marker inserted at offset 100 and its bytewise complement at offset 200. Compression preserved the complemented region as literal bytes after inversion. This tests the proposed codec; no chunker implementation or chunk-size parameters exist to test.

I did **not** execute complete rebase, squash, or force-push scenarios. Procfs-backed fixtures also did not provide a usable regular tracked-file test for `git grep`; I do not claim that tool was successfully tested against the encoded fixture.

The defects and fixes follow.

1. **The encoding’s central guarantee is false. — Measured; requirements 1 and 5**

   Design §1 says no stored block can carry original text. The binary fixture above disproves that. Binary sketches are explicitly permitted, so this is within scope. Compression output also has no general rule excluding plaintext substrings.

   **Failing case:** A binary sketch contains both a text marker and its complement. The stored object exposes that marker to ordinary searches.

   **Fix:** Remove the guarantee. Define isolation through the supported traversal and search interfaces. Neither changing the XOR constant nor choosing another general-purpose compression format establishes the stated guarantee.

2. **“Any tool” and “only through emberdeck” cannot be enforced by this local format. — Analysis; requirements 1 and 8**

   Anyone with the files can run the two-step decoder. An agent can do the same while tracing a source. File enumeration can discover the store regardless of whether its bytes are readable.

   **Failing case:** A tracing tool recognizes the encoding, decodes objects, and searches their contents without invoking emberdeck.

   **Fix:** Decide whether these requirements mean a supported interaction policy or actual access control. A workable policy is that ordinary document traversal and configured searches exclude sketch payloads, while explicit sketch commands expose them. Literal enforcement against arbitrary tools is incompatible with giving those tools readable files and the decoder.

3. **Export and caches create additional exceptions to isolation. — Analysis; requirements 1 and 8**

   Export explicitly creates material for use outside emberdeck. The full-text cache is another content-derived representation, with no specified encoding or access policy. `$XDG_CACHE_HOME` can also point inside the repository; the variable alone does not establish “outside.”

   **Failing case:** An export is saved under the repository, or the cache directory resolves there, and a normal search surfaces sketch text.

   **Fix:** Explicitly exempt deliberate exports, define their placement policy, and validate the resolved cache location if outside-repository placement matters. State whether metadata, source titles, and cached text fall within the isolation promise.

4. **Stable IDs do not make the underlying record survive arbitrary rewrites. — Analysis; requirement 2**

   A UUID survives commit-ID changes only while its objects remain available.

   **Failing case:** A sketch is introduced in a commit that is dropped during rebase, or a force push replaces the branch with a tree lacking the store. A new clone has neither the sketch nor its cache. Git supports dropping commits, and unreachable objects can eventually be collected. [Git rebase documentation](https://git-scm.com/docs/git-rebase), [Git garbage-collection documentation](https://git-scm.com/docs/git-gc).

   **Fix:** Narrow requirement 2 to rewrites that preserve the store’s files, or introduce retention independent of the rewritten history. The latter requires an additional durable copy and an explicit replication policy. The known-limit paragraph currently admits a direct requirement failure.

5. **Committing files does not establish identical records in every copy. — Analysis; requirements 4 and 6**

   Offline copies and divergent branches naturally contain different object sets. Merging a branch also does not update every other clone.

   **Failing case:** Alice saves a sketch while Bob’s copy remains offline. Bob cannot see it. A non-Git folder copy has no synchronization mechanism at all.

   **Fix:** Define the consistency contract: identical complete store snapshots produce identical results; synchronized copies converge after exchanging records. If immediate global equality is intended, a local file-only design cannot provide it.

   The known-limit statement is also imprecise: someone can see the sketch by fetching and checking out its branch without merging it. Dropping a branch does not immediately destroy all recoverable copies.

6. **Optional associations do not satisfy traceability. — Analysis; requirement 3**

   Related documents and items can both be omitted.

   **Failing case:** A discussion concerns requirement X, but its revision contains no association. The record cannot answer what it concerned without interpreting the payload.

   **Fix:** Require an explicit association state: references, intentionally none, or unknown. Preserve associations through updates unless explicitly changed, and define whether `--for` searches current associations, historical associations, or both.

7. **Document association and removal handling are incomplete. — Analysis; requirement 3**

   Historical path and title are useful evidence, but they do not resolve current document identity after moves or path reuse.

   **Failing case:** `pricing.md` moves to `billing.md`; later a different document occupies `pricing.md`. The proposal does not define either document’s `list --for` results.

   The assertion that `log.md` “already records the removal” is too broad. The repository’s [format rule 12](/home/revil/projects/zipbul/emberdeck/src/instructions/norm/format.md:144) requires item-removal records; it does not establish a complete document-move history or explain every missing path.

   **Fix:** Define historical-path lookup separately from current-document lookup. Use stable document identity or explicit lineage if current lookup must survive moves. Accept missing historical targets without assuming that a removal log exists; distinguish them from invalid references entered at save time.

8. **Sketch citations identify mutable evidence. — Analysis; requirements 3 and 9**

   `emberdeck:sketch:<id>` identifies the sketch, whose heads can change.

   **Failing case:** A confirmed decision cites a sketch supporting option A. The sketch is updated to support B. Its URI remains unchanged, and sketch changes deliberately do not enter document impact analysis.

   **Fix:** Allow citations pinned to an immutable revision. Use unpinned sketch IDs for navigation, with explicitly defined behavior when multiple heads exist. Checking a pinned citation should verify that exact revision.

9. **The incremental cache algorithm is incorrect across checkout changes. — Measured model and analysis; requirements 4 and 9**

   “Read only objects not yet seen” processes additions but does not remove objects absent from the current snapshot.

   **Failing case:** Read `r0 → r1`, then check out a tree containing only `r0`. The warm cache reports `r1`; a rebuilt cache reports `r0`. Status filters, associations, and full-text results can also retain obsolete entries.

   **Fix:** Separate cached decoding from current-store membership. Reconcile removals and representation changes, and derive heads and queries only from the current complete object set. A cache must never become an undeclared recovery store.

10. **Cache identity and portability are undefined. — Analysis; requirements 4 and 6**

    `<repository>` does not specify how different repositories, worktrees, bundles, or ordinary directories are distinguished.

    **Failing case:** Two worktrees share one cache while containing different revisions; alternatively, two directories with the same basename collide. A user without `XDG_CACHE_HOME` has no specified location.

    **Fix:** Define cache keys, worktree and bundle separation, platform fallbacks, and behavior when caching is unavailable. Store location should follow `--bundle`, rather than require literal `docs/`. Correct operation must remain possible without Git metadata or a writable cache.

11. **Object typing and revision identification are missing. — Analysis; requirements 5 and 9**

    The proposal defines chunk hashes but does not fully define revision IDs, serialization, namespaces, or how scanning distinguishes revisions from arbitrary payload chunks.

    **Failing case:** A binary sketch contains bytes identical to a serialized revision. A reader that recognizes revisions by parsing content can mistake payload for metadata.

    **Fix:** Define a versioned format with unambiguous object kinds, revision identification, and hash input. Separate namespaces or typed envelopes can resolve the ambiguity. Unknown versions must produce explicit unsupported-format results.

12. **Plaintext addressing does not guarantee identical stored files. — Measured; requirements 4 and 6**

    The same plaintext hash can name different valid compressed representations. Compression level is already enough to demonstrate this.

    **Failing case:** Two branches independently introduce the same chunk at the same pathname using different compression settings. Their logical objects match, but their Git blobs differ and can produce an add/add binary conflict.

    **Fix:** Specify a canonical stored representation, or distinguish representation identity from logical content identity so different encodings can coexist. Merely saying both files contain the same object does not resolve Git’s pathname conflict.

13. **Repository text rules can corrupt stored objects. — Measured; requirements 5 and 6**

    Binary-looking data is not protected against attributes that explicitly force text treatment.

    **Failing case:** A product repository applies `* text`; Git normalizes CRLF inside the compressed bytes. Decoding or hash verification then fails.

    **Fix:** Protect store paths from text conversion and applicable content-transforming filters, and verify the policy when integrating with Git. An appropriate scoped binary attribute is part of the integration, not something inferred from opaque filenames. [Git attributes documentation](https://git-scm.com/docs/gitattributes).

14. **Reference existence is insufficient validation. — Analysis; requirements 4, 5, and 9**

    Design §7 verifies hashes and that referenced objects exist, but does not establish their roles or relationships.

    **Failing case:** A revision names a chunk as a parent, names another sketch’s revision as its parent, or contains malformed metadata while all referenced object names exist.

    **Fix:** Validate object kinds, revision schema, parent ownership, legal roots, content structure, and the invariants used to compute heads. Specify handling of malformed, unsupported, incomplete, and duplicate representations. Avoid reporting payload text in ordinary diagnostics if isolation is intended.

15. **Concurrent updates and merges lack an observable contract. — Analysis; requirements 4 and 9**

    Naming two parents records ancestry; it does not decide merged content or metadata.

    **Failing case:** Two users update one binary sketch to incompatible payloads and statuses. `merge <id>` does not say what it accepts, retains, or chooses. Another update can arrive while the merge is being prepared.

    **Fix:** Let callers select the revisions being merged and supply or choose the resulting bytes and metadata. Define stale-head handling and expose remaining heads. Specify deterministic ordering and whether status filters match any head, every head, or individual revision rows. Do not silently select a winner by timestamp.

16. **Stored history is not the same as retrievable history. — Analysis; requirements 2 and 9**

    The command list provides `show <id>` but does not distinguish sketch IDs from revision IDs or provide explicit history selection.

    **Failing case:** A sketch has twenty revisions and two heads. The user wants the version cited by an old decision.

    **Fix:** Define history enumeration and exact-revision show/export operations. Specify whether search covers current heads or all revisions, and return revision identity with historical matches. Also define missing optional metadata, particularly the default status.

17. **Arbitrary-byte input has no complete output contract. — Analysis; requirement 5**

    OKF concepts are [UTF-8 Markdown documents](/home/revil/projects/zipbul/emberdeck/research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md:155). Arbitrary bytes cannot simply become their body.

    **Failing case:** A sketch contains invalid UTF-8, NUL bytes, or terminal control sequences. Text decoding may fail or lose bytes; displaying raw content can alter the terminal; OKF export has no defined lossless representation.

    **Fix:** Provide byte-preserving input and raw export. Define safe display, text-encoding defaults, and full-text search behavior for non-text payloads. If OKF export remains, specify an encoded payload or accompanying binary resource, plus revision and media-type metadata.

18. **Save and pack lack crash-safe publication rules. — Analysis; requirements 2, 4, and 9**

    Immutable final files alone do not make multi-file changes atomic or durable.

    **Failing case:** A process dies after creating a partial object under its final name, or packing removes loose objects before the replacement is durable. Concurrent readers encounter an incomplete state.

    **Fix:** Define temporary-file handling, atomic publication, publication order, concurrent-writer behavior, and recovery. Publish content before a revision that references it; publish and verify replacement packs before removing their inputs. Specify what a successful command guarantees.

19. **Pack coexistence depends on rules the proposal does not give. — Analysis; requirements 4 and 6**

    “Packs from two branches can coexist” requires independently created packs to have non-colliding names and immutable contents.

    **Failing case:** Both branches create `pack-1` with different contents. Git sees one conflicting pathname, not two coexisting packs.

    **Fix:** Define unique or content-addressed pack naming, immutability, duplicate lookup, and validation. Distinct immutable packs can coexist; that part of the design is reasonable once these conditions are specified.

20. **A revision is not necessarily a small object. — Measured and analysis; requirement 7**

    Its flat chunk list grows with payload size. Even binary 32-byte references require roughly `32 × chunk_count` bytes before other metadata.

    **Failing case:** A million-chunk sketch needs tens of megabytes of revision metadata. A metadata-only update writes another full chunk list despite unchanged content.

    **Fix:** Separate content manifests from revision metadata, allowing metadata updates to reuse a content root. Use a bounded-fanout manifest structure if supported sizes justify it, or explicitly permit large streamed manifests. Remove the unconditional “small object” claim.

21. **Pack size, random access, and whole-store costs are unresolved. — Analysis and judgment; requirement 7**

    A threshold based on loose-object count does not bound total pack bytes. Folding earlier packs can make files grow indefinitely. If “same encoding” means compressing an entire pack as one zlib stream, a table of contents alone does not provide efficient independent access to its members.

    **Failing case:** Reading one object near the end requires inflating preceding data; a pack exceeds filesystem or transport limits; repeated folding rewrites most of the store.

    Full verification also requires reading all stored bytes. Discovering unseen objects still requires directory or inventory work. These costs remain even when payload decoding is cached.

    **Fix:** Bound pack size, define independently accessible records and offsets, and use bounded-memory operations. Separate full integrity audits from routine queries. Rewrite requirement 7 as no arbitrary product quota, subject to available resources, with concrete scale targets. Literal unlimited storage is impossible.

22. **Packing does not automatically reduce Git history storage. — Analysis and judgment; requirement 7**

    Removing loose files from the current tree does not remove their blobs from reachable older commits.

    **Failing case:** Committing a repack retains earlier loose-object or pack versions in Git history while adding the new representation. Actual growth depends on Git’s compression and delta effectiveness.

    **Fix:** Separate claims about working-tree file count, current-store bytes, and full-clone history size. Benchmark representative repeated updates and repacks before promising storage savings. Consider keeping compaction local or deferring it.

23. **The traversal boundary contradicts the checking rule and needs explicit implementation work. — Analysis; requirements 1 and 7**

    Design §8 says only sketch commands enter the store; §7 requires ordinary `emberdeck check` to decode every object.

    Furthermore, the current [bundle reader](/home/revil/projects/zipbul/emberdeck/src/main.rs:1193) recursively enumerates directories before filtering files. Placing objects under `.emberdeck` does not by itself eliminate traversal costs or unreadable-directory failures.

    **Failing case:** A routine document operation enumerates a huge sketch store, or ordinary checking decodes it despite the “only sketch commands” statement.

    **Fix:** Distinguish filesystem enumeration, integrity inspection, semantic dependency traversal, and content exposure. Explicitly prune sketch directories in ordinary readers. State whether full sketch validation is an exception or a separate explicit command.

24. **Several design choices and rejection claims are stronger than their justification. — Measured and judgment**

    “One index file” does not conflict on every addition: sequential changes do not, and my non-overlapping three-way additions merged cleanly. Concurrent appends did conflict.

    Plain JSONL and a SQLite cache are also separate choices; rejection of searchable source records does not reject SQLite as a disposable cache. I reproduced gzip leakage for incompressible data, but the proposal gives no reproducible fixture for its short non-ASCII measurement.

    Content-defined chunking, pack folding, full-text indexing, and the status/conclusion/reopening taxonomy are not individually required by requirements 1–9.

    **Failing case:** The proposal incurs these mechanisms’ format, migration, concurrency, and maintenance costs without showing that simpler storage fails the intended workload.

    **Fix:** Narrow the rejection claims and attach reproducible measurements. Keep optional optimizations separate from the correctness model. Defer workflow metadata unless its behavior is wanted and defined.

A simpler design is possible **after resolving the absolute requirements**, not while pretending to meet them unchanged.

My judgment is to begin with immutable, uniquely named revision records containing explicit parents, associations, and a content reference; preserve payload bytes; support pinned citations and exact-revision retrieval; and make caches purely disposable. Establish publication and synchronization semantics first. Start with whole payloads if measured workloads permit, or fixed-size chunks if bounded object size is necessary. Add content-defined chunking, hierarchical manifests, full-text indexing, and packing only where measurements justify them. Ordinary document tools should explicitly exclude the store, with deliberate sketch access treated as the documented exception.

`emberdeck check --bundle docs` exited **0**. No files were changed. This validates the existing bundle, not the proposed feature.

**Verdict: reject as written.** Requirements 1, 2, 4, 7, and 8 need feasible, explicit boundaries; the encoding claim is experimentally false; and cache, revision, binary-access, and publication semantics need substantive fixes. These are changes to the proposal’s guarantees and architecture, not minor implementation corrections.