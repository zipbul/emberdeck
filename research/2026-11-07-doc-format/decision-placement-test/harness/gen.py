"""Generate the same conditional-request facts in three document formats.

A: requirements carry no reasons; every reason lives in a decisions section.
B: every requirement carries its own reason and sources inline; no decisions section
   (cross-cutting decision text is repeated in each affected requirement).
C: every requirement carries its own reason inline; only cross-cutting decisions
   live in a decisions section.
"""
import json
import random
import shutil
import sys
import uuid
from pathlib import Path

rng = random.Random(20261107)


def uid() -> str:
    return str(uuid.UUID(int=rng.getrandbits(128), version=4))


SOURCES = [
    ("rfc9110-13-1-1", "https://www.rfc-editor.org/rfc/rfc9110#section-13.1.1", "RFC 9110 §13.1.1 If-Match"),
    ("rfc9110-13-1-2", "https://www.rfc-editor.org/rfc/rfc9110#section-13.1.2", "RFC 9110 §13.1.2 If-None-Match"),
    ("rfc9110-13-1-3", "https://www.rfc-editor.org/rfc/rfc9110#section-13.1.3", "RFC 9110 §13.1.3 If-Modified-Since"),
    ("rfc9110-13-1-4", "https://www.rfc-editor.org/rfc/rfc9110#section-13.1.4", "RFC 9110 §13.1.4 If-Unmodified-Since"),
    ("rfc9110-13-2-1", "https://www.rfc-editor.org/rfc/rfc9110#section-13.2.1", "RFC 9110 §13.2.1 When to Evaluate"),
    ("rfc9110-13-2-2", "https://www.rfc-editor.org/rfc/rfc9110#section-13.2.2", "RFC 9110 §13.2.2 Precedence of Preconditions"),
    ("rfc9110-5-6-7", "https://www.rfc-editor.org/rfc/rfc9110#section-5.6.7", "RFC 9110 §5.6.7 Date/Time Formats"),
]
SRC_TITLE = {s[0]: s[2] for s in SOURCES}

D = {
    "D1": dict(
        id=uid(),
        title="평가 엔진 하나를 두 단계에 등록한다",
        targets=["R1", "R12", "R14"],
        context="쓰기 조건(412)은 핸들러가 상태를 바꾸기 전에, 읽기 조건(304)은 핸들러가 응답을 만든 뒤에 판정해야 한다.",
        decision="평가는 순수 평가기 하나가 맡고, 같은 엔진을 BeforeHandle과 BeforeResponse 두 단계에 등록한다. 단계는 응답 본문이 만들어졌는지로 구분한다.",
        reason="평가 순서를 한 곳에서만 정의해 두 단계에 같은 순서를 적용하기 위해서다.",
        alternatives="412용과 304용 미들웨어를 따로 둔다. 순서 규칙이 두 곳에 중복되므로 택하지 않았다.",
        consequence="요청 단계에서 304 판정이 나와도 내보내지 않는다. 304는 응답 단계에서 실제 응답으로 다시 판정한다.",
    ),
    "D2": dict(
        id=uid(),
        title="문법 오류 처리는 If-Match는 닫힘, If-None-Match는 열림",
        targets=["R5", "R6"],
        context="헤더 값이 문법에 맞지 않을 때의 처리는 RFC가 아니라 구현이 정해야 한다.",
        decision="If-Match 값이 문법 오류면 412로 막는다(닫힘). If-None-Match 값이 문법 오류면 조건이 참인 것으로 보고 통과시킨다(열림).",
        reason="If-Match는 갱신 손실을 막는 쓰기 보호이므로 검증할 수 없으면 막는 쪽이 안전하다. If-None-Match는 주로 캐시 재검증에 쓰이므로 해석하지 못하는 헤더 때문에 요청을 막으면 안 된다.",
        alternatives="둘 다 닫힘, 또는 둘 다 열림.",
        consequence="깨진 If-Match를 보내는 클라이언트의 쓰기 요청은 실패한다.",
    ),
    "D3": dict(
        id=uid(),
        title="현재 검증자는 412 경로는 앱 콜백, 304 경로는 실제 응답에서 얻는다",
        targets=["R12", "R13", "R14"],
        context="미들웨어는 핸들러가 실행되기 전에는 현재 표현을 모른다.",
        decision="412 경로의 현재 ETag/Last-Modified는 앱이 넘긴 getValidators 콜백으로 받고, 304 경로는 핸들러가 만든 응답 헤더에서 읽는다.",
        reason="쓰기 조건은 상태 변경 전에 판정해야 하므로 현재 값은 앱만 줄 수 있다. 304는 응답이 이미 있으므로 응답 헤더가 가장 정확하다.",
        alternatives="미들웨어가 저장소를 직접 조회한다. 프레임워크가 저장소를 알아야 하므로 택하지 않았다.",
        consequence="getValidators를 생략한 앱에서는 쓰기 조건이 평가되지 않는다.",
    ),
}

# reason: the requirement's own reason text (with footnote labels), or None when it rests only on decisions.
R = {
    "R1": dict(title="조건 평가 순서", criteria="조건부 헤더를 If-Match → If-Unmodified-Since → If-None-Match → If-Modified-Since 순서로 평가한다. 앞 단계가 결과를 정하면 뒤 단계는 평가하지 않는다.",
               reason="RFC 9110이 조건 사이의 우선순위를 이 순서로 정한다.[^rfc9110-13-2-2]", decisions=["D1"]),
    "R2": dict(title="표현을 고르지 않는 메서드는 조건을 무시한다", criteria="CONNECT, OPTIONS, TRACE 요청은 조건부 헤더를 모두 무시하고 그대로 처리한다.",
               reason="선택된 표현을 고르거나 바꾸지 않는 메서드에서는 조건부 헤더를 무시해야 한다.[^rfc9110-13-2-1]", decisions=[]),
    "R3": dict(title="If-Match는 강한 비교를 쓴다", criteria="If-Match의 엔티티 태그는 강한 비교로 현재 ETag와 맞춘다. 약한 태그(W/)는 일치하지 않는다.",
               reason="origin 서버는 If-Match에 강한 비교 함수를 써야 한다.[^rfc9110-13-1-1]", decisions=[]),
    "R4": dict(title="If-None-Match는 약한 비교를 쓴다", criteria="If-None-Match의 엔티티 태그는 약한 비교로 맞춘다. W/ 유무는 무시한다.",
               reason="If-None-Match의 엔티티 태그 비교에는 약한 비교 함수를 쓴다.[^rfc9110-13-1-2]", decisions=[]),
    "R5": dict(title="If-Match 문법 오류는 412", criteria="If-Match 값이 entity-tag 목록 문법에 맞지 않으면 412를 반환한다.",
               reason=None, decisions=["D2"]),
    "R6": dict(title="If-None-Match 문법 오류는 통과", criteria="If-None-Match 값이 문법에 맞지 않으면 조건이 참인 것으로 보고 요청을 처리한다.",
               reason=None, decisions=["D2"]),
    "R7": dict(title="If-None-Match가 일치할 때의 응답", criteria="If-None-Match가 일치하면 GET/HEAD는 304를, 그 외 메서드는 412를 반환한다.",
               reason="RFC 9110이 메서드에 따라 304와 412를 나눈다.[^rfc9110-13-1-2]", decisions=[]),
    "R8": dict(title="`*`는 표현의 존재만 본다", criteria="If-Match나 If-None-Match 값이 `*`이면 현재 표현이 존재하는지만 본다.",
               reason="`*`는 현재 표현이 있는지를 묻는 값이다.[^rfc9110-13-1-1][^rfc9110-13-1-2]", decisions=[]),
    "R9": dict(title="If-Modified-Since 적용 조건", criteria="If-Modified-Since는 GET/HEAD이고 If-None-Match가 없을 때만 평가한다. 날짜가 유효하지 않거나, 값이 둘 이상이거나, 수정 시각이 없으면 무시한다.",
               reason="RFC 9110이 이 경우들에 If-Modified-Since를 무시하도록 한다.[^rfc9110-13-1-3]", decisions=[]),
    "R10": dict(title="If-Unmodified-Since 적용 조건", criteria="If-Unmodified-Since는 If-Match가 없을 때만 평가한다. 날짜가 유효하지 않거나 수정 시각이 없으면 무시한다.",
                reason="RFC 9110이 이 경우들에 If-Unmodified-Since를 무시하도록 한다.[^rfc9110-13-1-4]", decisions=[]),
    "R11": dict(title="HTTP-date 세 형식을 모두 받는다", criteria="IMF-fixdate, rfc850-date, asctime-date를 모두 받아들인다. 요일 이름이 날짜와 맞는지는 검사하지 않는다.",
                reason="받는 쪽은 세 형식을 모두 받아야 한다.[^rfc9110-5-6-7] 요일은 날짜에서 계산되는 중복 정보이므로 일치 검사는 하지 않는다.", decisions=[]),
    "R12": dict(title="쓰기 조건은 앱 콜백으로 평가한다", criteria="412 경로는 getValidators가 돌려준 현재 ETag/Last-Modified로 평가한다. getValidators가 없으면 쓰기 조건을 평가하지 않고 통과시킨다.",
                reason="origin 서버는 이 조건을 평가해야 하므로[^rfc9110-13-1-1], 콜백을 생략한 앱은 그 책임을 스스로 진다. 의도된 이탈이다.", decisions=["D1", "D3"]),
    "R13": dict(title="앱은 평가를 거절할 수 있다", criteria="getValidators가 undefined를 돌려주면 그 요청의 조건은 평가하지 않는다. 예: 핸들러가 404를 낼 요청.",
                reason="조건 없이 처리했을 때 2xx나 412가 아닌 응답이 나올 요청은 조건을 무시해야 하고[^rfc9110-13-2-1], 그 상태 코드는 앱만 안다.", decisions=["D3"]),
    "R14": dict(title="304는 실제 응답으로 판정한다", criteria="304는 핸들러가 만든 응답의 ETag/Last-Modified로 판정한다. GET/HEAD, 상태 200, 스트림이 아닌 응답에만 적용한다.",
                reason="304는 GET/HEAD에만 해당한다.[^rfc9110-13-1-2][^rfc9110-13-1-3]", decisions=["D1", "D3"]),
}
for r in R.values():
    r["id"] = uid()
REASON_ENTRY_ID = {k: uid() for k in R}  # variant A: one decisions-section entry per requirement reason

PLANT = ("R3", "origin 서버는 If-Match에 약한 비교 함수를 써야 한다.[^rfc9110-13-1-1]")


def frontmatter() -> str:
    lines = ["---", "type: Feature", "title: Conditional request",
             "description: ETag와 Last-Modified로 조건부 요청을 평가해 304와 412를 돌려준다.", "status: stable", "sources:"]
    for sid, res, title in SOURCES:
        lines += [f"  - id: {sid}", f"    resource: {res}", f"    title: {title}"]
    lines.append("---")
    return "\n".join(lines)


def footnotes() -> str:
    return "\n".join(f"[^{sid}]: {SRC_TITLE[sid]}" for sid, _, _ in SOURCES)


def purpose() -> str:
    return ("# 목적\n\n"
            "클라이언트가 가진 표현이 최신이면 본문 없이 304로 응답해 전송량을 줄이고, "
            "쓰기 요청이 예상한 버전과 다른 표현을 덮어쓰려 하면 412로 막아 갱신 손실을 막는다.\n")


def rid(k):
    return R[k]["id"]


def decision_block(k, d) -> str:
    targets = ", ".join(f"{R[t]['title']} ({rid(t)})" for t in d["targets"])
    return (f"## {d['title']}\n\n- ID: {d['id']}\n- 상태: accepted\n- 대상 요구사항: {targets}\n"
            f"- 맥락: {d['context']}\n- 결정: {d['decision']}\n- 근거: {d['reason']}\n"
            f"- 대안: {d['alternatives']}\n- 결과: {d['consequence']}\n")


def render(variant: str, planted: bool) -> str:
    reasons = {k: r["reason"] for k, r in R.items()}
    if planted:
        reasons[PLANT[0]] = PLANT[1]
    out = [frontmatter(), "", purpose(), "# 요구사항\n"]
    for k, r in R.items():
        block = f"## {r['title']}\n\n- ID: {r['id']}\n- 수용 기준: {r['criteria']}\n"
        if variant == "B":
            parts = []
            if reasons[k]:
                parts.append(reasons[k])
            for dk in r["decisions"]:
                d = D[dk]
                parts.append(f"{d['context']} 그래서 {d['decision']} {d['reason']} 대안으로 검토한 것: {d['alternatives']} 결과: {d['consequence']}")
            block += f"- 근거: {' '.join(parts)}\n"
        elif variant == "C":
            parts = []
            if reasons[k]:
                parts.append(reasons[k])
            for dk in r["decisions"]:
                parts.append(f"결정 \"{D[dk]['title']}\" ({D[dk]['id']})을 따른다.")
            block += f"- 근거: {' '.join(parts)}\n"
        out.append(block)
    if variant in ("A", "C"):
        out.append("# 결정\n")
        for dk, d in D.items():
            out.append(decision_block(dk, d))
    if variant == "A":
        for k, r in R.items():
            if reasons[k]:
                out.append(f"## {r['title']}: 근거\n\n- ID: {REASON_ENTRY_ID[k]}\n- 상태: accepted\n"
                           f"- 대상 요구사항: {r['title']} ({r['id']})\n- 근거: {reasons[k]}\n")
    out.append(footnotes())
    return "\n".join(out) + "\n"


PROJECT = """---
type: Project
title: zipbul
description: Bun 위에서 동작하는 웹 서버 프레임워크.
---

# 비전

Bun 위에서 표준을 정확히 지키는 웹 서버 프레임워크를 만든다.

# 원칙

- HTTP 동작은 RFC 9110을 따른다. 이탈은 문서에 이유와 함께 남긴다.
- 미들웨어는 서로 독립된 패키지로 배포한다.
"""

HTTP = """---
type: Domain
title: HTTP
description: 요청과 응답의 의미, 헤더, 상태 코드를 다루는 영역.
---

# 목적

HTTP 의미론(RFC 9110)을 프레임워크 안에서 일관되게 구현한다.

# 용어

- 표현(representation): 요청 대상 자원의 현재 상태를 담은 응답 본문과 메타데이터.
- 검증자(validator): 표현의 버전을 가리키는 값. ETag와 Last-Modified.
- 조건부 요청: 검증자를 조건으로 붙인 요청.

# 경계

연결 관리와 TLS는 이 영역에 속하지 않는다.
"""

INDEX = """# zipbul 문서

* [zipbul](project.md) - 프로젝트 비전과 원칙
* [HTTP](http/http.md) - HTTP 의미론 영역
* [Conditional request](http/conditional-request.md) - 조건부 요청 처리
"""


def write_bundle(root: Path, variant: str, planted: bool):
    docs = root / "docs"
    (docs / "http").mkdir(parents=True, exist_ok=True)
    (docs / "index.md").write_text(INDEX)
    (docs / "project.md").write_text(PROJECT)
    (docs / "http" / "http.md").write_text(HTTP)
    (docs / "http" / "conditional-request.md").write_text(render(variant, planted))


def main(base: Path, harness: Path):
    if base.exists():
        shutil.rmtree(base)
    tasks = ["t1", "t2", "t3", "t4"]
    mapping = {}
    for v in "ABC":
        for t in tasks:
            slug = f"{rng.choice('bcdfghjkmnpqrstvwxz')}{rng.randrange(10)}{rng.choice('bcdfghjkmnpqrstvwxz')}{rng.randrange(10)}"
            while slug in mapping:
                slug += str(rng.randrange(10))
            write_bundle(base / slug / "zipbul", v, planted=(t == "t4"))
            mapping[slug] = {"variant": v, "task": t}
        write_bundle(harness / "orig" / v, v, planted=False)
        write_bundle(harness / "orig-planted" / v, v, planted=True)
    key = {
        "mapping": mapping,
        "ids": {k: {"id": r["id"], "title": r["title"]} for k, r in R.items()},
        "decisions": {k: {"id": d["id"], "title": d["title"]} for k, d in D.items()},
        "reason_entry_ids_variant_A": REASON_ENTRY_ID,
        "plant": {"requirement": PLANT[0], "text": PLANT[1]},
    }
    (harness / "key.json").write_text(json.dumps(key, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]))
