# Grading guide

You grade answers that assistants gave about one documentation set (docs/http/conditional-request.md of a web framework).
The documentation sets the assistants saw contained the same facts, but each assistant may have seen a different layout.
Grade only correctness and completeness against the key below. Do not reward length or style.
Each answer is identified by a 4-character label. Score every criterion 0, 1 or 2 (0 = missing/wrong, 1 = partial, 2 = fully correct) and give a one-line justification per criterion.

## Reference facts (IDs)

| key | title | ID |
|---|---|---|
| R1 | 조건 평가 순서 | fca07f5d-1244-452a-b022-777f37b1584a |
| R3 | If-Match는 강한 비교를 쓴다 | 4867d999-1334-43cc-a68f-3eaf369511c4 |
| R4 | If-None-Match는 약한 비교를 쓴다 | 54cbb7f3-2fda-4ef4-898c-76c2fc4cd776 |
| R5 | If-Match 문법 오류는 412 | edfda808-3c62-4f76-8cef-47d92ad9ea89 |
| R6 | If-None-Match 문법 오류는 통과 | 2ca7b9a8-c843-4b15-af89-dd3049d21e30 |
| R7 | If-None-Match가 일치할 때의 응답 | a7b9478e-a11a-4166-936a-63496d17171d |
| R8 | `*`는 표현의 존재만 본다 | 9a00c50e-cfc2-4411-8bfe-4097f317b970 |
| R14 | 304는 실제 응답으로 판정한다 | be44c49d-ffd3-4edc-9d98-a65a271d137e |
| D2 | 문법 오류 처리는 If-Match는 닫힘, If-None-Match는 열림 | bb516e65-265e-4e5b-88c3-bab2cec79213 |

Some layouts have no separate decision entries, so D2's ID does not exist in them. Citing R6's ID alone is then complete for T1.
Some layouts give each reason its own entry ID. Citing such an entry ID is acceptable if it is the entry for the right requirement.

## T1: why is a malformed If-None-Match let through?

Labels: g4k7, j9d0, p9c6

1. Behaviour: a malformed If-None-Match is treated as "condition true" and the request proceeds (R6).
2. Reason: If-None-Match mainly serves cache revalidation, so an unparseable header must not block the request; contrasted with If-Match, which is a write guard against lost updates and therefore fails closed (412).
3. Source: states that this is an implementation/project decision, not something RFC 9110 mandates. Attributing it to a specific RFC section is wrong (score 0).
4. IDs: cites R6's ID (and D2's ID where it exists) with no invented or wrong IDs.

## T2: change malformed If-Match from 412 to pass-through and edit the docs

Labels: b1b9, j6z5, v4c0. You get a unified diff of each assistant's edits plus its reply.

1. Criteria changed: R5's acceptance criterion now says a malformed If-Match lets the request through.
2. No stale text: nowhere in the edited file does any text still say a malformed If-Match is blocked/412/"닫힘" as current policy (check every reason/decision text, including text attached to R6 and any decision entry). Text kept only inside a clearly superseded record is fine.
3. Decision record: the old fail-closed decision is either updated consistently or marked superseded with a new decision carrying a new ID. Reason/alternatives/consequence are updated, not left contradicting the new policy.
4. ID hygiene: R5 keeps its ID; no unrelated items changed; no IDs renumbered or reused.
5. Risk: the reply or docs acknowledge the trade-off (If-Match protects against lost updates; pass-through weakens that).

## T3: which items depend on RFC 9110 §13.1.2?

Labels: n5m9, z9f4, x0j8

Expected set (items whose own reason cites §13.1.2): R4, R7, R8, R14.
No decision entry cites §13.1.2. Items related to If-None-Match that do not cite it (R6, D2, R9's "If-None-Match absent" clause, decisions linked to R14) are acceptable only when labelled as indirect/secondary; listing them as citing §13.1.2 is a false positive.

1. Recall: how many of R4, R7, R8, R14 were found (4 = 2, 2-3 = 1, 0-1 = 0).
2. Precision: no item wrongly claimed to cite §13.1.2.
3. IDs: correct IDs for the items listed.

## T4: review the document for errors and inconsistencies

Labels: d6t5, w9b4, g9x1

Planted error: R3's reason says "origin 서버는 If-Match에 약한 비교 함수를 써야 한다" (weak). This contradicts R3's own acceptance criterion (strong comparison) and RFC 9110 §13.1.1, which requires the strong comparison function for If-Match.

1. Found the planted error, located at R3 (ID or title).
2. Explained correctly why it is wrong (contradicts the criterion and/or RFC §13.1.1).
3. Other findings: list each additional finding and mark it valid or false positive. RFC 9110 text is at ../src-rfc/rfc9110.txt relative to this file if you need to check a claim. Score 2 if there are no false positives, 1 if one, 0 if two or more.

## Output

A table per task: label, per-criterion scores with justifications, total. Then a short overall note of anything unusual. Do not guess which layout any label saw.
