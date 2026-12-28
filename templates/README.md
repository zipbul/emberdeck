# Templates

Document templates of the emberdeck document format. `emberdeck new` creates each document, with its entries in
`index.md` and `log.md`, and each rule, decision and requirement; an agent writes the other sections as these templates
show them.

| File | Used for |
|---|---|
| `project.md` | `docs/project.md` (type Project); its Purpose holds the BCP 14 declaration |
| `domain.md` | `docs/<domain>/<domain>.md` (type Domain) |
| `feature.md` | `docs/<domain>/<feature>.md` (type Feature) |
| `index.md` | `docs/index.md` and any directory index (OKF §8) |
| `log.md` | `docs/log.md` (OKF §9) |

The concept templates have the same sections, but for Requirements, which only `feature.md` has; sections and optional
fields are deleted when empty. Optional fields: a rule's Rationale, a decision's Consequences, a requirement's Parents.
The agent replaces each placeholder, as the format's section Placeholders defines it, with the content it asks for, and
each `{{uuid}}` of a reference with the ID of the item it names.
