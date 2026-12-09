# The GM's goal for how development runs - his words, 2026-11-26 (the talk before the port resumes) - part 15 of 15

Part 15 of [reviewer-notes.md](../reviewer-notes.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

## His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid (continued)

<!-- item: RN-098 -->
The GM's words: `specs/479-process-idents/request.md`, "Amendment 1: enforcement and self-assessment (2026-12-07)", from "So the other thing that I expect to come".

The session's answer, 2026-12-07: not a checklist per decision, but a declared ENFORCEMENT per decision, required by the checker - which of a tool (guard or gate: the mechanically detectable), a checklist step (a judgment at a known moment the doer can make), and an adversarial reviewer's criterion (a judgment the author cannot make of their own work) carry it, several allowed, or `none: <why>`; every pitfall a ledger item routed to the strongest form that can catch it, a tool first; a checklist step that a tool now enforces pruned. Few shared reviewer agents with a structural brief, each decision's own criteria fed in its bundle (impl-drift's pattern: one agent, the cited research bundled), a new agent only where the verdicts, reading or tools differ.

Checklists for self-assessment, and the reviewer working through one (the GM, 2026-12-07):

<!-- item: RN-099 -->
The GM's words: `specs/479-process-idents/request.md`, "Amendment 2: how a self-assessment is run (2026-12-07)", from "Okay. And then... I think that when it comes".

Rubber stamping, over-harshness, and measuring apart from judging (the GM, 2026-12-07):

<!-- item: RN-100 -->
The GM's words: `specs/479-process-idents/request.md`, "Amendment 2: how a self-assessment is run (2026-12-07)", from "Rubber stamping is indeed a real concern, even with".

Which branch the guards and hooks run (the GM, 2026-12-07), a candidate ident `HOOK_AND_GUARD_BRANCH`:

<!-- item: RN-101 -->
The GM's words: `docs/gm-rulings/part-12.md`, "RN-101: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "Also, do we think guards and hooks should use".

Context: scripts/hooks/l7r-hook runs the /diagram mirror's copy first (main's, feature 449 R6), so every session - the coordinator's and every builder's - runs main's guards; tonight main stood still from 23:43Z to about 02:20Z while the guard fixes T33, T37, T38 waited in the lane. Develop has passed the correctness tier (tests) but not the full gate (coverage, lint, review).
