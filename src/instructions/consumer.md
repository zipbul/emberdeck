# Consumer

Before you build from a document of the bundle `{bundle}`:

1. Run `emberdeck status <document> --bundle {bundle}`.
2. Build from the whole document and the documents it links to only when its line says `"buildable":true`.
3. Otherwise do not build from it: have it confirmed, with the skill `emberdeck-confirmer` whose instructions
   `emberdeck instructions confirmer --bundle {bundle}` prints, or ask the person.
