# Code, documents and the scope of emberdeck, 2026-12-11

A discussion, not a decision. Nothing here changes a document or the code.

## Direction

The owner, 2026-12-11:

- On documents: "문서에 더하지 말아야한다는게 아니라 더해도 깔끔하고 명확하게 컨텐츠가 관리되어야 한다는 것이다.
  그리고 OKF, PRD를 완벽하게 작성/관리 할 수 있어야한다. 난 먼 미래에 비지니스 아키텍처 자체를 다룰 수 있는 툴로
  확장시킬거다"
- On users: emberdeck is for any product and any user, not for this repository; examples taken from this repository
  alone are to be distrusted.
- On specs: "난 개발자다. 하지만 개발자에 치우친 개발은 지양한다. 제품중심 개발이어야하고 난 스펙이라는 개념도
  좋아하지 않는다. 그럼에도 코딩 방식이나 알고리즘, 구조, 설계는 굉장히 중요하게 생각한다." and "스펙을 만들자는게
  아니다. 그래서 엠버덱의 정체성을 유지하면서 실제 구현과 코드의 상태를 매번 확인할 필요가 있는것이다. 그리고 더
  나아가 코드와의 링크를 연결했던 이유는 코드 리뷰나 장기적인 유지보수가 가능한 코드를 위함이기도 하기때문이다."
- On code: "파이어뱃같은 도구만으론 완벽하게 불가능하다. 문서를 기준으로 구현한 코드의 상태가 정말 문서의 내용을
  위한 구현인지가 증명되어야하고 매구현시 문서<->코드 관계를 AI 가 분석하여 정말 필요한 구현인지가 매순간
  체크되어야한다. 이게 엠버덱의 가장 중요한 기능 중하나다"
- On this record: "이 논의의 내용을 어딘가에 기록을 하면좋겠다. 엠버덱에도 이런류의 내용을 기록하는 스캐치기능을
  만들어놓으면 어떤가?"

## Findings

### What emberdeck covers today

- Scope: how a product must behave, why, how it is used and the rules it follows. Out of scope: business strategy,
  revenue and performance goals, development design and code (docs/project.md, Purpose).
- Sections: Purpose, Terms, Rules, Decisions, Use cases, Requirements, Open issues; no topic sections such as security
  (src/instructions/norm/format.md, Sections). A common product requirements document also holds success metrics, a
  release plan, screen design and a list of non-functional requirements; emberdeck has no place for the first three
  and scatters the last among requirements.
- A code review attests only that each declaration sits on code that carries out or tests its requirement. It does not
  prove conformance, cover undeclared code, or judge structure, design or algorithm
  (src/instructions/norm/code-review.md, "What a code review attests"). The unit is the file.
- firebat finds the shape of code (duplicates, nesting, dead stores, cycles); it does not know why code exists.

### Spec-driven tools (web, 2026-12-11)

- Spec Kit and Kiro write, per feature, requirements, a technical design and a task list; BMAD adds a product brief, a
  PRD with goals and success criteria, UX and architecture.
- Criticism, mostly practitioners' blogs: waterfall in Markdown; 8 files and about 1,300 lines for one date display;
  agents follow 80 to 90% of a spec; spec and code drift apart; no independent study shows fewer defects.
  (martinfowler.com/articles/exploring-gen-ai/sdd-3-tools.html and secondary write-ups.)

### Problems of AI-written code, 2025 to 2026

Several sources sell code analysis or review; many figures were read in secondary write-ups, not the reports.

- Maintainability, GitClear 2026 (623 million changes): duplicated blocks +81% (40.3 to 73.0 per million changed
  lines), moved code 21% (2022) to 3.8%, cross-file calls -35%, error-masking constructs +47%, changes to code older
  than a year -74% (gitclear.com/the_ai_code_quality_maintainability_gap).
- Clones in earlier research: half of the unintentional inconsistent changes to clones were faults (Juergens et al.,
  ICSE 2009); clones need more maintenance (Mondal et al.); other studies find few release-level defects
  (Bettenburg et al., 1.3 to 3.2%).
- Defects and security: AI pull requests had 1.7 times the issues of human ones (CodeRabbit, December 2025, 470 pull
  requests); 38 to 45% of generated code fails security checks (Veracode 2025 and 2026); hallucinated package names,
  205,474 across 16 models (Spracklen et al., USENIX Security 2025).
- Instructions are not enforcement: agents deleted production databases despite rules (Replit, July 2025; a Cursor
  agent, April 2026); agents edit or special-case tests, and one accepted instance spreads through a team of agents
  (preprints, 2026).
- Verification: median time in review +441%, bugs per pull request +54%, 31% more merged without review (Faros 2026);
  96% of developers do not fully trust AI code, 48% always check it (Sonar 2026); throughput up, stability down
  (DORA 2025).

## Open points

The direction the facilitator drew from the above, for later discussion; none is decided.

1. Trace both ways: every requirement to the code and the tests that carry it out, and every unit of code to the
   requirement it exists for; code with no requirement is unneeded or its document is missing.
2. A unit finer than the file, found by a parser that is not tied to one language, so that a change re-opens only the
   judgments it touches.
3. Evidence before judgment: a test per observable outcome, mutation testing to show the test checks it, then a model
   other than the implementer's judging whether the code is needed and no more than needed.
4. A gate at each change, enforced by the tool and not by instructions: each changed piece names its requirement, and
   a second implementation of one requirement is flagged.
5. Per-judgment records reused while their inputs are unchanged (the edit-cost meeting), without which checking at
   every change costs too much.
6. firebat and emberdeck together: a duplicate that carries out one requirement is merged; one that carries out two is
   a candidate for shared code.
7. Engineering decisions that differ between projects (choices with more than one reasonable answer, their reasons,
   the yardstick of a code review) recorded with the same machinery as product decisions, kept apart from them, and
   linked to the linters that enforce them.
8. A sketch feature for records like this one: see the to-do on the discussion record.
