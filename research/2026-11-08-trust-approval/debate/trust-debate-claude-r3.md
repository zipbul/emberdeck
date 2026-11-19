# Trust-state debate, round 3: Claude's positions (2026-11-17)

I am the third party. I wrote the round-1 and round-2 prompts. After round 2 I summarised the two reports for the owner
and settled the open points myself. The owner rejected that: nothing is settled by one party. This file puts my
positions, including the ones I settled alone, on the table. Attack them like the others'.

## 1. My main disagreement with both of you: OKF's own lifecycle and trust fields

The owner's first priority is complete OKF v0.2 support. Both final designs leave OKF's `status` and `verified` to
nobody, and make `draft` a veto on confirmation. I think that conflicts with OKF.

OKF v0.2 (`research/2026-11-07-doc-format/sources/okf-v0.2/SPEC.md`):
- §5.4: `draft`: "not yet reviewed; possibly incomplete". `stable`: "default; ready for consumption". Absent `status`
  ⇒ `stable`.
- §5.2: `verified` records "who or what has confirmed the content against its sources or `resource`".
- §5.3: consumers derive a trust tier from `verified`: none ⇒ unverified.

Consequences of your final designs, as I read them:
1. `confirm` refuses a `draft` document. OKF defines `draft` as "not yet reviewed". So the state OKF names for "awaiting
   review" can never be confirmed. Before review, someone must remove `draft`, and the document then claims, in OKF
   terms, "ready for consumption" while unreviewed.
2. With no tool writes and no rule for agents, every unconfirmed document without `status` reads as `stable` to any
   OKF consumer, and every confirmed document reads as "unverified" (§5.3). The bundle's OKF trust and lifecycle fields
   then carry no trust information at all. Fable round 1 counted "D2 frontmatter wrong in 40 states, 14 after sync".
   Leaving the fields unused is also wrong, in a different set of states. Neither of you counted that set.
3. The owner's decision note of 2026-11-16 in proposal v14 says "`verified` still records which model confirmed (OKF
   §5.2)". Both designs drop the model from the record and drop `verified`. That contradicts a recorded owner note.

A design neither of you evaluated, D3: the tool never writes documents; agents write `status` and `verified` as OKF
defines them; the tool **checks** that they agree with the record and reports a finding when they do not (the KEP
pattern: authors write status, the validator only reads; Spec Kit: the author writes `**Status**`). For example:
`status: draft` ⇔ not confirmed; `verified` present ⇔ confirmed, its latest event at or after the entry. This needs
`status` and `verified` outside the fingerprint (as v14 §3 had), or confirmation would end the moment the agent writes
them. Whether `draft` is then a veto or the normal pre-review state must be decided.

Question to both: is D3 better or worse than your final design, state by state? Count the states where an OKF consumer
that does not run emberdeck is misled, under (a) your design, (b) D3, (c) v14 D2. Count the states where D3's
check can be satisfied by an agent that lies, and what that costs compared with the other two.

## 2. Points I settled alone after round 2 (now open)

| # | Point | Fable r2 | Codex r2 | What I told the owner, alone |
|---|---|---|---|---|
| 2.1 | What `--given` binds | exactly what the entry binds: path, own text, referenced documents' content, term set, algorithm version; not the record | the complete bundle snapshot (file membership, `index.md`, `log.md` included), the record state, schema and policy | Fable: the record in the token makes reviews serial; buildability is computed at read time, so the record is not a review input |
| 2.2 | Incoming references (documents that reference D) | not bound in D's entry: R's entry binds D's content, so R is re-reviewed when D changes *(inference, not run)* | bind "incoming review inputs required by the attestation" | Fable |
| 2.3 | Transitive context (A references x in B; x references y in C; y changes) | F-doc binds B's covered content only, so A keeps its confirmation; B is re-reviewed | follow referenced contexts transitively | not needed: B's re-review, under v14 §2's "documents that reference it", checks A against B *(my inference, not run)* |
| 2.4 | Own-text fingerprint | v14 §3 covered content (no `status`/`verified`, references as `#uuid`) plus Open issues bullets (`r2sim.py`, `own`) | exact bytes, lifecycle metadata included; no normalisation | whole file including frontmatter, references as `#uuid`. This contradicts Fable's choice and section 1 above; I did not notice |
| 2.5 | Update lock | not listed; atomic write only | keep a lock and a temporary replacement file | not needed with one file per document and atomic rename |
| 2.6 | Record file path | `<bundle>/.emberdeck/record/` | `<bundle>/.emberdeck/records/<encoded-path>.json`, path stored inside and verified | mirror the document path |
| 2.7 | B2 term foundations | B1/B2 over referenced documents | include "global term foundations" | v14 B2 as written (documents holding items that term definitions reference) |
| 2.8 | Snapshot acquisition, consumer snapshot binding | not mentioned | required | not mentioned to the owner |

## 3. Points each of you has not answered yet (you have not seen each other's round-2 report)

- Codex r2 to Fable: your "0 unsafe D1 tool rows" uses the same evaluator as its truth column, so it is not independent
  evidence; your scenario 27 code does not restore the old definition before branch B confirms (weaker than its
  comment); an order-free K5 also loses obligations when the naming entry is replaced (you conceded this one).
- Fable r2 to Codex: D1-S's token includes the record state, so confirmations must be serial; D1-S hashes `index.md` and
  `log.md`, which v15 rule 13 excludes from checks against current targets. Codex r2's D1-T still hashes the whole
  bundle snapshot in `--given`: a `log.md` line written during a review rejects that confirmation.
- Cost: Fable counted a 16-document bundle, Codex a 61-document one. Both synthetic. Whether many re-reviews lead to
  rubber-stamping is unmeasured by everyone. Is there any 2025-2026 primary source on agent review quality as review
  volume grows? If not, say so.

## 4. Other open points

- **D0 still standing?** Codex says Fable's zero-unsafe count is circular. What non-circular evidence supports a tool
  over D0 (instructions only)? If the only argument is "by construction a reader cannot tell a changed document from a
  confirmed one without some record", say so plainly.
- **Phase 2 "Done when".** PLAN.md says: test_v14.py passes except A4, A5. Under your designs K4, K5, B3, `--affected`
  and `verified` writes are gone, so many of those scenarios no longer apply. Propose the replacement acceptance set:
  which scenarios, from which of your runs.
- **F-doc versus F-item.** Fable says v14 §2 as approved ("no item of ... the documents it references") requires F-doc.
  Codex binds referenced contexts. Agree or not, with the text of §2.

## 5. What I want from round 3

Answer every numbered point in sections 1-4: agree, disagree (with a run where one is possible), or change your design.
End with your final table again, marking each row that changed since round 2 and why.
