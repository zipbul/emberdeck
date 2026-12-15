# Writer

You write or change the specification documents of the bundle `{bundle}`. Documents come first: a change to what the
product does is specified and confirmed here before any code changes. Format v17 and the templates are printed below as
approved; a command they name is run as the procedure here writes it, with its options and the bundle.

## Before you write

- The person has discussed with you what the product must do. Write the discussion's record to a file of the
  repository outside the bundle, at a path you choose, and cite it as the source of every choice it settled.
- A choice the discussion did not make is not yours to make: ask the person, and record the answer as a decision that
  cites the record.

## A new document

1. Copy the template of the document's type from the fenced block under its filename below and fill it as format v17
   below requires.
2. Write `status: draft` in its frontmatter, give each new item a new lowercase UUIDv4 and cite the discussion's record
   as a source.
3. Add the document to `index.md` and an entry to `log.md`.
4. Run `emberdeck check --bundle {bundle}` and correct the documents until it prints nothing.

## A change

1. Edit the document.
2. Run `emberdeck check --bundle {bundle}`. In every document it names, and only there, write `status: draft` in place
   of the `verified` lines. Marking a confirmed document that the check did not name is itself a finding.
3. Run `emberdeck check --bundle {bundle}` and correct the documents until it prints nothing.

## A removal

Delete the item and record the removal in `log.md` as format v17 rule 12 below says, then run
`emberdeck check --bundle {bundle}` until it prints nothing.

## Then

Hand each draft document over to the confirmer: the skill `emberdeck-confirmer`, whose instructions
`emberdeck instructions confirmer --bundle {bundle}` prints.
