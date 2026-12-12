process-format: COORDINATOR_ONLY_ORCHESTRATES - 10 finding(s) (fourth run, 2026-12-12, bundle /diagram/.git/l7r-process-format/20261212T060047Z/COORDINATOR_ONLY_ORCHESTRATES.md, after 483 T24)

terse_card: HOLDS
decisions_weighed: BROKEN - measurements/quiz/questions.md Q3's answer quotes the GM: "\"how do we enforce the correct behavior for this kind of small write\"".
decisions_weighed: BROKEN - measurements/quiz/questions.md Q5's answer quotes the GM: "The GM, 2026-11-30, still saw \"lots and lots of activity and diffs\"".
decisions_weighed: BROKEN - measurements/quiz/questions.md Q11's answer quotes the GM: "The GM, 2026-12-11: \"Surely this kind of threshold should be about the percentage of tasks rather than the number of hours or calendar days.\"".
decisions_weighed: BROKEN - history.md "Scripts over the logs", second Rejected bullet: "the task drew the line past a one-line read, sending only the longer script to a measurement brief or a read agent" - what the task did, not why.
decisions_weighed: BROKEN - history.md "A tooling fix in code", Taken: "477 T309 the builder task, settled with `ARBITER_FIX`." - records what was done.
no_always_true: BROKEN - refs.json "derived_unchecked": "citations, named_by and rules are derived from files outside this directory and never compared by check process-idents (a missing one is refused); names is compared - make process-refs writes them all" - generated, true of every ident.
no_always_true: BROKEN - why.md main_session_alone: "The hook tells the main session by the payload's missing `agent_id`, as the pool-idle and context-cap guards do." - shared with two other guards.
particular_reasons: HOLDS
behavior_named: HOLDS
no_duplication: BROKEN - why.md git_writes: "It is judged as an Edit of the paths it names." - restates the card.
no_duplication: BROKEN - why.md git_discards: "Only `other_writes` lets it through; a discard of a spec or code file is a git write `spec_and_plan_writes` or `code_writes` still holds." - the second half is part of the rule and stands only in why.md; the card's git_discards lacks the limit.
no_duplication: BROKEN - why.md carries: "and the hook, which tells the main session apart (`main_session_alone`), judges it" - a rejected option's reason, in history already.
task_share_thresholds: HOLDS
Token use reported by the agent: about 47k input, 3k output.
