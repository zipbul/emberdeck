## Code review

- **Unit:** the declaring file. Without a parser the file is the smallest unit that can be fingerprinted; a change
  anywhere in it re-opens all its code links, and the reviewer dismisses the false ones.
- **Record:** `<bundle>/.emberdeck/code/<path>.json`, `<path>` relative to the scanned directory, written and removed
  only by `emberdeck confirm`: the record's schema and fingerprint versions, the file's path and fingerprint, the ID and
  item context fingerprint of each reviewed code link, the actor and the time.
- **Item context**, what a code link is reviewed against. For the requirement a code link names, each text with its
  kind:
  - the exact bytes of the requirement and of every item reached from it through links, inline or reference-style, at
    any depth, each from its heading to the next heading of level 1 or 2, or to the end of the document, without the
    footnote and link reference definitions in between. A link to an item of the same document counts. A link other
    than a term link to another concept document that names no item of it reaches every item of that document and adds
    that document's fingerprint, as a record of the document binds it, not its closure. A term link reaches only the
    term definition it names. Links to `index.md` or `log.md`, images, link-shaped text in code and links that leave
    the bundle reach nothing;
  - each Open issues bullet whose `Affects:` names a reached requirement, with what its links outside its `Affects:`
    reach;
  - each term definition that a term link of a text of the context names, with what its links reach;
  - project.md's BCP 14 declaration, with what its links reach;
  - the footnote and link reference definitions the texts of the context use.

  Not included: other Purpose prose, use cases, other items of the same documents, the items an Open issues bullet
  names only after its `Affects:`, and term definitions no text of the context links.
- **Changes outside the item context reach the code through the document review.** A change to a document ends its
  confirmation; `emberdeck confirm <file>` refuses a file that declares a requirement of a document that is not
  buildable; the document review applies the format's rules on what belongs, on open questions and on finishing a
  change, and the item it corrects re-opens its code.
- **States of a code link:** reviewed; new, not in the record; changed, with one reason when the file changed and
  another when its item context changed; removed, reviewed and gone because its declaration, its file or the file's
  place in the scan went.
- **Token of a file:** over its path, its fingerprint or its absence, its current code links with their item context
  fingerprints, and the fingerprint of its current code record.
- **`emberdeck confirm --by <actor> <file> --if-match <token>`** refuses on another token, on a `code-token`,
  `code-id` or `code-kind` finding in the file, when the ID of one of its declarations is the ID of two items, when a
  requirement it declares sits in a document that is not buildable, and on an actor it does not accept. It writes the
  current state, or, when the file has no current code link, removes its record and each directory under
  `.emberdeck/code` that this leaves empty, and prints a receipt; it writes no document. A removed code link is cleared
  only by a review, never by a hand edit or by disappearing.
- **What a code review attests:** the reviewer read the file against every current and removed code link and found each
  current declaration on code that carries out or tests its requirement, or recorded the gap as an Open issues bullet
  whose `Affects:` names the requirement. It does not confirm a document, prove conformance or cover undeclared code.
- **Blocking:** an unreviewed code link is an open review. It fails neither `emberdeck check` nor the exit status of
  `emberdeck status`; `emberdeck check --strict`, which a merge requires, fails on it.
