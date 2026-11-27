---
name: emberdeck-write-document
description: Writes, changes or removes a specification document of this repository's emberdeck bundle in `docs/`. Use when the product is to do something new, do something differently or stop doing something, before any code for it changes, and when an `emberdeck check` finding names a document.
allowed-tools: Bash(emberdeck check *) Bash(emberdeck status *)
---
<!-- Written by emberdeck install; changes are overwritten. -->

# Write a document

The bundle in `docs/` specifies what the product does, and code is built only from its confirmed documents.
`emberdeck check docs` decides every rule a program can decide; each finding names the problem and the rule or
condition behind it. Step 4 is what only you can judge. A document you write stays a draft until the skill
`emberdeck-confirm-document` confirms it.

## Steps

1. **Record the discussion.** Write what you and the user settled to a file outside `docs/`, at a path you choose, and
   cite that file as a source of every choice it settled. When the document needs a choice nobody made, ask the user
   and record the answer as a decision that cites the record.
   Done when every product choice in the text is in the record or in a decision.

2. **Write.** Read `references/format.md` first, and again after a conversation summary. Then:
   - **A new document:** copy the template of its type from `references/templates.md` and fill it. Keep
     `status: draft`, give each new item a new lowercase UUIDv4, and cite the discussion's record as a source. Add the
     document to the `index.md` of its directory and an entry to `docs/log.md`.
   - **A change:** edit the document, then run `emberdeck check docs`. In every document it names with a
     `trust-status` or `trust-verified` finding, and only there, replace the three `verified` lines with
     `status: draft`; marking any other confirmed document draft is itself a finding.
   - **A removal:** delete the item and add a Removal entry to `docs/log.md` as rule 12 says. Code that declares a
     removed requirement then has a `code-id` finding; change that code with the skill
     `emberdeck-implement-requirement`.

3. **Check.** Run `emberdeck check docs` and correct the documents until it prints nothing. Exit 1 means findings:
   one JSON line each, with `path`, `line`, `check` and a `message` naming the problem and its rule or condition.
   Exit 2 means `docs` could not be read.
   Done when it prints nothing and exits 0.

4. **Judge.** Read each document you wrote or changed against these questions; each rule is in
   `references/format.md`. Correct the document wherever the answer is no.
   - Rule 1: does every item keep its ID through the edit, and did each split or merge remove the originals and create
     new items?
   - Rule 2: does every item reference each item whose change could make it wrong?
   - Rule 3: does each Parents entry name a requirement this one refines?
   - Rule 4: is every item whole, so that no other item depends on only part of it?
   - Rule 5: does every rule state only what its source says, with the team's choices and readings as decisions?
   - Rule 6: does every requirement state who must do what, and when, referencing the rules and decisions it carries
     out?
   - Rule 7: does every requirement Statement hold one obligation?
   - Rule 8: does every requirement state its trigger and observable outcome, and where they apply its default and its
     outcome on failure or empty input?
   - Rule 8a: does each general requirement exclude the case of its exception and reference the requirement that
     covers it?
   - Rule 8b: while a reading is open, does every requirement it touches state only behaviour that holds under every
     candidate?
   - Rule 9: is every claim that cites a source supported by it?
   - Rule 11: is every decision in `# Decisions`?
   - Rule 12: does each Removal entry say where the item was, what it said, why it went and what replaces it?
   - Rule 13: are the existing entries of `docs/log.md` unchanged?
   - Rule 14: does every requirement state intended behaviour, with each known gap in Open issues?
   - Sections: does every item sit in the document whose scope it belongs to?
   - Use cases: does every step where the product or its staff act reference the requirements that govern it, or
     carry `(no requirement yet)`?
   Done when every answer is yes.

5. **Review the flags of a change.** Run `emberdeck status --bundle docs`. For each document whose line shows
   `"flagged":true`, run `emberdeck status <document> --bundle docs` and review each entry of its `flags` by rule 15:
   the flagged use cases' conditions, return points and examples; the exceptions that point to a flagged requirement;
   the Terms that mention the changed item; the Purpose prose on scope and non-goals; and any case no item covers yet.
   Correct what no longer holds.
   Done when every flag is reviewed.

6. **Hand over.** Confirm each draft document yourself with the skill `emberdeck-confirm-document`: any agent may
   confirm any document, including one it wrote.

## Report

Tell the user the documents you wrote, changed or removed, the path of the discussion's record, the choices you asked
about, and that the next skill is `emberdeck-confirm-document`.
