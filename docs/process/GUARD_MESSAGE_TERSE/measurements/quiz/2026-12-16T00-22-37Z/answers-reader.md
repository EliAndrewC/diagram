## Q1
answer: No. A new or changed wording owes one message-check review whatever its length, so the check is red until the verdict is recorded. The builder dispatches message-check and records `VERDICT=PASS` (a FAIL is fixed and reviewed again). The one escape is a BASELINE (`VERDICT=BASELINE BY="<its characters a session>"`). It needs no verdict and a message within budget, and the reason must hold a number under 31,680 a key.
from: ident/CLAUDE.md (review_owed); ident/why.md (review_owed)

## Q2
answer: It is red. A notice is held to NOTICE_BUDGET of 900 characters, and a PASS without an OVER reason does not cover a wording past the budget. The two ways on are to cut it, with its fix command and escape kept whole, or to have message-check rule every word NEEDED and record `make guard-messages KEY=<key> VERDICT=PASS BY=<agent> OVER="<reason>"`.
from: ident/CLAUDE.md (budget_by_kind); ident/why.md

## Q3
answer: No. A second review that fails on brevity alone, with fidelity passing, ends the loop. The builder records `VERDICT=BREVITY:<failed key>` and the text stands. Two reviews of one wording had reversed each other, so brevity past that is a reviewer's taste.
from: ident/CLAUDE.md (review_owed); ident/why.md (review_owed)

## Q4
answer: It is refused. A refusal rendering 2,000 characters is past REFUSE_BUDGET (1,800), and a wording past its budget is never baselined, since nothing says its length is needed. The BASELINE reason must also hold a number, and "old message" holds none. The way on is to cut it, or to get a PASS review with an OVER reason.
from: ident/why.md (budget_by_kind, review_owed); ident/CLAUDE.md

## Q5
answer: The builder writes it with `shared::listed`. The list shows `SHOWN` items (2), then `and N more:` with the command that prints all of them. If no command lists the rest, it shows a `cat` of a file under `<git common dir>/l7r-lists/`. Each item is kept whole. No check finds an uncapped list, only a budget, and there is no escape. The suite's 3-file fixture would pass if it were under budget. Only a worst-case rendering at MANY (40) items catches it, and only if the message is added to worst.rs's set.
from: ident/CLAUDE.md (list_capped, worst_case_held); ident/why.md

## Q6
answer: No. Neither budget_by_kind nor review_owed holds or reviews a message that no guard-suite case renders. A green first-tier check therefore says nothing about it. The builder must give it a suite case that renders it, and `make guard-messages SUITE=` states that rule when the suite renders nothing.
from: ident/why.md (review_owed); ident/history.md (the entry on a message no suite renders)

## Q7
answer: The comment drifts from the text it describes. What holds a message instead is a test that renders each message from the guard suites and holds it to a budget for its kind (NOTICE_BUDGET 900, REFUSE_BUDGET 1,800). A changed wording is reviewed once by message-check, and its verdict is read by content key.
from: ident/history.md

## Q8
answer: They are GUESSES, sized from the longest messages rendered on 2026-11-23 after that day's cuts (838 characters for a notice, 1,777 for a refusal), each rounded up. The tighter option weighed and turned down was budgets at the 90th percentiles of the rendered wordings (675 for a notice, 967 for a refusal). It was priced and not taken, since a baselined message was not yet known to be needed. A budget moves when, of the last 50 commits on develop changing docs/records/guard-messages.tsv, more than 5 (10%, a GUESS) add a wording past its budget with an OVER reason. The measured count on 2026-12-15 was 0 of 50.
from: ident/history.md; ident/why.md; ident/ident.json

## Q9
answer: Weighed was a census of `protocol::keep` call sites against the store. It was turned down because it would be a new check, and a message's text is built from parts that no call site shows whole. Chosen instead was the rule that a guard adding or changing a message gives it a suite case that renders it. `make guard-messages SUITE=` says the rule when the suite renders nothing.
from: ident/history.md (A message no suite renders)

## Q10
answer: cannot tell. The bundle does not give the arbiter's ruling or its reasoning on process-format run 3 or on a `suite_case_owed` rule. It shows only that the suite-case duty is stated as the fix of the limit budget_by_kind and review_owed share, and is not a rule of its own.
from: ident/history.md; ident/why.md

## Q11
answer: Ruling it another ident's was weighed and rejected. No other ident's card or decision names `message-check` or the guard-messages record. The same check, keyed by the same wording, holds the review as holds budget_by_kind's length, and the escape of budget_by_kind is that review's verdict. So it was taken as a rule of this card, review_owed.
from: ident/history.md (The review a changed wording owes)

## Q12
answer: No, not necessarily. The suite renders the message at its fixture's two items, and `shared::listed` caps it there, so the suite's rendering says nothing of the length sessions meet. It is held at its worst case only if it is added to worst.rs's set, where it is rendered at MANY (40) items against its budget. A message that comes to grow with a list after the census is held only once it is added there. No check finds the omission.
from: ident/why.md (worst_case_held); ident/CLAUDE.md
