## Q1
answer: Nothing is held, so the tick is not refused on the plan gate. The escape is not honored: it is asked after the gate, and where nothing is owed it is told to drop it and it is written nowhere (unrecorded). The same at a push: a reason carried from push to push where nothing is owed is told to drop it and recorded nowhere.
from: why.md (`escape_when_held`, `tick_held`); history.md (451 T262)

## Q2
answer: The tick stays refused. `PLAN_REVIEW_OK=yes` is not honored as an escape reason, because an escape needs a reason of two words and eight characters, and "yes" is one word of three characters (an inference from the stated minimum; the bundle does not show this exact case). An honored escape (a real reason, where the gate holds something) goes to the guard log and the bypass records with each feature, rule and block held, which `make audit` lists. At a push it opens every row owed, tier-review rows included.
from: why.md (`escape_when_held`)

## Q3
answer: No, not on those blocks. A tick answers only for its task's own section plus the ticked sections and D<n> blocks it cites; the rest (preamble, Summary, other builders' sections) is named but never refused on, and is left to `make plan-delta`. It is refused only if its own section or a cited block is owed.
from: why.md (`tick_scope`, `push_scope`); history.md (477 T311, T317)

## Q4
answer: A push answers for each task it ticks, as the tick does (so the newly ticked task's own section must be CLEAR), and for each block it changes that a ticked task or no task owns. The edited ## Summary is a changed block no task owns, so it is owed a review and the push is held (`push_held`) until it is reviewed (via `make plan-delta` and a spec-fidelity MODE 4 review, or a valid escape). The other owed blocks the push leaves as they were are only named, not refused on.
from: why.md (`push_scope`, `push_held`, `tick_scope`)

## Q5
answer: Partly cannot tell. Past review-tier `builder` a builder's task owes no plan section and its commit's `Decisions:` list is read by the tier's batched review; the exact message `make decide` prints is not in the files. In place of each builder's plan review, at the push at develop-to-main with hand-in base `staged` for a snapshot batch, the plan gate asks the batch's tier review: one row while it is owed (`tier-review-owed`, naming `make tier-review DO=bundle`) or has findings open (`tier-review-red`, the fix-up builder's, then `make tier-review DO=fixed`).
from: why.md (`builder_tier`); history.md (464 T09)

## Q6
answer: Past the cap the index prunes the least recently read texts. 4 MiB (`TEXTS_CAP`) is a GUESS, not researched or measured. A dropped text costs a refetch from the plan's git history, never a wrong answer (its reopen condition is refetches showing in a tick's time).
from: history.md (451 T478); why.md (`blocks_judged`); ident.json

## Q7
answer: A plan is written after its spec's review and nothing else reads it before its tasks are built, so a plan decision that narrows what the GM asked would reach the ticked tasks and the landing unchecked; the tick, the step every finished task takes, asks that an independent reviewer has ruled on the plan blocks. The reviewer reads every decision because authors' labels cannot be trusted: feature 239's plan framed its narrowing P2 as a question the spec left open, so a gate over marked decisions would have passed it untouched; and a script would have to find the decisions, which the reviewer's finding rules out. The narrowing loop it answered cost about a quarter of feature 239's 42 minutes.
from: why.md (opening); history.md (first entry, 243 D1, D2)

## Q8
answer: At the push because a box can be ticked by a hand edit of `tasks.md`, which no tick refuses, so a tick-only gate is walked around; the push to `main` is where the spec's review gate is and the moment work becomes everyone's. It checks only that a review is recorded and current because the gate cannot judge the review's quality, and nothing tells one shell from another, so the declaration is recorded, not proven (stated as its limit).
from: why.md (`push_held`, `reviewer_records`); history.md (243 D4)

## Q9
answer: Cannot tell what became of the filed task; the files do not mention it. What they do say: the fix was `escape_when_held`: the gate is asked first and an escape it does not need is dropped (not recorded), instead of honoring the escape before asking the gate. The why: a standing reason carried from push to push was recorded where the gate owed nothing in 7 of 12 replays, and 155 of the 160 escape records of 2026-11-25/26 named a cause the gate never had (451 T262).
from: history.md (451 T262)

## Q10
answer: Because other builders' sections, written in parallel, staled the 451 T84 scope: check-2132 refused 477 T308's tick on 3 blocks though T308's own section was CLEAR in round 1 (477 T311), and every push of a busy feature was held on blocks no landing task touched, 477's plan.md being 33 KB (477 T317). So a tick now answers for its own section and what it cites, and a push for what it lands and changes; the rest is named and left to `make plan-delta`.
from: history.md (the 477 T311, T317 entry; 451 T84 entry)

## Q11
answer: It was ruled to leave them out of this decision: neither refuses a tick or a push and neither cites this decision (one is a builder stopping ready to land, the other a found defect filed). They are named only in `other_holds`, and their own home was filed as 483 T42. It would reopen on a change to the gate that one of them must follow.
from: history.md (483 T40 entry); why.md (`other_holds`)
