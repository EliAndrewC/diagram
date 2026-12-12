## Q1
answer: The tick is not affected by the escape: the gate holds nothing, so the tick goes through on its own. The escape is asked after the gate and is honored only where the gate holds something. Where nothing is owed it is dropped. The session is told to drop the reason, and nothing is written (no guard-log or bypass record). The same applies at a push where nothing is owed: the carried reason is told to be dropped and written nowhere.
from: ident/why.md (escape_when_held), ident/CLAUDE.md (Escape)

## Q2
answer: The gate does not honor `yes`, so the hold stays and the tick stays refused. An escape needs a reason of two words and at least eight characters, and `yes` is one word of three characters. It is also meant for a plan whose review stands where the record cannot show it, such as a review run at a tier the gate does not read. An honored escape goes to the guard log and the bypass records, with each feature, rule and block it stood aside. `make audit` lists them. I infer from the stated minimum that `yes` is refused. The files do not spell out the refusal message.
from: ident/why.md (escape_when_held)

## Q3
answer: No, not on the grounds given. The tick answers only for its task's own section (or its bundle's or host's) and the ticked sections and `D<n>` blocks that task cites. Everything else is named, never refused on. So a CLEAR own section is enough. The stale preamble, Summary and other builders' sections are named but do not refuse the tick, unless T308 cites them.
from: ident/why.md (tick_scope), ident/CLAUDE.md (Owed: tick_scope)

## Q4
answer: The push answers for what it lands and what it changes. It asks for the review of each task it ticks (that task's blocks, as a tick would) and of each changed block that a ticked task or no task owns. The edited `## Summary` block is owed a review, so the push is held on it (a stale-plan-review row) until it is reviewed or escaped. The other owed blocks the push left as they were are not asked. They are the tick's to name and `make plan-delta`'s to bundle.
from: ident/why.md (tick_scope and push_scope), ident/CLAUDE.md (push_scope)

## Q5
answer: At review-tier develop-to-main, past `builder`, a builder's task owes no plan section, and its commit's `Decisions:` list is read by the tier's batched review. I infer `make decide` tells the builder it owes no plan section; the files do not quote its message. In place of each builder's plan review, the push asks the batch's tier review. This applies to a push with hand-in base `staged` for a snapshot batch. It owes one row while the review is owed (`tier-review-owed`, naming `make tier-review DO=bundle`) or has open findings (`tier-review-red`, answered by the fix-up builder and then `make tier-review DO=fixed`). An origin batch or a push naming no batch owes nothing.
from: ident/why.md (builder_tier)

## Q6
answer: A text past the cap is dropped from the kept texts. That costs a refetch from the plan's git history, never a wrong answer. 4 MiB is neither researched nor measured: ident.json records TEXTS_CAP = 4 with `measurement: null`. A dropped text costs only a refetch.
from: ident/why.md (blocks_judged), ident/ident.json

## Q7
answer: A plan is written after its spec's review, and nothing else reads it before its tasks are built. A plan decision that narrows what the GM asked would otherwise reach the ticked tasks and the landing unchecked. The tick is the one step every finished task takes. The reviewer reads every decision because it works from the GM's own `request.md` and finds every decision the spec does not settle, however its author framed it. A missed decision is the failure the gate exists for.
from: ident/why.md (opening, reviewer_records, blocks_judged)

## Q8
answer: A box can be ticked by a hand edit of `tasks.md`, which no tick refuses. So the check is asked where the spec's review gate is, at the push to `main`, the moment work becomes everyone's. It is also asked at each landing's and hand-in's first pass. It checks only that a review is recorded and current because the gate cannot judge quality. The review is by an independent `spec-fidelity` reviewer, and `make plan-verdict` declines without `AS=spec-fidelity`. Nothing tells one shell from another, so the declaration is recorded, not proven.
from: ident/why.md (push_held, reviewer_records)

## Q9
answer: cannot tell
from: ident/ (the files hold only the figures, not that task's fate or the reasons for it)

## Q10
answer: cannot tell
from: ident/ (451 T84, 477 T311 and 477 T317 are not discussed in the files I may read)

## Q11
answer: Not folded. The files rule that the builder-stop hold, `make decide`'s lint (including the deferral form), and the Approach block (under `TASK_APPROACH_ANSWERED`) are not this decision's, because what the neighbors hold is not a review of the plan. They are named in the decision only because the builder-stop hold reads the same review store, and the deferral form's escape is logged as `plan-gate`. I cannot tell what 481 T16 itself ruled.
from: ident/why.md (other_holds), ident/CLAUDE.md (other_holds)
