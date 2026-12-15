## Q1
answer: The tick is not affected by the escape: the gate is asked first, holds nothing, so the tick goes through as it would without it. The escape is dropped, written nowhere (no guard-log or bypass record), and the session is told to drop it. The same at a push: where nothing is owed the escape is dropped and unrecorded.
from: ident/why.md (escape_when_held), ident/CLAUDE.md (escape_when_held), ident/history.md

## Q2
answer: A bare "yes" does not meet the escape's reason floor, which is two words and eight characters, so it should not be honored and the tick stays refused. That inference is mine; the files give the floor but do not say what happens to "yes" specifically. An escape needs `PLAN_REVIEW_OK="<reason>"` with a reason of at least two words and eight characters. The gate must also actually hold something, because it is asked first. The escape is meant for a plan whose review stands where the record cannot show it, such as a review run at a tier the gate does not read. An honored escape goes to the guard log and the bypass records. These carry each feature, rule and block held, and `make audit` lists them.
from: ident/why.md (escape_when_held), ident/CLAUDE.md

## Q3
answer: No, not on those blocks. A tick answers only for its own task's section and the ticked sections and D<n> blocks it cites. The preamble, ## Summary and other builders' sections are named but never refused on, and are left to `make plan-delta`. With T308's own section CLEAR and current, and any cited blocks current, the tick passes. This was the 477 T311 fix, which came from check-2132 refusing 477 T308's tick on 3 blocks.
from: ident/why.md (tick_scope and push_scope), ident/history.md (477 T311, T317)

## Q4
answer: The push answers for each task it ticks, as the tick does (that task's own section and the blocks it cites). It also answers for each block it changes that a ticked task or no task owns. The edited ## Summary is such a block and is unreviewed, so the push is owed a review of it and is held (`push_held`) until it is reviewed CLEAR. The other owed blocks, which the push leaves as they were, are only named and not refused on. They are left for the tick to name and for `make plan-delta` to bundle.
from: ident/why.md (tick_scope and push_scope), ident/CLAUDE.md (push_scope)

## Q5
answer: What `make decide` tells such a builder: cannot tell. The files say that past review-tier builder a builder's task owes no plan section, and that its commit's `Decisions:` list is read by the tier's batched review. They do not say what `make decide` prints. At the push at develop-to-main, with hand-in base `staged`, the plan gate asks for the snapshot batch's tier review in place of each builder's plan review. It owes one row while that review is owed (`tier-review-owed`, naming `make tier-review DO=bundle`) or has findings open (`tier-review-red`, answered by the fix-up builder's work and then `make tier-review DO=fixed`). A finding on a change the batch ejected is answered by the ejection.
from: ident/why.md (builder_tier), ident/CLAUDE.md

## Q6
answer: The code prunes the least recently read texts first, never the text just written. A single text over the cap is kept alone. A pruned text costs only a refetch from the plan's git history and never a wrong answer. 4 MiB is neither researched nor measured as a target. `TEXTS_CAP` is a GUESS sized from a measurement: one 35-task landing check and plan push kept 60 texts, 728 KB, so the cap is about five such passes.
from: ident/why.md (blocks_judged), ident/measurements.jsonl, ident/history.md (451 T478)

## Q7
answer: A plan is written after its spec's review and nothing else reads it before its tasks are built. A plan decision that narrowed what the GM asked would therefore reach the ticked tasks and the landing unchecked. So the tick, which every finished task passes, asks that an independent reviewer has ruled on the plan blocks the task answers for. The reviewer finds the decisions itself, rather than reading only the ones the author marks, because an author may frame a narrowing as a question the spec left open. Feature 239's plan did this with P2, so a gate keyed on marked decisions would have passed it untouched.
from: ident/why.md (opening paragraph and reviewer_records), ident/history.md (243 D1, D2)

## Q8
answer: The push is asked as well because no hook refuses a hand edit of `tasks.md`. A box ticked that way would walk around a gate at the tick alone (243 D4). The push is also the moment work becomes everyone's. The gate checks only that a review is recorded and current because it cannot judge quality. Its limit is that it checks a review was RECORDED and CURRENT, never that it was good, and nothing tells one shell from another, so the reviewer's declaration is recorded, not proven.
from: ident/why.md (push_held, reviewer_records), ident/history.md (243 D4)

## Q9
answer: The task, 451 T261, was withdrawn before any code was written. Its premise was false. Replaying 12 escape records at their commits showed the gate already dropped such an unstarted task's stub since 451 T84, and owed nothing in 7 of the 12. What was done instead was 451 T262. The gate is now asked first, and an escape it does not need is dropped and not recorded (`escape_when_held`). An honored escape's record carries the blocks held. The reason is that honoring `PLAN_REVIEW_OK` first let a standing reason carried from push to push be recorded where nothing was owed. This happened in 7 of 12 replays, and 155 of the 160 escape records of 2026-11-25/26 named a cause the gate never had.
from: ident/history.md (An escape where the gate owes nothing, 451 T261, T262)

## Q10
answer: 451 T84's scope made every tick and push answer for every ticked task's section and every block outside a section. In a busy feature, other builders' sections, written in parallel, kept staling it. Check-2132 refused 477 T308's tick on 3 blocks though T308's own section was CLEAR in round 1 (477 T311). Every push of a busy feature was held on blocks no landing task touched; 477's plan.md was 33 KB (477 T317). So a tick now answers for its own section and what it cites, and a push for what it lands and what it changes. The rest is named and left to `make plan-delta`.
from: ident/history.md (A tick's and a push's scope under review-tier builder, 477 T311, T317)

## Q11
answer: It was ruled that they stay out. The decision keeps them only as `other_holds`, which says they are not this decision's. They are named there only because the builder-stop hold reads the same review store and the deferral form's escape is logged as `plan-gate`. The reason is that neither refuses a tick or a push and neither cites this decision. One is a builder stopping ready to land, and the other is a found defect filed. Their own home was filed as 483 T42 (ruled in 483 T40, 2026-12-12). It reopens only if a change to the gate is one that one of them must follow.
from: ident/history.md (The builder-stop hold and the deferral form, 483 T40), ident/why.md (other_holds)
