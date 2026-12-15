**The candidate is a reasonable small archive, but it does not meet the requirements as written.** Its main weakness is treating compression as a way to exclude content from searches. The storage format cannot provide that guarantee.

There is also no method that offers unlimited capacity, efficient searches, independent copies, and zero coordination. There are workable interpretations of those requirements, however, and established techniques for implementing them.

I read [docs/project.md](/home/revil/projects/zipbul/emberdeck/docs/project.md:178), checked the relevant tools and formats, and tested gzip search behavior without changing repository files. The recommendation below is my design synthesis; the cited systems are precedents for its components, not evidence that this exact design has been implemented or benchmarked.

**First, the search requirement needs an actual access boundary.**

The candidate exposes sketch content in several ways:

- The plain header contains a title, conclusion, reason, and related IDs. A recursive search for a requirement ID can therefore return the sketch’s interpretation of that requirement.
- `find` discovers the files regardless of whether their bodies are compressed.
- `rg --hidden --no-ignore -z 'phrase' docs/.emberdeck/sketches` can search gzip bodies. Compressed-file searching is an explicit [ripgrep feature](https://github.com/BurntSushi/ripgrep/blob/master/GUIDE.md).
- Compression does not even guarantee the absence of literal text bytes. DEFLATE permits uncompressed blocks. In an in-memory experiment, `rg -a` found a sentinel inside a gzip stream produced at compression level 9 from an otherwise incompressible payload. This is permitted by [RFC 1951](https://www.rfc-editor.org/rfc/rfc1951).

Changing gzip to ZIP, SQLite, another extension, or a custom encoding would change which tools expose the content. It would not establish “any tool must not surface it.”

The underlying constraint is straightforward: **if a tracing agent can read the record and run its decoder, it can search the record.** Encryption only changes this when the agent cannot obtain the key or invoke a decryption service.

For the literal requirement, I recommend two access contexts:

- The complete bundle contains the shared sketch record.
- Document tracing runs in an enforced filesystem view that excludes sketches and their search caches. Deliberate sketch research runs with access to them.

This can remain entirely local and file based. It needs neither another repository nor a service. Filesystem sandboxes are an established mechanism; Linux’s [Landlock](https://docs.kernel.org/userspace-api/landlock.html), for example, restricts filesystem access for processes and their descendants. A filtered filesystem view can additionally omit directory entries.

The boundary must cover alternate access paths, including a readable Git object database containing the sketches or a tool API that returns them. Merely changing the working directory or telling an agent to search a particular subtree is insufficient.

This is a material product commitment: emberdeck would need integration with an enforced execution environment. **If unrestricted agent access to the complete repository must remain, requirement 1 cannot be guaranteed by emberdeck’s file layout.** The achievable promise would instead be reduced accidental discovery, which is weaker than the stated requirement.

**Three other requirements need precise boundaries.**

| Requirement | Achievable guarantee |
|---|---|
| Survives history rewriting | Sketch identity and retrieval do not depend on commits, refs, or ancestry. The record remains available when its files are retained. |
| Every copy sees the same record | Complete, synchronized copies contain the same authoritative records and produce the same results. Offline or divergent copies cannot instantly know about one another’s additions. |
| No limit from number or size | No arbitrary product quota; storage grows through additional chunks and files. Disk capacity, filesystem limits, processing time, and transfer costs remain. |

A force push that removes the only retained copy of a sketch cannot be defeated by an ID scheme. Likewise, retaining every earlier version requires keeping those versions in the current record store; relying on old Git commits would reintroduce the dependency being rejected.

These qualifications apply to every candidate.

**For storage, independent records are a good starting point; permanent two-files-per-sketch storage is not the strongest scaling model.**

The candidate has real advantages: separate additions usually touch separate paths, metadata can change without rewriting a large body, and no shared index needs a simultaneous edit. [Maildir](https://cr.yp.to/proto/maildir.html) is a useful precedent for uniquely named independent files and publishing completed writes.

The alternatives have distinct costs:

| Storage method | Advantage | Main weakness here |
|---|---|---|
| Header plus compressed body | Simple inspection and cheap metadata changes | Two files per sketch; pair consistency; directory and scan overhead |
| One compressed container per sketch | One independently transferable unit | Does not solve file-count growth; metadata changes can require replacing a large container |
| One SQLite database | Transactions, indexing, incremental updates | Independently edited copies need logical reconciliation; ordinary file merging is insufficient |
| Immutable packs containing records and body chunks | Reduces small-file overhead; large sketches span bounded pieces | More implementation work: indexing, publication, compaction, and recovery |

SQLite deserves consideration: being file based does **not** disqualify it. [SQLite Archives](https://www.sqlite.org/sqlar.html) already store compressed file contents with metadata and support transactional, incremental updates. But a single authoritative database moves the collaboration problem into database synchronization. It also has explicit [BLOB and database size limits](https://www.sqlite.org/limits.html); chunking and partitioning are still needed for sufficiently large data.

The earlier rejection of JSONL plus SQLite does not disqualify a **rebuildable local index**. Its plaintext JSONL source was the search-exposure problem. An index can be useful provided it stays outside the tracing agent’s accessible view.

**My recommended storage design is an immutable record store with chunked bodies, pack files, and a disposable index.**

This is my proposal, assembled from established techniques:

1. **Give each sketch a permanent logical ID.** Its identity survives title changes, status changes, repacking, and Git history rewriting. Give immutable revisions separate identifiers; a content hash can identify a revision without becoming the sketch’s changing public identity.

2. **Keep metadata and body storage independently addressable.** A status correction should add a small revision referencing the existing body. It should not recompress a multi-gigabyte trace. Preserve earlier revisions in the store when historical recovery is required.

3. **Stream large bodies through bounded chunks.** A sketch can reference as many chunks as needed. Reading, writing, and exporting should not require loading its entire body into memory.

4. **Pack small objects into independently published, immutable files.** Packs live under `docs/.emberdeck/sketches/`, with directory fan-out. Writers publish separate packs instead of appending to one shared file. Later compaction combines small packs without changing logical record identities.

5. **Build lookup and search indexes from those records.** The index is an accelerator, never the only place containing a relationship, status, or body location. Losing it costs rebuild time rather than information.

[Fossil](https://fossil-scm.org/home/doc/tip/www/pop.wiki) provides a particularly relevant precedent: immutable artifacts hold enduring project state, while derived database information can be reconstructed. [Restic](https://restic.readthedocs.io/en/stable/100_references.html#pack-format) demonstrates packing independently addressable objects and reconstructing their locations from pack metadata. Borrowing these techniques does not require adopting either product’s workflow.

This avoids a permanent one-sketch-to-two-files relationship. Many small sketches can share a pack, and one large sketch can span packs. Bounded pack sizes are internal storage units, not limits on a sketch.

There are costs that should remain explicit:

- Concurrent revisions of the same sketch need conflict handling. Preserving both is safer than silently choosing whichever has the latest timestamp.
- Compaction needs crash-safe publication and safe removal of redundant storage.
- An index can accelerate supported searches; arbitrary regular expressions may still require scanning bodies.
- A complete integrity check must eventually read all relevant data.
- Every complete copy still pays for the total retained content.

**This design is more scalable than the candidate, but it is not simpler.** Directory sharding alone is a simpler improvement, but only distributes files; it does not eliminate their total count or the cost of scanning them.

**The record’s meaning also needs adjustment.**

The proposed header makes every sketch resemble a decision awaiting resolution. That conflicts with “anything may be a sketch.”

I would make the following distinctions:

- A sketch may have no conclusion, no reopening condition, and no related item yet.
- Status and resolution fields are optional annotations. A transcript may contain several ideas with different outcomes; one `adopted` status cannot accurately describe all of them.
- Raw evidence and an agent’s summary remain distinguishable. Record who supplied a statement and who summarized or classified it; a checksum establishes byte identity, not authorship.
- Relationships support both documents and items. For an item, retain its ID and enough historical context to recognize it later. For a document, retain its recorded path and an appropriate identity or snapshot reference.
- A deleted or superseded item must not make its historical sketch invalid. Validation should distinguish malformed references from valid historical references whose current targets no longer exist.

That last point matters: checking every related ID only against the current specification would pressure users to erase precisely the historical information the feature is meant to preserve.

There is also a traversal decision already visible in [project.md](/home/revil/projects/zipbul/emberdeck/docs/project.md:178): confirmers consult discussion records to distinguish an owner’s choice from an agent’s proposal. The new feature must preserve that deliberate evidence review while preventing ordinary document traversal from expanding sketches.

My proposed rule is that a sketch citation identifies provenance but does not automatically expand during specification traversal. Reading the evidence is an explicit research or confirmation operation. Accepted behavior and its rationale must be promoted into the specification; an `adopted` sketch must not become a second source of build requirements.

Repository checks: `emberdeck check --bundle docs` passed. `just check` reached Clippy and stopped because the read-only filesystem prevented opening Cargo’s build lock. No files were changed.

**My verdict:** for the requirements’ practical intent, the best method I can find is **an access-separated, file-based immutable record store, using chunked bodies, independently published packs, and a rebuildable index**. Access separation addresses arbitrary search tools; stable logical identities address history rewriting; explicit historical relationships preserve meaning; chunks and packs address growth without a fixed per-sketch file or size ceiling.

The current candidate is a good simpler implementation for a modest archive. Its weaknesses are the false search-isolation guarantee, exposed interpretive headers, permanent file-count growth, repeated scans, two-file consistency, and an overly restrictive decision-shaped record model. If simplicity takes priority, retain its storage structure—with sharding and a cache—but first fix the access boundary and record semantics. **No compression or container format alone satisfies all seven requirements literally.**