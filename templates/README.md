# Templates

Document templates of the emberdeck format, proposal v15 (`research/2026-11-07-doc-format/review/proposal-v15.md`),
approved by the owner on 2026-11-09. The tool copies these when it creates a document.

| File | Used for |
|---|---|
| `project.md` | `docs/project.md` (type Project); its Purpose holds the BCP 14 declaration |
| `domain.md` | `docs/<domain>/<domain>.md` (type Domain) |
| `feature.md` | `docs/<domain>/<feature>.md` (type Feature) |
| `index.md` | `docs/index.md` and any directory index (OKF §8) |
| `log.md` | `docs/log.md` (OKF §9) |

All three concept templates have the same sections; sections and optional fields are deleted when empty. Optional
fields: a rule's Rationale, a decision's Consequences, a requirement's Parents. Placeholders are in `<angle brackets>`;
`<uuid>` is filled by the tool.
