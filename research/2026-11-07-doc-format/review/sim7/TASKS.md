# sim7: authoring and maintenance under proposal v7

Purpose: test v7 in use before anyone calls it final. Each task targets a v7 change or a v6 rule whose cost was claimed but not measured.

Material: the sim5 bundle (v5 format, content about zipbul's conditional-request and CORS middlewares), mechanically converted to v7 by `convert7.py`
(ID anchors, anchor links, Open issues with `Affects:`, `- Illustrates:`). Judgment parts are left to T1. zipbul's repository is not read.
The changes in T2-T5 are hypothetical; they test the format, not zipbul.

| Task | What | v7 rules under test |
|---|---|---|
| T1 | Bring the converted bundle into conformance with v7 without changing what it says zipbul does | rule 6 (public interface), rule 7 (security, compatibility), uniform sections, Terms scope |
| T2 | Security change: reject unanchored origin `RegExp`s at boot with a new `CorsErrorReason` `UnanchoredOriginPattern`; breaking for existing apps | rules 5, 6, 7; IDs; Open issues |
| T3 | Reversal of T2: a source-string check gives false assurance (`/^https:\/\/a\.com\|evil$/` passes yet matches `xevil`); the check and the reason are dropped; anchoring becomes the application's responsibility | rule 7 (accepted risk), rule 9 (removal), IDs never change |
| T4 | Move `docs/security/` to `docs/http/security/` (subdomain) | rule 2 (anchor links, same-doc fragment links), index.md, log.md |
| T5 | New Feature doc from scratch: hypothetical `@zipbul/request-id` middleware | the whole template for authoring, rules 6 and 7 on new content |

Outputs: the workspace git history (one commit per task) copied to `sim7/docs` and `sim7/history.txt`; the friction log `sim7/friction.md`.
