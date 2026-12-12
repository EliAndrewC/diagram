## Q1
answer: The tick is not held, since the gate owes nothing for that task; it goes through. The escape is asked after the gate, so it is not honored. The session is told to drop the reason and nothing is written anywhere. The same holds at a push: where nothing is owed, a reason carried from push to push is told to drop it and is recorded nowhere.
from: ident/why.md (escape_when_held), ident/CLAUDE.md, ident/history.md

## Q2
answer: The gate is asked and holds, so the escape is looked at. "yes" is not a reason. An escape must be `PLAN_REVIEW_OK="<reason>"` of two words and eight characters, so "yes" fails that test and the tick stays refused (the text does not say the exact refusal wording). A reason that meets the test is honored only where the gate holds something. An honored escape goes to the guard log and the bypass records, with each feature, rule and block held, and `make audit` lists it. At a push it opens every row owed.
from: ident/why.md (escape_when_held), ident/CLAUDE.md

## Q3
answer: No. Under review-tier builder a tick answers only for its own section and the ticked sections and D<n> blocks it cites. T308's own section is CLEAR, so the tick passes, assuming it cites nothing owed. The stale preamble, ## Summary and other builders' sections are named but never refused on. They are left to `make plan-delta`.
from: ident/why.md (tick_scope and push_scope), ident/history.md (477 T311, T317)

## Q4
answer: A push answers for each task it ticks, as the tick does, and for each block it changes that a ticked task or no task owns. The Summary block is changed by the push and no task owns it, so the gate asks for a current CLEAR review of it, and it has none. The other owed blocks the push leaves as they were are only named, not refused on; `make plan-delta` bundles them. Result: the push is held (push_held) until the Summary block is reviewed, or a real escape is used. It is refused on the Summary, not on the other blocks.
from: ident/why.md (tick_scope and push_scope), ident/CLAUDE.md

## Q5
answer: Past review-tier builder, a builder's task owes no plan section, and its commit's `Decisions:` list is read by the tier's batched review. The text does not give the exact wording `make decide` prints. At the push, the plan gate asks the snapshot batch's tier review in place of each builder's plan review. This applies when the hand-in base is `staged`. A push owes the row `tier-review-owed` (naming `make tier-review DO=bundle`) while the review is owed, or `tier-review-red` while findings are open (the fix-up builder's work, then `make tier-review DO=fixed`).
from: ident/why.md (builder_tier), ident/CLAUDE.md, ident/history.md

## Q6
answer: The least recently read texts are pruned first. A pruned text costs a refetch (from the plan's git history), never a wrong answer. 4 MiB is neither researched nor really measured as a target. It is a GUESS sized from one measurement: one landing check and plan push kept 60 texts, 728 KB, so the cap is about five such passes.
from: ident/why.md (blocks_judged), ident/history.md (Earlier block texts), ident/measurements.jsonl

## Q7
answer: The plan is written after its spec's review, and nothing else reads it before its tasks are built. A plan decision that narrows what the GM asked would reach the ticked tasks and the landing unchecked, so the tick, the one step every finished task takes, asks for a reviewer's ruling. The reviewer reads every decision because an author's labels would let a narrowing through. Feature 239's plan framed its narrowing P2 as a question the spec left open, so a gate over marked decisions would have passed it. The reviewer is given the GM's request.md, the spec and the plan, and finds the decisions itself.
from: ident/why.md, ident/history.md (243 D1, D2)

## Q8
answer: Push: a box can be ticked by a hand edit of tasks.md, which no tick refuses, so a tick-only gate is walked around (243 D4). The push to main is where the spec's review gate is, the moment work becomes everyone's. Recorded and current, not good: the text states it as a limit, that the gate checks a review is RECORDED and CURRENT, never that it was good, and that nothing tells one shell from another, so the declaration is recorded, not proven. It does not give a further reason why the gate does not judge quality. Cannot tell beyond that.
from: ident/why.md (push_held, reviewer_records), ident/history.md (Where the gate holds)

## Q9
answer: The task (451 T261) was withdrawn before any code. Its premise was false: its builder replayed 12 escape records at their commits and found that since 451 T84 the gate already drops every block of an unticked, unasked task's own section, so the change would be a no-op. The figure had counted the wording of a standing reason the session carried from push to push, where the gate owed nothing in 7 of 12 replays. Instead (451 T262), the gate is asked first and an escape it does not need is dropped, unrecorded, and the session is told to drop it. An honored escape's record carries the blocks held. The reason: 155 of the 160 escape records of 2026-11-25/26 named a cause the gate never had, and a standing reason was recorded where the gate owed nothing.
from: ident/history.md (An escape where the gate owes nothing), ident/why.md

## Q10
answer: Under review-tier builder, other builders' sections are written in parallel, so they staled 451 T84's scope. Check-2132 refused 477 T308's tick on 3 blocks even though T308's own section was CLEAR in round 1 (477 T311). Every push of a busy feature was held on blocks no landing task touched, with 477's plan.md at 33 KB (477 T317). So a tick now answers for its own section and what it cites, and a push for what it lands and what it changes.
from: ident/history.md (A tick's and a push's scope under review-tier builder), ident/why.md

## Q11
answer: It was ruled not to fold them in (483 T40, 2026-12-12). Neither the builder-stop hold nor `make decide`'s deferral form refuses a tick or a push, and neither cites this decision. One is a builder stopping ready to land, the other a found defect filed. They are named in this decision only as `other_holds`, "not this decision's" (the builder-stop hold reads the same review store, and the deferral form's escape is logged as `plan-gate`). Their own home was filed as 483 T42. It reopens only on a change to the gate that one of them must follow.
from: ident/history.md (The builder-stop hold and the deferral form), ident/CLAUDE.md, ident/why.md (other_holds)
