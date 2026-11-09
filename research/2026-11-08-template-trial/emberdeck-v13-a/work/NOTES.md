# Working notes: emberdeck v13 bundle, writer A (Hearth & Loom, BRIEF-fixed.md)

Started 2026-11-09. Deliverable: `../docs/`. Format: `research/2026-11-07-doc-format/review/proposal-v13.md`.

## How the bundle is produced

- Sources with markers live in `work/src/` (same tree as `docs/`). `python3 work/scripts/render.py` writes `docs/`.
  - `## {{id:slug}}Title` becomes `## <a name="UUID"></a>Title`.
  - `{{ref:slug}}` becomes `[Title](relative/path.md#UUID)` (or `#UUID` in the same doc); text always equals the
    current title.
- `work/ids.json` maps slug -> UUIDv4. New slugs get `uuid.uuid4()` from the script; existing ones are never changed.
  Removed items move to `retired` in the same file so a slug or UUID is never reused (rule 1).
- `python3 work/scripts/check.py` runs the decidable checks of the rulebook plus line counts.
- Edit `work/src/`, never `docs/` directly, then render and check.

## Legal sources read (text saved in work/eurlex/, work/fr/)

- EUR-Lex returns an empty bot challenge (HTTP 202) to curl and WebFetch, and the browser is not installed. I read
  the same CELEX documents from the Publications Office repository that serves EUR-Lex
  (`http://publications.europa.eu/resource/celex/<CELEX>`, Accept: application/xhtml+xml) and cite the EUR-Lex URLs.
  - 02011L0083-20260927: latest consolidated Directive (M1 2015/2302, M2 2019/2161, M3 2023/2673 adds Art. 11a,
    applicable 19 June 2026; M4 2024/825). Read Art. 2, 6(1)(h)-(k), 9, 10, 11, 11a, 12, 13, 14, 16.
  - 32011L0083: original act, for recitals (consolidated text has none). Recital 41 = Reg. 1182/71 applies, calendar
    days; recital 44 = phone call can be a statement; recital 45 = web form ack "for instance by e-mail";
    recital 46 = delivery refund, express difference; recital 47 = diminished value (try on, not wear).
  - 31971R1182: Art. 2(1) public holidays = Member State where action is to be taken; 2(2) working days;
    3(1) day of event not counted; 3(2)(b) end of last day; 3(3) includes holidays; 3(4) move to next working day;
    3(5) any period of 2+ days includes 2 working days (not used).
- EMA/240605/2025, EU Member State public holidays recorded in CTIS, 2026: France 11 November = First world war
  armistice day; Germany has no holiday on 11 November. Used only in worked examples.

## Classification choices

- Shop policies 1-5 are Decisions (the brief: "chose these after considering the alternatives named"). The brief
  gives no reasons; Rationale and Alternatives state the effects that follow from the Directive's text, not motives.
- Policy 6 (10 minutes) names no alternative, so it is a value added by a requirement (rule 6's own example), with its
  reason in the Rationale: a checkable limit for "without undue delay" (Art. 11a(4)).
- Policy 2 and policy 3 each stay one decision. Rule 4 would split them (the item-selection requirement depends only
  on "any items"; the refund amount only on the percentages), but the parts other than the one the brief names an
  alternative for have no alternatives, and a decision needs them. Reported as a hard case.
- Policy 5 is a reading (decision); applied to every deadline, including the shop's working-day periods.
- Placement: shared rules/decisions/deadline requirements in `refund/refund.md`; feature-only items in the features.

## Values and choices I added (each explained in a Rationale)

- Header link "Withdraw from contract here" on every page; pre-fill from the order page when signed in.
- All items preselected; confirmation disabled without name, matching order, email, and an item.
- Acknowledgement also states the last day for sending goods back.
- Return label emailed with the acknowledgement (online) or when an agent records another withdrawal.
- Withdrawal period from the carrier's delivery report of the order's last parcel; no end while a parcel is undelivered.
- Agent-recorded withdrawals: sent date and received date; no items named = all items not yet withdrawn.
- Refund only to the original card/PayPal account; at least one photo per lower grade; one grade email per item;
  contest period counted from the grade email.

## Gaps found in the fixed policies (recorded as Open issues)

- Policy 3 vs 4: the first scan always precedes arrival, so the refund usually falls due before grading, yet the
  deduction is to be taken off the refund. Undecided what an ungraded item's refund is.
- Refund limit when the trigger comes after day 14 (late sending): Art. 13(3) withholding ends after the 14-day
  limit; policy says "never later than the Directive's limit", which has then passed.
- Time zone of day boundaries; withdrawal before delivery; undeliverable acknowledgement; several parcels;
  discounts and rounding; rejected refund; contest outcomes (raise? timing of difference? notice of a kept grade).

## Worked example (all docs use the same order)

Order H-1042, delivered Wed 2026-10-28 to Lyon, France. Tablecloth EUR 60.00, two tea towels EUR 15.00 each;
standard delivery EUR 6.00, express supplement EUR 5.00. Withdrawal Fri 2026-10-30 18:40 for tablecloth + one towel
(EUR 75.00). Period end: day 14 = Wed 11 Nov (FR holiday) -> Thu 12 Nov (Germany: 11 Nov). Return by Fri 13 Nov.
First scan Mon 9 Nov; arrival + grading Tue 10 Nov (tablecloth as new, towel handled, EUR 3.00). Refund due Thu 12 Nov
(Tue 10 = WD1, Wed 11 holiday, Thu 12 = WD2), limit Fri 13 Nov. Refund 75 + 6 x 75/90 - 3 = EUR 77.00.
Late case: scan Thu 12 Nov -> 2 WD = Mon 16 Nov, capped at Fri 13 Nov.
Contest: grade email Tue 10 Nov -> period ends Tue 24 Nov; contested Fri 13 Nov; agent by Fri 20 Nov; EUR 3.00 back.

## Changing a policy later

1. Change the decision's Statement/Rationale/Alternatives in `work/src/` (keep its slug, so its UUID stays).
2. Follow change impact: grep `{{ref:<slug>}}` in `work/src/` for items and use cases that reference it.
3. Removing an item: delete it, move its slug to `retired` in ids.json, and add a log entry
   `* **Removal**: `<uuid>` <where it was, what it said, why, what replaces it>.` under a new date heading.
4. Render, check, and add an `**Update**` entry to `docs/log.md` (via `work/src/log.md`) naming items by UUID in code
   spans.

## Change 1 applied (CHANGE-1.md, policy change of 2026-11-20)

- Scripts: `work/scripts/change1.py`, `change1b.py`. Snapshots: `work/src-before-change/`, `work/ids-before-change.json`.
  `render.py` gained `{{uuid:slug}}` for log entries.
- Kept IDs (same subject): Refund trigger (reversed), Return shipping (retitled from "Shop pays return shipping"),
  Free return label (retitled from "Return label", narrowed to EUR 30+ and uninformed orders), Refund due date,
  Refund amount (+ EUR 4.95), Grade email (only before the refund), Diminished value (Consequences only).
  Same means of payment moved to refund.md unchanged (feature size).
- New: Information on return costs (Art. 6(1)(i)); Return costs in the pre-contract information; Proof of sending by
  another carrier (Art. 13(3) evidence for own-carrier parcels); Paid return label below EUR 30; Refund without
  deductions at the limit. No removals.
- Derived from law, not the notice: orders placed before the pre-contract information mentions return costs keep free
  labels (Art. 6(5), 6(6), 14(1)); own-carrier parcels need customer-supplied evidence to end withholding (Art. 13(3)).
- Open issues: policy 3/4 conflict resolved and removed; late-evidence limit rewritten; added "does 'without any
  deduction' also waive EUR 4.95?" and "EUR 4.95 vs direct cost (Art. 14(1))"; several-parcels issue widened.
- Examples: H-1042 refund now due Fri 13 Nov (2 WD after grading on Tue 10, Wed 11 FR holiday) = 14-day limit.
  Late case: scan Thu 12, arrival Mon 16 -> EUR 80.00 without deductions by Fri 13.

## v14 conformance and Change 2 (both logged under 2026-12-01)

- Scripts: v14 rebuild was done with inline python (see log); `change2.py`, `change2b.py` (rule 15 fixes); `impact.py`
  lists items/use cases referencing given slugs (change impact). Snapshots: `src-v14/`, `ids-v14.json`; frozen copy
  `../docs-v14/` (do not edit). Retired slug: q-label-offer (split under v14 rule 7).
- v14 placement used: an item used by one feature lives there; shared items and the day-counting pair in the domain.
- Values without weighed alternatives now live in requirements (grades, %, periods, EUR 4.95, 2 WD, 5 min/30 days);
  decisions keep the weighed choice and its scope (EUR 30, EUR 200 thresholds).
- Change 2 open issues: collection timing/failure; furniture <= EUR 200 over 30 kg; mixed withdrawals (EUR 30 count,
  Art. 13(3) holding) - requirements take the safe reading (count all items, never hold).
- Sizes now: return-request 176, refund-payment 181 (over the brief's ~150; v14 placement + split + rule rationales).
