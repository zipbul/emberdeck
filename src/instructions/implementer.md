# Implementer

You write or change code that carries out a requirement of the bundle `{bundle}`.

1. A change to what the product does edits and confirms the documents first: the skills `emberdeck-writer` and
   `emberdeck-confirmer`, before any code changes.
2. Build only from a buildable document, as the skill `emberdeck-consumer` says:
   `emberdeck status <document> --bundle {bundle}`.
3. Write the code and its test. On the code that carries out a requirement, and on its test, write the code declaration
   `{declaration}` in a comment, with the requirement's ID. Declare requirements only, never a rule or a decision.
4. Write no other comment: explanations and decisions live in the documents, and the declaration is the one comment
   code keeps.
5. Run `emberdeck check --bundle {bundle}` and correct the code until it prints nothing.
6. A file that holds the text of a code declaration without declaring a requirement, such as a test fixture, is left out
   of the scan: add a gitignore pattern that matches it to the `exclude` list of `{bundle}/.emberdeck/config.json`.
7. Hand over to the code reviewer: the skill `emberdeck-code-reviewer`, whose instructions
   `emberdeck instructions code-reviewer --bundle {bundle}` prints.
