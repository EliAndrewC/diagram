## Q1
answer: No. A new or changed wording owes one message-check review whatever its length, so it is red in `make guard-messages` and `make hooks-test` until message-check's PASS is recorded (`make guard-messages KEY=<key> VERDICT=PASS BY=<agent>`). The builder gets the review done and records the PASS. The only escape is a BASELINE (`VERDICT=BASELINE BY="<its characters a session>"`) where the review costs more than the wording costs its readers, and the reason must hold a number.
from: ident/CLAUDE.md (review_owed), ident/why.md

## Q2
answer: It is red as a message past its kind's budget (a notice is held to 900 characters) with no review ruling it needed. Two ways on. (1) Cut it, keeping its fix command and escape whole. (2) Have message-check rule every word NEEDED and record `make guard-messages KEY=<key> VERDICT=PASS BY=<agent> OVER="<reason>"`.
from: ident/CLAUDE.md (budget_by_kind), ident/why.md

## Q3
answer: No. A second review that faults brevity alone, with fidelity passing, ends the loop and the text stands. The builder records it with `VERDICT=BREVITY:<failed key>`. Two reviews of one wording had reversed each other on the same words, so brevity past that is a reviewer's taste.
from: ident/CLAUDE.md (review_owed), ident/why.md

## Q4
answer: The check refuses it. A BASELINE is refused for a wording past its budget (2,000 is past the 1,800 refusal budget), and a wording past its budget is never baselined because nothing then says its length is needed. The reason "old message" also holds no number, which the check asks of a baseline reason. The way on is to cut it, or to get a message-check review that rules every word needed and record PASS with OVER=.
from: ident/why.md (budget_by_kind, review_owed), ident/CLAUDE.md

## Q5
answer: Cap it by calling `shared::listed`. It shows `SHOWN` items (2), then `and N more:` with the command that prints all of them, or the `cat` of a file under `<git common dir>/l7r-lists/`. Each item is kept whole. No check finds an uncapped list, only a budget does (and the worst-case check only for messages added to worst.rs's set). There is no escape.
from: ident/CLAUDE.md (list_capped, worst_case_held), ident/why.md

## Q6
answer: No. Neither the budget check nor the review check holds or reviews a message that no guard-suite case renders (apart from worst_case_held's cases), so the green first-tier check says nothing about it. The fix is for the builder who adds the message to give it a suite case that renders it.
from: ident/why.md (review_owed)

## Q7
answer: cannot tell why the GM's per-hook comment sketch was not taken, since that is not in these files. What holds a message instead is a check that reads the text the guard suites render: per-kind length budgets (`budget_by_kind`), one message-check review per wording (`review_owed`), capped lists (`list_capped`) and a worst-case check (`worst_case_held`).
from: ident/why.md

## Q8
answer: They were sized from the longest messages then needed. On 2026-11-23, after that day's cuts, the longest notice was 838 characters and the longest refusal 1,777, each rounded up to 900 and 1,800. Both are GUESSES. A notice's budget is the tighter because it is read on every call it rides. A tighter option that was weighed and turned down: cannot tell. What moves them is the trigger: of the last 50 commits on develop changing guard-messages.tsv, more than 5 (10%) adding a wording past its budget with an OVER reason (0 of 50 measured 2026-12-15). Another trigger is more than 0 of them cutting a list-growing message that no worst case held, or the pop-ups' batch refusal, or recording a worst case the full check owed after its guard's own check passed.
from: ident/why.md, ident/ident.json, ident/measurements.jsonl, ident/measurements/results/2026-12-15T21-05-33Z/output.txt

## Q9
answer: cannot tell what mechanical fix was weighed or why it was turned down. What was chosen: a guard that adds or changes a message gives it a suite case that renders it (the duty named under review_owed); history.md's entry on it is not in this bundle.
from: ident/why.md

## Q10
answer: cannot tell
from: ident/why.md (does not give the arbiter's ruling)

## Q11
answer: cannot tell
from: ident/refs.json, ident/why.md (they show review_owed cited by messages.rs and common.md but do not say why it was named on this card)

## Q12
answer: No, not by the suite fixture. A suite renders it at two items, so only worst_case_held holds it at the length sessions meet, rendering each message of worst.rs's set at MANY (40) items against its budget. A message that comes to grow with a list after the census is held only once it is added to worst.rs. Capping with `shared::listed` does not add it.
from: ident/CLAUDE.md (worst_case_held), ident/why.md
