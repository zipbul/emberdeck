# Lead's structure audit (partial: lib.rs, main.rs, linkage.rs read in full; pattern scan of the rest)

## Concepts implemented in more than one place
- S1 Item ID catalogue: format::Items (by_id, first wins, reports repeats) and linkage::Catalogue (seen counts, Colliding). One catalogue on the document set.
- S2 Path display: main.rs check() finding paths, relocated(), plan_code() Unbuildable mapping, LeftOut::relocated, usable(), ScanLine. One "places" value (bundle as named, scan root as shown) with document()/code() methods, applied to every output and message path.
- S3 Status exit and file buildability: status() `documented && pass`, select() pass, Status::builds_from, confirm_code() inline unbuildable list. One function: the documents a file's links name, and their buildability.
- S4 Confirmation planning: plan() and plan_code() repeat request -> confirm -> Planned::Write/receipt -> refusal mapping; only plan_code maps paths in refusals.
- S5 User path resolution: inside() and located() are the same operation on two bases (resolved() + relative()).
- S6 Finding citations: okf::Cite, format::Cite (two enums), trust::cite(), linkage string constants. One Cite in finding.rs.
- S7 Storage layout: RECORDS, CODE_RECORDS, CONFIG, STORAGE as separate literals; lib::is_markdown excludes only record/ and code/, not .emberdeck/ as a whole.

## Patchwork
- P1 lib.rs confirm_code: Reviewed.colliding exists only to refuse with Refusal::Checks(blocking.len()); the reviewed state already says whether every declaration resolves.
- P2 main.rs read_code: an invalid configuration returns a fake Scanned (empty paths, Code.findings = [finding]); usable() turns "the first code finding" back into an error for status/confirm. Code.findings exists only for this.
- P3 main.rs read_code(listed: bool): flag parameter.
- P4 main.rs relative(): reports "not UTF-8" for a path outside the root; callers hide it with .ok().
- P5 main.rs directory(): "removed while it was created" branch does not happen in practice.
- P6 main.rs select(): builds a throwaway Status to call builds_from.
- P7 linkage.rs reviewed(): 108 lines, four jobs (contexts, current links, removed links, token).
- P8 main.rs confirm(): plans twice (before and under the lock); by design (refuse without creating the lock), keep but state it.
