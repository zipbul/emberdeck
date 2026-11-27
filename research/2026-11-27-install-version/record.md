# Install: the installed version against the binary, 2026-11-27

## Direction

The owner, 2026-11-27, on the step split off from the hook's root: "진행" (go ahead). The step compares the version
the instruction block names with the running binary.

## Decision

The design is decision O4 of the skill plan (research/2026-11-24-skill-plan/plan.md, section 2, reviewed in its rounds
r1 to r3): the Stop hook compares the block's version with the running one; an older block blocks like a finding, with
`emberdeck install --bundle <bundle>` to run, counted toward the eight blocks; a newer block is reported once in a turn
like open reviews, since upgrading the binary is the person's step; neither is a `check` finding, and the merge check
ignores the version. Versions are compared by the precedence of Semantic Versioning 2.0.0; a block that names no
version, or one that is not a version, counts as older, since `install` rewrites it.
