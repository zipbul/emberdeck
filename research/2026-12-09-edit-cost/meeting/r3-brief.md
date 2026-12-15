# Round 3

Inputs: /home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/r2-fable.md, /home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/r2-carbon.md, and /home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/codex-position.md (Codex is out until 2026-12-10 21:41;
its round 1 report is its standing position). The rules of /home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/brief.md hold.

## 0. The objective (the owner's words, 2026-12-09; read this first; it replaces anything earlier that reads otherwise)

The task is to solve the cost of editing a document: today one changed word ends all 15 confirmations and re-opens
files, while a median of 3 documents are affected. The product must demand exactly the actions that are necessary,
and none that are not. Every design is judged by that, for every kind of action the product demands after a change (a
whole review, a follow-up review, a reading of one document against another, a field edit, a record write, a code
review re-opened, a flag, a merge conflict, a review at a version switch, anything else you find):

- the rule of necessity: what makes the action necessary to keep what a confirmation guarantees;
- no excess: every demanded action is necessary; cut every action that is not. An action whose result an earlier action
  already established on identical inputs, norm and scope is excess unless you show otherwise;
- no miss: every necessary action is still demanded (the guarantee is kept);
- today's excess and miss, and the design's, measured where you can, estimated and marked where you cannot;
- any action you keep that you cannot show necessary is excess to be removed or justified.

"Quality only, whatever the cost" is the owner's instruction for this meeting: spend whatever thinking, reading and
measuring the best solution needs. Do not reject a design because it is large to build or to adopt; reject it only if it
misses a necessary action or keeps an unnecessary one.

Read the other participant's round 2 report in full (Carbon: Fable's r2 reviews yours and corrects five statements;
Fable: Carbon's r2 had not seen yours). Then write /home/revil/projects/zipbul/emberdeck-handoff/edit-cost/meeting/r3-<you>.md:

1. Answer the other's round 2 point by point where you disagree, with measurement where it decides.
2. Answer each of Codex's eight conditions in codex-position.md: met, or not met and why, with Codex's strongest case.
3. Answer the facilitator's questions (the facilitator takes no side; these are what the owner will ask):
   Q1. The converged shape (one whole review of the changed document, follow-up reviews of the others) keeps a review
       act on every document of the cycle per edit; it shrinks each review, not their number. Is there a design that
       lowers the number without losing what O1 protects? If not, say so plainly, and say what the number costs.
   Q2. Three documents: Y changes; X does not change, but a statement of X is now wrong because of Y; D rests on that
       statement of X. Under today's rule and under the joint design, who catches it, when, and what if X's follow-up
       reviewer misses it?
   Q3. Practice against promise: in the 0.5.0 switch, at the third and fourth rounds the confirmers were told by the
       facilitator to review what changed and the flags, while each record states a whole review. Does this change
       which design is stricter in fact? What must the norm and the record say so that what is recorded is what is
       done?
   Q4. The switch: which reviews of the 15 documents and 66 files are necessary when the design is adopted, and
       which would be excess? Answer by necessity only.
4. The trial (all three ask for one): fix its protocol so that it can be run next: the seeded changes (include Q2),
   the controls, the arms, who fixes the expected findings without running an arm, the measures, and the result that
   would rule a design out.
5. Restate the joint design you sign now, marking each part agreed or disputed, and the owner's choices.
