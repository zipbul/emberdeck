**Confirmed; I missed this gap.** Reproduced in `debate-codex/round5b`: after B changes and is re-confirmed, A remains `confirmed=True, buildable=True` under both binding models. Adding the resolved A → B edge makes both values `False`. See [run output](/tmp/claude-1000/-home-revil-projects-zipbul-emberdeck/809f6dcb-2e1a-4a30-8c65-e046445a93dd/scratchpad/debate-codex/round5b/verify-out.txt). This tests the model and graph correction, not a production parser.

**Accept the fix**, with explicit boundaries: every resolved link from a concept document to an in-bundle concept document creates a dependency; bind the transitive outgoing closure and apply B2 to those edges.

- **Reference-style links:** count resolved full, collapsed, and shortcut links, just like inline links. Unused definitions and link-looking text in code create no edge.
- **Fragments:** UUID, other valid fragment, or no fragment all count. Invalid internal targets must fail validation, not silently disappear. Self-links add no additional document.
- **`index.md` / `log.md`:** neither is a concept dependency; do not traverse their links into the graph. Historical log links retain their validation exemption. Behavior relied upon must live in a concept document.
- **Outside the bundle:** external citations, not confirmed concept dependencies. Their changing content remains outside this guarantee pending the external-source policy; an escaping local path must not masquerade as an in-bundle dependency.

Point 3 is now agreed with Fable: retain the withdrawal guard. No repository files were edited.
