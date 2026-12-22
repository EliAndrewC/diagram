sources:
- /diagram/.git/l7r-decision-quiz/GUARD_MESSAGE_TERSE/writer/bundle.md
- /diagram/.git/l7r-decision-quiz/GUARD_MESSAGE_TERSE/writer/refs.json
- specs/485-task-procedures-by-kind/archive/tasks-done/058-T117-T117.md
- specs/485-task-procedures-by-kind/archive/tasks-done/060-T113-T113.md
- specs/485-task-procedures-by-kind/archive/tasks-done/061-T122-T122.md
- specs/485-task-procedures-by-kind/archive/tasks-done/065-T124-T124.md
- specs/485-task-procedures-by-kind/tasks.md
- specs/485-task-procedures-by-kind/arbiter.jsonl
- specs/485-task-procedures-by-kind/queue.txt
- specs/485-task-procedures-by-kind/archive/plan-done/058-T117-T117.md
- specs/485-task-procedures-by-kind/archive/plan-done/060-T113-T113.md
- specs/485-task-procedures-by-kind/archive/plan-done/061-T122-T122.md
- specs/485-task-procedures-by-kind/archive/plan-done/066-T124-T124.md
- specs/451-time-retro-and-efficiency/archive/tasks-done/003-T161-T240.md
- specs/451-time-retro-and-efficiency/archive/plan-done/023-T100-T175.md
- .claude/agents/message-check.md
- Makefile
- rust/gate/crates/record/src/record/stale_terms.rs
- rust/gate/crates/reviews/src/reviews/ledger_passes.rs
- rust/guard/guide/04-writing-a-guard.md
- rust/guard/shared/check_rounds/src/checks/arbiter.rs
- rust/guard/shared/check_rounds/src/checks/handle.rs
- rust/guard/shared/base/src/listed.rs
- rust/guard/shared/hooks/src/protocol.rs
- rust/guard/run_state/src/guards/blocked_fetch_hooks.rs
- rust/guard/tree_rules/src/guards/discard_hooks.rs
- rust/guard/command_rules/src/guards/static_runs_hooks.rs
- rust/guard/src/suite_tools/messages.rs
- rust/guard/src/suite_tools/messages/worst.rs
- scripts/container/builder/common.md

## Q1
kind: scenario
question: A builder rewords one of its guard's refusals. The new text renders at 1,200 characters, well under the budget, and `docs/records/guard-messages.tsv` has no row for its key yet. Does the messages check pass it? If not, what does the builder do?
answer: No. A new or changed wording fails until its review is recorded, even when it is within its budget (a refusal or block may run to 1,800 characters, a notice to 900). The check prints "GUARD MESSAGE NEW OR CHANGED, NOT REVIEWED" with the text, its length, its budget and the fix. The fix: run `make guard-messages BUNDLE=1` (in the first tier, `make guard-messages SUITE=<guard> BUNDLE=1`), dispatch one `message-check` on the bundle, then record its verdict with `make guard-messages KEY=<key> VERDICT=PASS BY="<the agent's id>"`. A FAIL is fixed and reviewed again.
source: rust/guard/src/suite_tools/messages.rs, `owes` at line 279 (the `None => said("NEW OR CHANGED, NOT REVIEWED", ...)` arm at line 299; the budgets at lines 48 and 51); 485 T113 (review_owed named), 451 T170

## Q2
kind: scenario
question: A notice's wording has a recorded PASS from message-check, but a later fixture renders it at 1,000 characters, and the PASS row carries no OVER reason. What does the check say, and what are the two ways on?
answer: A notice's budget is 900, so a PASS with no OVER reason does not cover it: the check prints "GUARD MESSAGE OVER BUDGET". The builder either cuts the wording and has it reviewed again, or, only where message-check ruled every word NEEDED, records the verdict with the reason: `make guard-messages KEY=<key> VERDICT=PASS BY="<the agent's id>" OVER="<its reason>"`. A PASS within budget, or one carrying an OVER reason, owes nothing.
source: rust/guard/src/suite_tools/messages.rs, `owes` at line 279 (the PASS arms at lines 295-296); 451 T170, 485 T113

## Q3
kind: scenario
question: A wording failed its first message-check review. It was rewritten and reviewed again. The second review passes FIDELITY but fails BREVITY again. Does the builder keep cutting until the reviewer is satisfied?
answer: No. A second review that fails on BREVITY alone, with FIDELITY passing, leaves the text as reviewed and passes it. The builder records `VERDICT=BREVITY:<the first review's failed key>`. This works only for a true second review: the first key must be a FAIL of the same guard and kind, nothing renders it now, and no other second review has already named it. A FIDELITY failure is still a FAIL and gets fixed. The reason is that two arbiter asks in 15 minutes had ruled on the same loop of reviewer taste, so the round arbiter capped it.
source: rust/guard/src/suite_tools/messages.rs, `second_review` at line 262 (and `owes`'s FAILED ITS REVIEW arm at line 297); 451 T177 (ask:guard-wordings-sleep-and-slot), named in 485 T113

## Q4
kind: scenario
question: A suite now renders a message for the first time. Sessions have read it for weeks, and it renders at 2,000 characters as a refusal. To skip the review, the builder runs `make guard-messages KEY=<key> VERDICT=BASELINE BY="old message"`. What happens?
answer: The command refuses it. The builder sees the budget refusal, since the command stops at the first test that fails: the wording is past its refusal budget of 1,800, and a wording past its budget is never baselined. The refusal says to cut it and have it reviewed (`make guard-messages BUNDLE=1`). Once the wording is within budget, the BY text would be refused next: BY must carry a measured figure (a number): the wording's characters a session, under T177's break-even of 31,680 characters a key, where the review would not repay itself. A wording that already has a verdict keeps it and cannot be baselined either.
source: rust/guard/src/suite_tools/messages.rs, `baselined` at line 657 (refusals at lines 671, 674 and 677); 451 T174/T177, 485 T113

## Q5
kind: scenario
question: A builder writes a new guard refusal that lists the files it would discard. A fixture renders 3 files, but in real use the list can hold dozens. How should the list be written, and will any check flag it if it is not capped?
answer: Call `shared::listed` (`capped`/`capped_n`). It shows the first `SHOWN` items (2, a GUESS knob), each whole and never cut, then `and N more:` with the command that prints them all (for discard, `git status --short`). Where no command prints them, it gives the `cat` of a file under the git directory holding every item (`listed::kept`). Where the whole list is no longer than the capped form, it prints the whole list, so a cap never hides items to save nothing. No check finds an uncapped list, only a budget. The exception is a list that is its fix command's argument, such as the pop-ups' batch refusal (`make modal-bundle KIND=`). That list is never capped and is held whole at its worst case instead.
source: rust/guard/shared/base/src/listed.rs, `capped_n` at line 25 (whole-list fallback at lines 34-38, `SHOWN` at line 18); rust/guard/tree_rules/src/guards/discard_hooks.rs `refusal` at line 276; rust/guard/shared/check_rounds/src/checks/handle.rs `batch_said` at line 600; 451 T170, 451 T177, 485 T124

## Q6
kind: scenario
question: A builder adds a new notice built in Rust, but no case in the guard's suite exercises the path that emits it. The first-tier `make guard-messages SUITE=<guard>` is green. Is the new notice budgeted and reviewed?
answer: No. The check holds only what a guard suite renders (`protocol::keep`, under `hookrun.sh`), so a message no suite case renders is neither held to its budget nor reviewed. This is a limit shared by budget_by_kind and review_owed. The fix is to give a guard that adds or changes a message a suite case that renders it, then run `make guard-messages SUITE=<guard>` in the first tier. When it is red, bundle with `SUITE=<guard> BUNDLE=1`, dispatch one message-check, and record the verdict in the builder's own commit.
source: scripts/container/builder/common.md, "A CHANGED GUARD'S MESSAGES ARE CHECKED IN THE FIRST TIER" at line 87; rust/guard/shared/hooks/src/protocol.rs `keep` at line 196; 470 T09, 485 T124 (the arbiter's ruling on ask:GUARD_MESSAGE_TERSE-format)

## Q7
kind: history
question: The GM asked for guard messages to be shorter with no loss of fidelity, "mechanically enforced". The GM's own sketch was a per-hook comment giving each message's word count and its reviewer. Why was that sketch not taken, and what holds a message instead?
answer: A comment drifts from the text it describes, so the text itself is read instead. Every refusal, block and notice a guard suite renders is kept, keyed by a SHA-256 of guard, kind and the wording, with its variable parts masked (absolute paths, ids and numbers). The check holds each one to its kind's budget and to a recorded verdict in `docs/records/guard-messages.tsv`, so a changed wording gets a new key and owes a new review. Each message also keeps its fix command and escape in full.
source: 451 T170's task line (specs/451-time-retro-and-efficiency/archive/tasks-done/003-T161-T240.md) and plan section (archive/plan-done/023-T100-T175.md, Approach); rust/guard/guide/04-writing-a-guard.md line 51

## Q8
kind: history
question: How were the budgets of 900 characters for a notice and 1,800 for a refusal or block chosen, what tighter option was weighed and turned down, and what moves them?
answer: They were set on 2026-11-23 from the wordings `make hooks-test HOOKS_ALL=1` rendered after T170's cuts. The longest notice was 838 characters (main-tree's), the longest refusal 1,777 (measure's) and the longest block 514, each rounded up. Notices get the tighter budget because a notice is read on the call it rides, often every call, while a refusal or block is read once a fix. The 90th percentiles, 675 and 967, were priced and not taken, since a baselined message was not yet known to be needed. Both budgets are GUESS knobs, moved by a measurement, never targets to defend.
source: 451 T170, plan section (specs/451-time-retro-and-efficiency/archive/plan-done/023-T100-T175.md, item 10); rust/guard/src/suite_tools/messages.rs lines 43-46

## Q9
kind: history
question: A message built in Rust that no suite case renders escapes the check. What mechanical fix was weighed for this, why was it turned down, and what was chosen instead?
answer: 470 T09 weighed a census of `protocol::keep`'s call sites. It was rejected because it would be a new check, and the texts are built from parts that no call site shows whole. Instead a rule was chosen: a new or changed wording gets a suite case that renders it. The rule is stated in the builder's brief, and the SUITE run prints it when the suite renders nothing.
source: 470 T09, commit f346f12aae's Decisions list; scripts/container/builder/common.md line 87

## Q10
kind: history
question: Late in the conversion, process-format run 3 asked that the unrendered-message limit also be said beside review_owed and that the suite-case duty be named. Someone could propose making that duty its own rule, such as `suite_case_owed`. What did the round arbiter rule, and why not a new rule?
answer: The ruling was "continue". The finding was folded into the one fix round already owed for run 3's other six findings, with no fourth run. why.md got one sentence naming both budget_by_kind and review_owed: neither holds nor reviews a message no guard-suite case renders, and the fix for both is a suite case that renders a guard's new or changed message. No new rule name was allowed: a new rule would owe its own tested_behaviors_stated and rules_testable lines and a card entry, on a card terse_card already found too long.
source: specs/485-task-procedures-by-kind/arbiter.jsonl, ruling on ask:GUARD_MESSAGE_TERSE-format (2026-12-15T23:34:56Z); 485 T124 task line and plan section (archive/plan-done/066-T124-T124.md)

## Q11
kind: history
question: The rule that every new or changed guard wording owes one message-check review was cited bare to the ident until 485 T113. Why was it named on GUARD_MESSAGE_TERSE's card as `review_owed` rather than ruled another ident's?
answer: No other ident's card or decision names `message-check` or the guard-messages record: a grep over every process card and decision found this card alone. The review is also held by the same check and the same content key as budget_by_kind. So T113 named it here and cited `owes`, `second_review`, `baselined` and the builder's first-tier step to it. No behavior changed.
source: 485 T113, task line (archive/tasks-done/060-T113-T113.md) and plan section Decisions (1) (archive/plan-done/060-T113-T113.md)

## Q12
kind: scenario
question: A builder adds a new guard refusal whose list grows with the work (one line per open review, say) and caps it with `shared::listed`. Its suite fixture renders two items, well under budget. Is the message held to its budget at the length sessions will meet it?
answer: Not by the suite alone. A suite renders a list-growing message at its fixture's few items, while sessions meet it at many (static-runs' refusal rendered 738 characters in its suite and reached builders at 7,909). The worst cases are held only where `suite_tools/messages/worst.rs` renders the message at `MANY` (40, a GUESS) items, each as long as the longest seen, against its kind's budget and a verdict of its wording. So the builder adds the new message to `worst()` there. With `make guard-messages SUITE=<guard>` (`--only=<guard>`), a guard's check holds that guard's own worst cases alone. The full check holds every one.
source: rust/guard/src/suite_tools/messages/worst.rs, `MANY` at line 32 and `worst` at line 126 (header lines 1-16); rust/guard/src/suite_tools/messages.rs line 525 (`--only`); 451 T170, 470 T09
