# Review of derived-graph.md (fable, 2026-12-12)

Marks: **[measured]** computed here by a script over three bundles written to format v16; **[read]** read in this
repository; **[known]** from memory, not re-verified; **[judgment]** my opinion. I did not read
review-derived-carbon.md.

## Verdict

**Reject as proposed; accept one part.** Do not let derived edges decide reopening, do not derive from shared
words, and do not remove term links. Keep derivation as a deterministic aid for the writer and confirmer (a list
of unlinked label hits with a stored baseline of judged ones), and make the explicit mark lighter instead of
removing it. Reasons, each supported below:

1. The misses of round 6 are claims with no link and no shared word. Derivation adds marks only where a word is
   shared, the class the judges already named 48 of 48 [read: r6-fable.md 2.1]. It does not touch the gap.
2. A derived edge's silence is no more a proof of "untouched" than a link's silence. The proposal's first bullet
   therefore gains nothing from it.
3. Label matching is good on some vocabularies and bad on others, and it has no sound form for Korean.
4. A term link's main value is telling the reader that a common word carries a defined meaning. Derivation
   cannot tell that, and gets it wrong exactly where it matters.

## What I measured

Method: units are items, term definitions and Open issues bullets (where format rule 2 requires a link for every
term used). W = pairs (unit, term) with a written term link. D = pairs where the term's label occurs in the
unit's text: case-insensitive, whole words, longest label first, a small inflection list (s, es, d, ed, ing,
ies), code spans and the titles inside item references left out.

| Bundle | Units | Terms | W | D | W and D | W not D | D not W | D recall of W | D not written |
|---|---|---|---|---|---|---|---|---|---|
| emberdeck `docs/` | 328 | 34 | 725 | 749 | 675 | 50 | 74 | 93.1% | 9.9% |
| Nordlys Home, shop (fable-work/r6/shop) | 392 | 74 | 1,329 | 1,560 | 1,281 | 48 | 279 | 96.4% | 17.9% |
| Neighborbench, tool library (Codex r6 case c01) | 394 | 37 | 293 | 333 | 292 | 1 | 41 | 99.7% | 12.3% |

- **Exact match alone is not enough**: without the inflection list, D misses 131 of 725 written pairs in
  emberdeck and 129 of 1,329 in the shop.
- **Links whose text never holds the label (W not D)**: emberdeck: "block" for *instruction block* (11),
  "installation" for *installed* (8), "owns" for *owned* (7), "setting" for *recommended settings*,
  "unbuildable" for *buildable*, "Project, Domain and Feature documents" for *format document*. Shop: "support
  agent", "finance staff", "warehouse staff" for *staff* (42 units). These are short forms, derived words and
  kinds of a term. No deterministic matcher finds them.
- **Labels with no link (D not W)**, by term: emberdeck: record 33, reference 9, part 8, item 6, token 5.
  Shop: order 44, return 31, account 28, payment 27, parcel 20.
- **My reading of 36 sampled hits per bundle, before titles were left out** [judgment on a measured sample]:

| Bundle | Inside a quoted item title | Other sense, verb or common word | Short form of another term | Real use, link missing |
|---|---|---|---|---|
| emberdeck | 13 | 18 | 2 | 3 |
| shop | 8 | 7 | 0 | 21 |

  emberdeck examples of the wrong sense: "about 5,000 tokens at four characters per token" (*token* is a
  document's review token), "decision records" and "they were not recorded" (*record* is one file), "link
  reference definitions" (*reference*), "Agent SDK" (*agent*), "the smallest part of code" (*part*). Shop:
  "accounting vouchers" matched *account* through "-ing"; "the payer's account" is a bank account; "is returned"
  is money, not a *return*.
- **Fan-out if reopening followed W or D**: emberdeck 725 to 799 pairs (+10%), shop 1,329 to 1,608 (+21%), tool
  library 293 to 334 (+14%).
- **Shared words as edges** (emberdeck, 328 units, 587 written item references): a word shared by at most 3
  units gives 560 pairs and touches 257 units; at most 10 units, 4,936 pairs, median 26 neighbours; at most 30
  units, 19,344 pairs, median 114 neighbours.
- **Weight**: of the units' 307 kB in emberdeck, term-link targets are 7.0% and item-reference targets 9.9%;
  in the shop 11.0% and 11.8%. Removing term links can save at most the first figure. Tokens were not measured.
- **Korean** [measured on a constructed sentence, not a bundle]: the term 문서 matches inside 주문서 by
  substring, and does not match 문서를 by word boundary. Both simple rules fail.

## The four questions

### 1. Would reading and accuracy stay at the best level across products, sizes and languages?
No, it varies with the vocabulary, and that is the problem [judgment from the figures above].
- Where terms are coined compounds (tool library: *tool unit*, *service day*), derivation and links nearly agree
  and either works.
- Where terms are everyday domain nouns (shop), derivation finds real uses the writers did not link: about 6 in
  10 of the unlinked hits I read. Here it is better than the written links at recall.
- Where terms are common words with a narrow meaning (emberdeck: record, token, part, item), about 8 in 10 of
  the unlinked hits outside titles are another sense. Here it is worse, and a reader handed the definition of
  *token* beside "5,000 tokens" is misled, not helped.
- Other languages: Korean, Japanese and Chinese need a morphological analyser to find a word at all; German and
  Finnish need more than a suffix list. An analyser is a large, versioned dependency whose every update changes
  the graph. Written links are language-independent. This conflicts with "any product and any user".
- Size: cost is not the issue; matching 400 kB is milliseconds. Fan-out is: more terms and longer documents mean
  more accidental hits.

### 2. What derivation is deterministic, precise and cheap? Precedents?
- Deterministic and cheap: dictionary matching with longest-match-first over a tokenised text (Aho-Corasick;
  FlashText; Lucene analyzers) [known]. Precise: only as far as the labels are unambiguous strings. Nothing
  deterministic handles synonyms or paraphrase; that is entity linking, which is statistical [known].
- The rules themselves (tokeniser, case folding, Unicode normalisation, inflection list, what counts as a quoted
  title) become product behaviour. Changing any of them changes the graph and reopens documents, as a change of
  the part rules does today [read: docs/trust/change-impact.md, "Part lists are tracked by version"].
- Precedents:
  - Code indexers and IDEs (LSP find-references, SCIP, Kythe) keep a derived graph outside the source [known].
    They can because a grammar and scoping make every name unambiguous. Prose has neither; ctags, which matches
    names without scope, is the honest analogue and is known for false matches.
  - Obsidian, Roam and Logseq show "unlinked mentions": label hits listed beside the note, never acted on until a
    person turns one into a link [known]. This is the closest precedent, and it is advisory.
  - TiddlyWiki's freelinks and Confluence glossary add-ons auto-link every title occurrence and are known for
    linking common words [known].
  - Sphinx `:term:`, LaTeX `\gls{}`, DITA `<term>`: documentation tools chose an explicit mark per use [known].
  - Contracts mark defined terms by capital letters ("the Buyer"), and drafting checkers find undefined and
    unused terms from that alone [known]. BCP 14 does the same for MUST, and this bundle already relies on it
    [read: docs/project.md]. A mark can be explicit and weigh nothing.
- This repository already weighed the nearest form: "a check that reports a label written without a link,
  rejected: a label also occurs as a common word" [read: docs/project.md, Document format v16, Alternatives].
  The measurement above confirms that reason for this bundle and qualifies it for the shop.

### 3. Does removing links cost the path to a definition?
- The path is the smaller loss. A definition can be found without a link: a term is defined once, as
  `- **label**:`, so one search finds it [read: format.md].
- The larger loss is the signal. The link tells the reader "this word is used in its defined sense". Without it
  the reader must guess for every common word, and a derived index answers wrongly for the cases listed above.
- What keeps the path without weight: a command that prints an item with the definitions of the terms it marks
  (the item context the tool already computes for code review), so no agent follows links or opens whole files.
  It needs marks or derivation as input; with marks it is exact.

### 4. A better way to keep documents light and the mechanical side strong?
Three measures, independent of each other [judgment; savings measured where stated]:
- **A lighter explicit mark.** The path in a term link is redundant, since a term is defined once in the
  bundle. Options, with the share of all document bytes saved in emberdeck and in the shop:
  - `[bundle](#term:bundle)` everywhere, the tool resolving the document: 2.5%, 3.7%.
  - CommonMark reference links, `[bundle]` with one definition line per file: 3.0%, 6.0%. The format already
    reads link reference definitions [read].
  - A bare bracket, `[bundle]`, which the tool reads as a term mark when the text is a term's label or an
    inflection of it, with no definition line: about the whole term-link weight, roughly 6% and 10%. A renderer
    shows it as plain text, so nothing breaks. Still explicit, still language-independent, two characters a use.
  Converting every link (items too) to reference style saves only 3.2% in emberdeck, because most item
  references occur once per file.
- **Derivation as an aid with a baseline, not as a graph.** `emberdeck` lists label hits that carry no mark;
  the writer marks the real ones and the rest are stored as judged, under `.emberdeck/`, keyed by unit and term
  so they are not asked again until that text changes. Precedents: linter baseline files, spell-checker ignore
  lists; this repository has `_typos.toml` [read]. In the shop this would have surfaced about 170 missing marks
  (6 in 10 of 279). It never fails a check and decides nothing about reopening, so the earlier rejection does
  not apply. English-like languages only; say so.
- **A light reading view.** If reading weight is the concern, derive the view, not the graph: a command that
  prints a document with link targets removed (15% lighter by the proposal's figure), the source staying
  explicit. Cost: agents must be told to read through it and edit the file.

## Defects of the proposal, with failing cases

| # | Defect | Failing case | Fix |
|---|---|---|---|
| 1 | Aims at the wrong gap | r6: 5 claims named by neither judge had no link and no shared word; derivation marks none of them | Do not present derivation as an answer to unmarked dependence |
| 2 | Shared words as edges | 4,936 pairs at a frequency cap of 10 against 587 written references; every unit has a median of 26 neighbours | Drop shared words |
| 3 | False marks mislead | delivery/instructions.md: "5,000 tokens … per token" gets the definition of *token* | Marks stay explicit |
| 4 | Missed marks | 42 shop units link *staff* from "support agent"; emberdeck links *instruction block* from "block" 11 times | Same |
| 5 | Titles count as uses | "Only decidable checks" quoted as a reference title marks *decidable check* in the citing item (13 of 36 sampled hits) | Any matcher must skip reference text, which needs the links to exist |
| 6 | Language | 문서 inside 주문서; 문서를 not found | No sound rule without an analyser |
| 7 | "Stores the derived graph under .emberdeck" | A stored graph goes stale on every edit and conflicts on merge; recomputing costs milliseconds | Compute on demand; store only judged baselines and review snapshots |
| 8 | Matching rules become a versioned contract | Adding "-ing" to the list adds "accounting" to *account* and reopens its users | One more reason to keep derivation advisory |
| 9 | Weight claim overstated for this change | Term links are 7 to 11% of the text; the 15.5% includes item references, which derivation cannot replace | Lighten the mark instead (question 4) |

## Limits of this review
- W is what agents wrote and reviewers accepted, not ground truth; the shop's links came from one cross-reference
  pass. The sample readings are mine, 36 per bundle, unrefereed.
- All three bundles are English. No Korean bundle exists to measure.
- No run tested whether an agent reads more accurately with a bare-bracket mark or a light view; those are
  proposals.
