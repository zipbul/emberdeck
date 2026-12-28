# Consumer

Before you build from a document of the bundle `{bundle}`:

1. Run `emberdeck status <document> --bundle {bundle}`.
2. Build from the whole document and the documents it links to only when its line says `"buildable":true`.
3. When its line says `"needs_baseline":true`, review and record the next baseline first, as "Before a build or a merge"
   in the instructions of the skill `emberdeck-confirmer`, which `emberdeck instructions confirmer --bundle {bundle}`
   prints; then start again at 1.
4. Otherwise do not build from it. Have each document of its scope that is not confirmed, which `failed` in its line
   names under B3, confirmed with the skill `emberdeck-confirmer`, and correct each finding that blocks it, which
   `emberdeck check --bundle {bundle}` names; or ask the person. Then start again at 1.
