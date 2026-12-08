# The GM's goal for how development runs - his words, 2026-11-26 (the talk before the port resumes) - part 15 of 15

Part 15 of [reviewer-notes.md](../reviewer-notes.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

## His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid (continued)

<!-- item: RN-098 -->
<!-- SOURCE: GM NOTES -->
> So the other thing that I expect to come out of the process reviewer, which I guess is linked to this idea of labeled process decisions which get an ident, is the idea of checklists being used in just, like, so many places. I don't know offhand whether it makes sense to say that every process decision has a checklist associated with it, but I wonder if that is a good rule of thumb?  Or maybe even a hard requirement, because every single pitfall that we've encountered and documented could potentially translate into a checklist step... or perhaps not because maybe some of that is instead in an adversarial subagent brief?  Or both?  I have the same question about whether each standard gets its own distinct adversarial subagent brief, or whether it's more that the shared standard subagent(s) get a detailed structural brief and then are fed additional context per process decision?  I'm not sure - what do you think?
<!-- END SOURCE -->

The session's answer, 2026-12-07: not a checklist per decision, but a declared ENFORCEMENT per decision, required by the checker - which of a tool (guard or gate: the mechanically detectable), a checklist step (a judgment at a known moment the doer can make), and an adversarial reviewer's criterion (a judgment the author cannot make of their own work) carry it, several allowed, or `none: <why>`; every pitfall a ledger item routed to the strongest form that can catch it, a tool first; a checklist step that a tool now enforces pruned. Few shared reviewer agents with a structural brief, each decision's own criteria fed in its bundle (impl-drift's pattern: one agent, the cited research bundled), a new agent only where the verdicts, reading or tools differ.

Checklists for self-assessment, and the reviewer working through one (the GM, 2026-12-07):

<!-- item: RN-099 -->
<!-- SOURCE: GM NOTES -->
> Okay. And then... I think that when it comes to the checklists in particular, then I don't want to bias us toward using checklists for enforcement. But I think I do have an intuition that checklists are... a good tool for self-assessment. Though I suppose I'm not completely certain that checklists are better than adversarial sub-agent reviews. Though I actually wonder, now that I'm saying that out loud, whether the adversarial sub-agent review should itself use a checklist, so that the checklist for self-assessment of a process decision has the sub-agent actually considering each of the things and then checking them off, rather than just being told to consider each of the things and then possibly not making a real determination on them, you know? What do you think about that? I would like to figure out how we are going to structure this before I have you move forward with actually doing it.
<!-- END SOURCE -->

Rubber stamping, over-harshness, and measuring apart from judging (the GM, 2026-12-07):

<!-- item: RN-100 -->
<!-- SOURCE: GM NOTES -->
> Rubber stamping is indeed a real concern, even with adversarial subagent reviews.  As is the opposite, i.e. adversarial subagents always saying that something falls short or is problematic, etc.  Which means we probably need an arbiter to resolve the back and forth, and we should be tuning the degree of "adversarialness" if you understand what I mean.
>
> But yeah, the checklists could require actual measurements rather than just asserting "yeah that's fine", etc.  And one way to avoid both extremes might be to have two DIFFERENT subagents: one which gathers the metrics and then a different one that makes the assessment. I think we do similar things in our research, don't we?
<!-- END SOURCE -->

Which branch the guards and hooks run (the GM, 2026-12-07), a candidate ident `HOOK_AND_GUARD_BRANCH`:

<!-- item: RN-101 -->
<!-- SOURCE: GM NOTES -->
> Also, do we think guards and hooks should use main?  Or develop?  Most of the project uses develop, so my intuition is we should use develop as well for guards and hooks. Obviously the process reviewer can eventually judge this as a process decision called something like `HOOK_AND_GUARD_BRANCH` but does it make sense to switch it over for now until it gets reviewed later?
<!-- END SOURCE -->

Context: scripts/hooks/l7r-hook runs the /diagram mirror's copy first (main's, feature 449 R6), so every session - the coordinator's and every builder's - runs main's guards; tonight main stood still from 23:43Z to about 02:20Z while the guard fixes T33, T37, T38 waited in the lane. Develop has passed the correctness tier (tests) but not the full gate (coverage, lint, review).
