# Proposal v4 vs Sphinx-Needs, StrictDoc, Doorstop

Scope: item model, IDs and trace rules only, as `proposal-v4.md` defines it. Code↔doc linkage, validators and approval workflow are out of scope. They appear below only where they constrain the format.

Sources: primary only. The repos were shallow-cloned on 2026-11-07 into `review/src-req/`. Every repo link below is pinned to that commit:

| Tool | Commit | Base used in links |
|---|---|---|
| Doorstop | `b91a931` (2026-11-04) | `D` = https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3 |
| StrictDoc | `54aeb14` (2026-10-30) | `S` = https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7 |
| Sphinx-Needs | `cf01110` (2026-11-07) | `N` = https://github.com/useblocks/sphinx-needs/blob/cf01110363215872d65691b9900bdadac82adfa7/packages |

Issues and discussions are linked directly. **[Inference]** marks my own conclusions; everything else is quoted or counted from the sources.

Dogfood examined:
- Doorstop: `reqs/` (REQ, TUT, EXT YAML items).
- StrictDoc: `docs/strictdoc_2*.sdoc` (L1/L2/L3 requirements, backlog, design), `docs/strictdoc_4*.sdoc` (DO-178, Zephyr) and `spec/Markdown.md`, the spec of its Markdown format written in that format.
- Sphinx-Needs: its docs are mostly worked examples. The only real self-spec is `sphinx-codelinks/docs/components/features.rst`, and its design rationale lives in `design/*-contract.md`.

---

## 1. Item model and fields

| | Doorstop | StrictDoc | Sphinx-Needs | Proposal v4 |
|---|---|---|---|---|
| Storage unit | one YAML/MD file per item | one `.sdoc`/`.md` file per document, many items | items inside any RST/MyST page | one OKF doc per unit, many items |
| Identity | UID = file name (prefix+number or name) | MID (machine, optional) + UID (human, optional) | `id` (manual or generated) | UUIDv4 |
| Title | `header` | `TITLE` (Markdown: the heading) | directive argument | `##` heading |
| Body | `text` | `STATEMENT` | content | `Statement` |
| Rationale | none built in (custom attribute) | `RATIONALE` reserved | none built in (custom field) | `Rationale` |
| Status | none (`active` bool only) | `STATUS` reserved | `status` | per document only |
| Links | `links` (parents + fingerprint) | `RELATIONS` (Parent/Child/File + role) | `links` + any declared link types | `Derived from` + UUIDs in prose |

Evidence:

- **Doorstop.**
  - Identity: "The UID of an item is defined by its file name without the extension. An UID consists of two parts, the prefix and a number or name." ([D/docs/reference/item.md#L5-L12](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/docs/reference/item.md#L5-L12))
  - The standard attributes are `active`, `derived`, `normative`, `level`, `header`, `reviewed`, `links`, `references`/`ref` and `text`. The tool also "will allow any number of custom extended attributes" ([item.md#L75-L412](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/docs/reference/item.md#L75-L412)).
  - Dogfood item: `REQ003` text is "Doorstop **shall** provide unique and permanent identifiers to linkable sections of text." ([D/reqs/REQ003.yml](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/reqs/REQ003.yml))
- **StrictDoc.**
  - Reserved fields are MID, UID, LEVEL, STATUS, TITLE, STATEMENT, COMMENT, RATIONALE and RELATIONS ([S/docs/strictdoc_01_user_guide.sdoc#L1257-L1300](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_01_user_guide.sdoc#L1257-L1300)).
  - Unit of storage: "StrictDoc's documentation unit is one document stored in an .sdoc file. Such a document can have multiple requirements grouped by sections." ([S/docs/strictdoc_03_faq.sdoc#L299-L300](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_03_faq.sdoc#L299-L300))
  - StrictDoc began as a Doorstop fork ([faq#L281](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_03_faq.sdoc#L281)). Its author had asked Doorstop for "One document - one markdown file" ([doorstop#401](https://github.com/doorstop-dev/doorstop/issues/401)), and that request was closed as not planned.
  - The StrictDoc Markdown format is close to the proposal's item format: an H2–H6 heading is the TITLE, followed by bold-key meta fields (`**UID**:`, `**Statement**:`, `**Rationale**:`) and a `**Relations**:` list ([S/spec/Markdown.md MD-21, MD-10, MD-12](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/spec/Markdown.md)).
- **Sphinx-Needs.**
  - Item: "The code example above creates a new requirement, with a title, content, given id, a status and several tags." ([N/sphinx-needs/docs/directives/need.rst#L1-L24](https://github.com/useblocks/sphinx-needs/blob/cf01110363215872d65691b9900bdadac82adfa7/packages/sphinx-needs/docs/directives/need.rst#L1-L24))
  - Item kinds are configured `needs_types` with an ID `prefix` ([configuration.rst#L245-L268](https://github.com/useblocks/sphinx-needs/blob/cf01110363215872d65691b9900bdadac82adfa7/packages/sphinx-needs/docs/configuration.rst#L245-L268)).

**[Inference]** The proposal's item shape (heading title, list of fields, Statement, Rationale, parent link) matches StrictDoc's own Markdown spec almost field for field. The format is not novel, and that is good evidence it is workable.

## 2. ID scheme

### Doorstop: per-document prefix + sequence, numbers never reused
- Prefix and digits are per-document settings, "mandatory and read-only" ([D/docs/reference/document.md#L29-L50](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/docs/reference/document.md#L29-L50)). A name can replace the number ([D/docs/cli/creation.md#L70-L110](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/docs/cli/creation.md#L70-L110)).
- Collisions across branches were the first big ID problem. [#84](https://github.com/doorstop-dev/doorstop/issues/84) (2014) reads: "$ git checkout branch2 / $ doorstop add HLR / Added HLR042 … The same scenario could happen in the same branch, but across repositories."
  - Option A in that issue was exactly UUIDv4: "Create new `Item` files using `uuid.uuid4().hex` … This will essentially "never" collide." It also proposed git-style unique prefixes for reference: "ERROR: not a unique ID: 57a".
  - The maintainer chose a reservation server instead: "**Option F** is the approach being taken". The changelog for 0.8 says "Added `doorstop-server` to launch a REST API for UID reservation." ([D/CHANGELOG.md#L163-L164](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/CHANGELOG.md#L163-L164))
  - The server keeps the next number only in memory: `numbers: Dict[str, int] = defaultdict(int)  # cache of next document numbers` ([D/doorstop/server/main.py#L29](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/doorstop/server/main.py#L29)).
- Collisions persisted in practice. [#233](https://github.com/doorstop-dev/doorstop/issues/233): "Two developers create the same UIDs and when it's time to merge, it becomes a mess." A collaborator replied: "If two people are adding requirements you can use the server". The maintainer added: "`doorstop reorder` and `doorstop-server` are basically undocumented outside of the command-line help text."
- A UUID attribute was proposed again ([#344](https://github.com/doorstop-dev/doorstop/issues/344)) and dropped: "After some discussion it turned out that we don't need this feature."
- IDs change when an item moves between documents, because the prefix is the document's. The move proposal was "Create the target item. Mark the source item as inactive … Change all links from source UID to target UID." ([#429](https://github.com/doorstop-dev/doorstop/issues/429), closed not planned)
- Numbers are not reused. The dogfood `reqs/` has REQ001–REQ004, then REQ006–REQ019, with no REQ005.

### StrictDoc: two identifiers, MID (UUID) for machines and UID (free-form) for humans
- MID: "StrictDoc automatically generates MID fields whenever the document is written back to the file system" ([UG#L1354](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_01_user_guide.sdoc#L1354)). The generator is `MID(uuid.uuid4().hex)` ([S/strictdoc/helpers/mid.py#L11](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/strictdoc/helpers/mid.py#L11)).
  - Markdown: "On the first write-back, every node without a `MID` receives a freshly generated UUID. On subsequent reads, the persisted value is loaded and the node's machine identifier is treated as permanent." ([spec/Markdown.md#L333](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/spec/Markdown.md#L333))
- Why both: "Machine identifiers (MIDs) differ from and do not replace unique identifiers (UIDs)" and "MIDs increase the portability of requirements data. Even when UID naming conventions change or nodes are relocated, the MID continues to uniquely identify the original node." The guide continues: "we strongly recommend activating machine identifiers early in the project lifecycle" ([UG#L1415-L1450](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_01_user_guide.sdoc#L1415-L1450)).
  - The issue that introduced MIDs says: "Attaching review comments to requirements using their MID as reference, not UID which is more volatile." ([#1053](https://github.com/strictdoc-project/strictdoc/issues/1053))
- UID: "StrictDoc does not impose any limitations on the format of a UID" ([UG#L1464](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_01_user_guide.sdoc#L1464)).
  - Auto-assignment is sequential: "the requirements will get the UIDs of `REQ-001`, `REQ-002`, ..." ([UG#L3046-L3050](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_01_user_guide.sdoc#L3046-L3050)).
  - A short-hash mask was considered: "`md5` or `SHA1` … longer but not too long hash identifiers, similar to commit hashes" ([#1081](https://github.com/strictdoc-project/strictdoc/issues/1081)).
  - UIDs do change: "Possible changes to node UIDs. If a node UID changes, for example due to a change in project conventions, StrictDoc cannot reliably determine whether the node has been modified or relocated" ([UG#L5583](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_01_user_guide.sdoc#L5583)).
  - Prefix schemes grow with projects: [#3129](https://github.com/strictdoc-project/strictdoc/issues/3129) asked for `SDD-REQ-1`, `SDD-LLR-REQ-1`.
- Relations reference UIDs by default: "For `TYPE: Parent` and `TYPE: Child` relations, the `VALUE` attribute contains a parent/child's requirement `UID`" ([UG#L1676-L1690](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_01_user_guide.sdoc#L1676-L1690)).
  - MID-based relations (`RELATION_FIELD: MID`) were added in 2025-Q4 for the Linux-kernel requirements template ([test input](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/tests/integration/features/sdoc/RELATION_FIELD/01_mid_based_relation/input.sdoc), [PR #2566](https://github.com/strictdoc-project/strictdoc/pull/2566)). The option is not in the user guide.
  - Editing them in the UI is still open: "Using MID as a relation field has to be implemented in the UI" ([#2580](https://github.com/strictdoc-project/strictdoc/issues/2580)).
- Dogfood: 1,143 32-hex MIDs across `docs/*.sdoc`, with no duplicates. Several in `docs/` are hand-typed (see §8). Requirements carry UIDs such as `SDOC-SRS-18` with document `PREFIX: SDOC-SRS-`.

### Sphinx-Needs: manual IDs, or a generated hash of the title
- "If you do not specify the id option, we calculate a short hash value based on the title … If you don't change the title, the id will work for all upcoming documentation generations." ([need.rst#L91-L93](https://github.com/useblocks/sphinx-needs/blob/cf01110363215872d65691b9900bdadac82adfa7/packages/sphinx-needs/docs/directives/need.rst#L91-L93))
  - The code is `hashlib.sha1(hashable_content…)…`, then `return f"{type_prefix}{hashed[: config.id_length]}"` ([api/need.py#L2180-L2183](https://github.com/useblocks/sphinx-needs/blob/cf01110363215872d65691b9900bdadac82adfa7/packages/sphinx-needs/src/sphinx_needs/api/need.py#L2180-L2183)). The default length is 5 ([configuration.rst#L237](https://github.com/useblocks/sphinx-needs/blob/cf01110363215872d65691b9900bdadac82adfa7/packages/sphinx-needs/docs/configuration.rst#L237)).
  - For `needs_id_from_title`: "The user needs to ensure the uniqueness of the given title" ([configuration.rst#L2277](https://github.com/useblocks/sphinx-needs/blob/cf01110363215872d65691b9900bdadac82adfa7/packages/sphinx-needs/docs/configuration.rst#L2277)).
- The default `needs_id_regex` is `^[A-Z0-9_]{5,}` ([#L2685](https://github.com/useblocks/sphinx-needs/blob/cf01110363215872d65691b9900bdadac82adfa7/packages/sphinx-needs/docs/configuration.rst#L2685)). There is an opt-in `needs_id_required` ([#L2225-L2256](https://github.com/useblocks/sphinx-needs/blob/cf01110363215872d65691b9900bdadac82adfa7/packages/sphinx-needs/docs/configuration.rst#L2225-L2256)).
- Dogfood uses mnemonic IDs: `:id: FE_DEF`, `FE_C_SUPPORT` ([sphinx-codelinks features.rst#L10-L11](https://github.com/useblocks/sphinx-needs/blob/cf01110363215872d65691b9900bdadac82adfa7/packages/sphinx-codelinks/docs/components/features.rst#L10-L11)).
- Community position on GUIDs: "Unlike database-centric systems, docs-as-code relies on human-readable IDs instead of GUIDs." ([discussion #1088](https://github.com/useblocks/sphinx-needs/discussions/1088))
- A maintainer on packing more into an ID (versions): "having a single string encapsulate multiple pieces of information is always problematic to parse" ([#1352 comment](https://github.com/useblocks/sphinx-needs/discussions/1352#discussioncomment-11383169)).

**[Inference]** No tool uses a random UUID as the identifier humans read and type. Doorstop considered uuid4 and preferred a server. StrictDoc uses uuid4 only for its machine identifier. The proposal's UUIDv4 is what StrictDoc calls a MID, but used as the only identifier and as the reference.

## 3. Link types and direction

All three tools store the link on the child, pointing up. The reverse direction is computed.

- **Doorstop.**
  - `links` is "A list of links to parent item(s)". A link stores "the parent item UID and the fingerprint of the parent when it last reviewed" ([item.md#L191-L225](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/docs/reference/item.md#L191-L225)).
  - Reverse links are computed: `find_child_links` "Get a list of item UIDs that link to this item (reverse links)" ([item.py#L780-L793](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/doorstop/core/item.py#L780-L793)). The publisher emits "Child links:" from that computation ([publishers/markdown.py#L346-L356](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/doorstop/core/publishers/markdown.py#L346-L356)).
  - There is one link type. A document has a single `parent` document ([document.md#L35-L39](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/docs/reference/document.md#L35-L39)).
- **StrictDoc.**
  - Types are `Parent`, `Child` and `File`, optionally with roles. "In most requirements projects, only the Parent relations should be used, possibly with roles. The Child relation should be used only in specific cases." ([UG#L1676-L1704](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_01_user_guide.sdoc#L1676-L1704)) Another passage: "**TL;DR** If there is no compelling reason to use the Child relations, avoid using them." ([#L2358](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_01_user_guide.sdoc#L2358))
  - Reverse labels live in the grammar only: "The reverse name of a role, if needed, is configured in the grammar with `REVERSE_ROLE`. It is not repeated in individual requirement relations." ([#L1752](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_01_user_guide.sdoc#L1752))
  - Dogfood (my count over the six requirement documents `strictdoc_20/21/22/28/40/41`): 235 `Parent` relations, 0 `Child`, 0 roles.
  - In L2, 41 of 133 requirements have two or more parents. 21 parent links point into the separate root document `DO178-*`, a sibling of L1, not an ancestor.
- **Sphinx-Needs.**
  - Any number of declared link types, each with `incoming`/`outgoing` labels ([configuration.rst#L1171-L1172](https://github.com/useblocks/sphinx-needs/blob/cf01110363215872d65691b9900bdadac82adfa7/packages/sphinx-needs/docs/configuration.rst#L1171-L1172)). "a need holds its links and back links (`<name>_back`)" ([#L1224](https://github.com/useblocks/sphinx-needs/blob/cf01110363215872d65691b9900bdadac82adfa7/packages/sphinx-needs/docs/configuration.rst#L1224)), and `target_types` restricts targets ([#L1243](https://github.com/useblocks/sphinx-needs/blob/cf01110363215872d65691b9900bdadac82adfa7/packages/sphinx-needs/docs/configuration.rst#L1243)).
  - Back links are computed: "Backlinks are already first-class in `NeedItem`. A parallel `_backlinks` dict is maintained alongside `_links`" ([#1590 comment](https://github.com/useblocks/sphinx-needs/discussions/1590)).
  - Links can also be derived from prose: `[needs.links.mentions] derive = { kind = "content_links" }`, where "`mentions` links the needs that a need's text references" ([derived_fields.rst#L34-L41](https://github.com/useblocks/sphinx-needs/blob/cf01110363215872d65691b9900bdadac82adfa7/packages/sphinx-needs/docs/derived_fields.rst#L34-L41)).
  - StrictDoc's inline `[LINK: <uid>]` similarly "creates a traceable inline reference" ([spec/Markdown.md#L556](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/spec/Markdown.md#L556)).

Coverage checks need the computed reverse, and they arrived late:
- Doorstop warns when "An item in a document with child documents has no links from an item in one of its child documents" and offers `--strict-child-check` ([validation.md#L42-L75](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/docs/cli/validation.md#L42-L75)).
- Sphinx-Needs: "This is **not testable from the test side** … It must be expressed from the requirement side as an **incoming-link** constraint" ([#1590](https://github.com/useblocks/sphinx-needs/discussions/1590)). A proposal is open: [#2323](https://github.com/useblocks/sphinx-needs/issues/2323).

## 4. Rationale, decisions, superseded or inactive items

- **Rationale.**
  - StrictDoc: "A requirement should have a `RATIONALE` field that explains/justifies why the requirement exists." ([UG#L1599](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_01_user_guide.sdoc#L1599)) Dogfood coverage is partial: L1 34/69, L2 63/133, L3 10/44.
  - Doorstop: the maintainer wrote "Currently, `Item` does not have a `rationale` field. I'll have to think about whether this should be added or this feature should be left to custom project hooks." The issue was closed as not planned in 2026 ([#142](https://github.com/doorstop-dev/doorstop/issues/142)). The docs show rationale as a custom attribute ([publishing.md#L160-L195](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/docs/cli/publishing.md#L160-L195)) and a hook `if item.derived and not item.get('rationale')` ([scripting.md#L66-L67](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/docs/api/scripting.md#L66-L67)).
  - Sphinx-Needs has no built-in field.
- **Decisions.** No tool has a decision item kind.
  - StrictDoc's own design document declares a `DESIGN` element with only MID/UID/TITLE/STATEMENT ([strictdoc_25_design.sdoc#L45](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_25_design.sdoc#L45)).
  - One L2 requirement is really a design choice and is flagged as such: `SDOC-SRS-71` "StrictDoc shall generate RST markup to HTML using Docutils", with COMMENT "TBD: Move this to design decisions." ([L2#L1790-L1800](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_21_l2_high_level_requirements.sdoc#L1790-L1800)).
  - Sphinx-Needs maintainers write decisions as a prose section of a design document. It has "## 0. Decision record", "**The alternatives, one measured line each.**" and a consequences line, "The cost, stated plainly" ([design/needstable-contract.md#L12-L59](https://github.com/useblocks/sphinx-needs/blob/cf01110363215872d65691b9900bdadac82adfa7/packages/sphinx-needs/design/needstable-contract.md#L12-L59)).
- **Inactive or superseded items.**
  - Doorstop `active`: "Only active items are included when the corresponding document is published. Inactive items are excluded from validation." ([item.md#L75-L82](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/docs/reference/item.md#L75-L82))
  - A link to an inactive parent is an ERROR and an inactive child is a WARNING ([validation.md#L37-L49](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/docs/cli/validation.md#L37-L49)), "because "upward" links are the responsibility of that item" ([#575](https://github.com/doorstop-dev/doorstop/issues/575)). Moving an item is modelled as "Mark the source item as inactive" ([#429](https://github.com/doorstop-dev/doorstop/issues/429)).
  - StrictDoc and Sphinx-Needs use the free `STATUS`/`status` field. Neither has a dedicated superseded link.
  - Sphinx-Needs `:delete:` is not lifecycle. It exists so "a user [can] have multiple need-objects with the same id" ([need.rst#L240](https://github.com/useblocks/sphinx-needs/blob/cf01110363215872d65691b9900bdadac82adfa7/packages/sphinx-needs/docs/directives/need.rst#L240)).
- **Change impact (suspect links).** All three tools have, or are adding, a way to flag children whose parent changed after review:
  - Doorstop: "The link fingerprint is used by Doorstop to detect when a parent item is changed" ([item.md#L222](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/docs/reference/item.md#L222)).
  - Sphinx-Needs: a `fingerprint` field plus a link condition, `:links: REQ_1[fp == "3f9a…"]` ([derived_fields.rst#L1156-L1182](https://github.com/useblocks/sphinx-needs/blob/cf01110363215872d65691b9900bdadac82adfa7/packages/sphinx-needs/docs/derived_fields.rst#L1156-L1182)); see also [#685](https://github.com/useblocks/sphinx-needs/issues/685) and [#1352](https://github.com/useblocks/sphinx-needs/discussions/1352).
  - StrictDoc: a requested VERSION on nodes and relations ([#2168](https://github.com/strictdoc-project/strictdoc/issues/2168), [discussion #1808](https://github.com/strictdoc-project/strictdoc/discussions/1808)).

## 5. Verification and tests (informational: code↔doc linkage is out of scope)

All three put the link on the test side, pointing at requirement IDs:
- Sphinx-Needs: `@add_test_properties(partially_verifies=["REQ_1", "REQ_2"], …)` on the pytest function ([sphinx-test-reports/docs/pytest.rst#L234-L260](https://github.com/useblocks/sphinx-needs/blob/cf01110363215872d65691b9900bdadac82adfa7/packages/sphinx-test-reports/docs/pytest.rst#L234-L260)).
- StrictDoc: `@relation(REQ-1, scope=file)` markers in source, or `File` relations on the requirement ([UG#L3195-L3330](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_01_user_guide.sdoc#L3195-L3330)). Test reports are imported as nodes ([#L5713](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_01_user_guide.sdoc#L5713)).
- Doorstop: a TST document whose items link to REQ items ([D/reqs/tutorial/TUT002.yml](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/reqs/tutorial/TUT002.yml)), plus `references` from an item to files ([item.md `references`](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/docs/reference/item.md)).

**[Inference]** Whatever ID the proposal picks will be typed into test code. A 36-character UUID there costs the same readability as in the docs (§7).

## 6. Document vs item lifecycle

- No tool has a document-level status.
  - Doorstop documents carry only settings and custom attributes. The dogfood uses `major`/`minor` defaults ([D/reqs/.doorstop.yml](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/reqs/.doorstop.yml)).
  - StrictDoc documents have VERSION/DATE from git macros and `ROOT` ([UG#L733-L790](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_01_user_guide.sdoc#L733-L790)).
- Item lifecycle exists in all three: Doorstop `active`, StrictDoc `STATUS` ("Currently, only has an effect on the Project Statistics screen", [UG#L1283](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_01_user_guide.sdoc#L1283)), and Sphinx-Needs `status` ("A need can only have one status", [need.rst#L99](https://github.com/useblocks/sphinx-needs/blob/cf01110363215872d65691b9900bdadac82adfa7/packages/sphinx-needs/docs/directives/need.rst#L99)).
- StrictDoc dogfood: most not-yet-done items sit in a separate Backlog document (27/27 `Backlog`), so lifecycle is mostly handled by which document an item is in. Mixing within one document still occurs: L1 has 67 `Active` and 2 `Draft`, and the DO-178 document has 16 `Active` and 3 `Backlog`.

## 7. Human readability on GitHub when items reference other items

| | In source (what GitHub shows) | Generated output |
|---|---|---|
| Doorstop | `links: - REQ003: 9TcFUz…` (short UID + fingerprint, no title) ([TUT001.yml](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/reqs/tutorial/TUT001.yml)) | "Links will also include the header text" ([item.md#L143](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/docs/reference/item.md#L143)); emits `[{u} {h}]({p}.md#{l})` ([markdown.py#L140](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/doorstop/core/publishers/markdown.py#L140)) |
| StrictDoc | `VALUE: SDOC-SSS-88`, `[LINK: MD-21]`; Markdown meta fields use backslashes "to ensure that, when browsing in non-StrictDoc Markdown browsers, the meta fields are rendered close to each other" ([UG#L5257](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_01_user_guide.sdoc#L5257)) | LINK shows the linked node's title ([UG#L2570-L2580](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_01_user_guide.sdoc#L2570-L2580)); "only show parent or child links if both requirements … have `UID` defined" ([#L1704](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_01_user_guide.sdoc#L1704)) |
| Sphinx-Needs | `:links: REQ_LINK_1`, `` :need:`roles_req_1` `` | "The role `:need:` will add title, id and a link to the need … without the need to keep title and link location manually in sync." ([roles.rst#L14-L16](https://github.com/useblocks/sphinx-needs/blob/cf01110363215872d65691b9900bdadac82adfa7/packages/sphinx-needs/docs/roles.rst#L14-L16)) |

GitHub itself:
- It anchors headings only. "You can link directly to any section that has a heading", and anchors are derived from heading text ("Letters are converted to lower-case. Spaces are replaced by hyphens").
- "You can use standard HTML anchor tags" for custom anchors, but these "will not be included in the document outline" ([GitHub Docs, basic formatting syntax](https://docs.github.com/en/get-started/writing-on-github/getting-started-with-writing-and-formatting-on-github/basic-writing-and-formatting-syntax)).

**[Inference]** All three keep source readable through short, human-meaningful IDs, and add titles only in generated output. None expects a reader to understand a bare reference from the source alone, but all keep that reference short enough to recognise and type. In the proposal, the `- ID:` line is not an anchor and the heading anchor is the title slug. A UUID reference in prose or in `Derived from` is therefore neither recognisable nor clickable on GitHub.

## 8. Documented pain points

| Area | Evidence |
|---|---|
| Sequential IDs collide across branches/repos | Doorstop [#84](https://github.com/doorstop-dev/doorstop/issues/84) (fixed with a reservation server), [#233](https://github.com/doorstop-dev/doorstop/issues/233) ("when it's time to merge, it becomes a mess") |
| The server workaround is fragile | in-memory counter ([server/main.py#L29](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/doorstop/server/main.py#L29)); "basically undocumented" ([#233](https://github.com/doorstop-dev/doorstop/issues/233)) |
| Content- or title-hash IDs are unstable | Sphinx-Needs: ID valid only "If you don't change the title" ([need.rst#L93](https://github.com/useblocks/sphinx-needs/blob/cf01110363215872d65691b9900bdadac82adfa7/packages/sphinx-needs/docs/directives/need.rst#L93)); users want custom generators ([#692](https://github.com/useblocks/sphinx-needs/issues/692), [#728](https://github.com/useblocks/sphinx-needs/issues/728)) |
| UUIDs still get duplicated in real use | StrictDoc [#1865](https://github.com/strictdoc-project/strictdoc/issues/1865): "the document MID is not unique … It is nearly impossible to find the offending requirement". **[Inference]** The log lists `isa_assessment.sdoc` and `index.sdoc` twice, which suggests a copied file, not a random collision. |
| UUIDs typed by hand are not random | StrictDoc's own `spec/Markdown.md`: MIDs `1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d`, `2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e`, `1a8b12341e2f3a4b5c6d7e8f9a0b1c2d` ([#L16](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/spec/Markdown.md#L16), [#L36](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/spec/Markdown.md#L36), [#L280](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/spec/Markdown.md#L280)). I count about 31 of 35 node MIDs there as sliding-hex patterns. Also `7b6c5d4e3f2a1b0c9d8e7f6a5b4c3d2e` ([UG#L4710](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_01_user_guide.sdoc#L4710)) and `f9e8d7c6b5a4039281706f5e4d3c2b1a` ([release notes#L777](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_04_release_notes.sdoc#L777)). The generator would emit `uuid4().hex`, so **[Inference]** these were typed, not generated. |
| Single parent document is too strict | Doorstop [#561](https://github.com/doorstop-dev/doorstop/issues/561) ("Multiple parents … should be allowed"), open PR [#569](https://github.com/doorstop-dev/doorstop/pull/569) ("mapped" documents for cross-cutting risk requirements) |
| Moving items changes prefix-bound IDs | Doorstop [#429](https://github.com/doorstop-dev/doorstop/issues/429) |
| Suspect or changed-parent detection is wanted everywhere | Doorstop link fingerprints; Sphinx-Needs [#685](https://github.com/useblocks/sphinx-needs/issues/685), [#1352](https://github.com/useblocks/sphinx-needs/discussions/1352); StrictDoc [#2168](https://github.com/strictdoc-project/strictdoc/issues/2168) |
| Incoming-link coverage checks are hard | Sphinx-Needs [#1590](https://github.com/useblocks/sphinx-needs/discussions/1590), [#2323](https://github.com/useblocks/sphinx-needs/issues/2323) |
| Duplicate IDs under parallel or incremental builds | Sphinx-Needs [#2087](https://github.com/useblocks/sphinx-needs/issues/2087), [#2100](https://github.com/useblocks/sphinx-needs/issues/2100), [#2391](https://github.com/useblocks/sphinx-needs/issues/2391) (moving a need between documents gives a false `duplicate_id`) |
| Rationale not modelled | Doorstop [#142](https://github.com/doorstop-dev/doorstop/issues/142), not planned |
| Implicit kind detection misfires | StrictDoc Markdown had to add explicit `**Type**`: "without `**Type**: SECTION` the reader would mis-classify a SECTION node as a REQUIREMENT on the next read" ([spec/Markdown.md MD-26](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/spec/Markdown.md)) |

---

## Answers

### (a) Gaps the tools show matter in practice

1. **No human-facing form of a reference (high).**
   - Every tool keeps references short and human-meaningful in source and renders the title next to them in output (§7).
   - StrictDoc, the only one with UUIDs, keeps them as a machine identifier beside a human UID, and references go by UID by default (§2).
   - The proposal makes the UUID the only reference, with no rule for how humans see what it points to.
   - Constraint 3 (IDs only, never title text) is not the problem: the tools also reference by ID only. The missing piece is a rendering rule. **[Inference]**
2. **ID generation is not specified as tool-only (high).** "Assigned at creation" does not say by whom.
   - StrictDoc fills missing MIDs on write-back (MD-24), and its own spec still contains typed, patterned MIDs (§8).
   - With agents writing docs, typed UUIDs are the first failure. **[Inference]**
   - Suggested ID rule: generated by the tool, never typed. Allow `- ID:` to be absent in an unsaved draft so the tool fills it.
3. **Copy-made duplicates are not addressed (medium).** UUIDs remove branch collisions but not copy-paste duplicates (StrictDoc #1865). The rule "unique across the bundle" needs a stated resolution: the original keeps the ID and the copy gets a new one. **[Inference]**
4. **`Derived from` limited to ancestor docs (medium).**
   - Real specs derive from several sibling sources: StrictDoc L2 → L1 and DO-178 roots; 41/133 items have 2+ parents.
   - Doorstop's single-parent tree produced #561/#569.
   - **[Inference]** zipbul cross-cutting domains (security, performance) will hit this the first time a Feature must satisfy a non-ancestor Domain requirement. Allowing any Project/Domain requirement as a target, while keeping Feature→Feature forbidden, would cover it.
5. **Removing a referenced item leaves a dangling UUID (medium).**
   - Doorstop keeps withdrawn items as `active: false`, so children get an ERROR instead of an unknown ID.
   - The proposal deletes items ("git keeps history"). A dangling UUID carries no title, so diagnosis needs git archaeology. **[Inference]**
   - Suggested trace rule: an item may be removed only in the same change that re-points or removes every reference to it.
6. **No "intentionally parentless" marker (low).**
   - Doorstop has `derived: true` and warns on "A normative, non-derived item in a child document has no links" ([validation.md#L43](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/docs/cli/validation.md#L43)). StrictDoc has `ROOT` documents.
   - StrictDoc's L2 has 18/133 requirements with no parent and no way to say whether that is intended. **[Inference]**
   - This matters only if orphan checking is ever wanted (validators are out of scope).
7. **Item-level status (low to medium, owner's call).**
   - All three tools have one; none has a document status.
   - StrictDoc's dogfood mostly isolates unfinished items in a separate document, which supports the proposal's per-document approach, but still mixes `Draft`/`Backlog` into active documents in two places.
   - **[Inference]** A Feature doc that gains one proposed requirement will face this. An optional Status, omitted when it equals the document's, would cover it.
8. **Change impact (out of scope now; note for the format).**
   - All three tools converge on a fingerprint or version stored on the child's link.
   - If this is ever added, keep it out of the ID string (Sphinx-Needs maintainer, §2) so `Derived from` can later take a separate field.

**Flag on constraint 5 (wording, not substance).** "Hash or UUID" is safe only if the hash input is random or fixed at creation. Content- or title-derived hashes change on edit and collide on equal titles, as in Sphinx-Needs (§8).

**Terminology (low).** Doorstop's `derived: true` means the opposite of the proposal's field: "Doorstop does not expect parent links on derived items" ([item.md#L92](https://github.com/doorstop-dev/doorstop/blob/b91a93147247965e3f241186e81a3519a987b6a3/docs/reference/item.md#L92)). StrictDoc uses `Parent` with role `Refines`. "Derived from" may mislead readers who know Doorstop or RE usage. **[Inference]**

### (b) What the tools show is unnecessary

- They confirm the self-review removals:
  - No tool stores reverse links (§3).
  - A separate Decisions field is not needed. Both Sphinx-Needs (`content_links`) and StrictDoc (`[LINK:]`) turn prose references into traceable links.
  - No tool has a fit-criterion field.
  - Extra item kinds are opt-in grammar in StrictDoc and Sphinx-Needs.
- One structured link type is enough. StrictDoc advises Parent-only, and its six requirement documents use 0 Child relations and 0 roles.
- **[Inference]** Nothing else in the proposal is shown unnecessary. The Decisions section with Alternatives/Consequences matches the Sphinx-Needs maintainers' own decision records. StrictDoc flags a design choice filed as a requirement as something to move out ("TBD: Move this to design decisions."). Rationale-per-item matches StrictDoc's reserved field. Partial rationale coverage in StrictDoc's dogfood (23–50%) supports keeping it optional, as the proposal does.
- **[Inference]** A bare UUID in prose is unambiguous to a parser (its pattern cannot be mistaken for other text). So "Follows decision <uuid>" can be harvested like Sphinx-Needs' `content_links` without markup, and the target's section gives the link its kind.

### (c) Is UUIDv4 + full-UUID reference + one-direction `Derived from` sound?

- **Identity: sound.**
  - It is the option Doorstop's own maintainer judged would "essentially "never" collide" (#84). It is what StrictDoc uses for MIDs, and StrictDoc recommends MIDs because they survive renames and moves.
  - Unlike Doorstop, an ID is not bound to a document, so moving an item between docs keeps it (#429 shows the alternative).
- **One-direction link: sound.** All three store child→parent and compute the reverse. The reverse view and coverage checks are tooling work, not format work.
- **Full-UUID reference: sound for machines, unsupported for humans.** No tool asks people to read or type UUID references. StrictDoc's MID-based relations are new, tied to a machine-managed template, and still lack UI editing (#2580).

**What breaks first [Inference, in likely order]:**
1. **Authoring without the tool.** A person or an agent types a UUID: patterned, wrong version nibble, or copied from another item. StrictDoc's own repo shows the first case, and #1865 shows the copy case.
2. **The first PR review on GitHub.** `Derived from: …` and "Follows decision 7107…" cannot be checked without a resolver. GitHub anchors are title slugs, so the UUID is not clickable, and the reviewer cannot tell a typo from a correct reference.
3. **The first deletion or cross-domain derivation** (gaps 4–5).

Mitigations within the approved constraints:
- Keep UUIDv4 as identity.
- Make generation tool-only.
- Require tool views (and optionally PR annotations) to render "title (uuid)" for every reference, as all three tools do in output.
- Optionally add `<a id="<uuid>"></a>` per item so `[...](doc.md#<uuid>)` links resolve on GitHub. I have not checked this against OKF v0.2.
- A second human UID (the StrictDoc model) is the other path, but it brings back mutable identifiers ([UG#L5583](https://github.com/strictdoc-project/strictdoc/blob/54aeb144c4105d7b35645e027769254941c967a7/docs/strictdoc_01_user_guide.sdoc#L5583)) and a second uniqueness rule. Not recommended unless review friction proves it necessary.
