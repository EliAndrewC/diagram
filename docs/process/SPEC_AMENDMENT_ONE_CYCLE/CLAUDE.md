A spec or plan amendment runs from draft to FAITHFUL as one cycle, by one agent, on one text of the GM's request

The agent `spec-cycle` dispatches the drafter, `spec-amend`, and each round's reviewer, `spec-fidelity`. The rules hold its own
dispatches; an amendment reviewed by hand outside a cycle breaks `one_agent_runs_loop` and keeps none of the others.

- `one_agent_runs_loop`: the session asks once for an amendment, or a new feature's first spec, by `make spec-cycle F= WHAT= HEADING=`,
  whose loop is a program, or by the agent `spec-cycle` until S2631 ends it, and gets one line back, FAITHFUL or STOPPED with the reason. It
  runs no step of the loop itself, though no guard refuses a review it sends by hand. On STOPPED it settles the reason named, then
  dispatches a new cycle.
- `request_frozen`: every drafter and reviewer reads the request as committed where the cycle started (`REQUEST_AT=<sha>` in each prompt),
  and a later round's diff leaves `request.md` and its parts out. Words the GM adds meanwhile are the next amendment's: no item
  rests on them, and the reply's `later words` clause says that the request moved.
- `one_drafter_kept`: a later round resumes the drafter of the first by `SendMessage`. A fresh one, given the verdict and the diff, only
  where the message is refused or fails, or where no reply in form comes in 45 minutes (a GUESS). The reviewer is never resumed.
- `earlier_reply_skipped`: the wait on a resumed drafter names the reply saved before (`make wait-reply ... PRIOR=<file>`), and a reply with
  that same text is none yet. A prior reply that cannot be read is an error, not a wait.
- `open_items_ruled_in_round`: an item the drafter leaves open that a reviewer can rule goes to that round's reviewer (`FOR REVIEW:`), who
  rules each before its verdict. Only one no reviewer can rule, the GM's words silent or a genuine fork, stops the cycle (`NOT
  SETTLED:`, `NOT RULABLE`).
- `plan_review_inside`: after FAITHFUL and before it closes, the cycle has the plan blocks owed a review judged by a fresh reviewer, and
  commits a CLEAR. The drafter runs the plan's lint (`make plan-delta`) before it commits a plan, and a refusal after FAITHFUL goes back
  to it once, to mend the wording alone. BLOCKED, a second refusal or a block still owed ends it STOPPED.
- `draft_sized_to_ask`: a first spec is about 3 KB and 1 KB for each point the GM agreed, a first plan about 2 KB and 0.7 KB for each
  decision (GUESS), from the templates. The drafter reads for the words it writes, traces no design through the code and measures nothing
  new: how a task does its work is its builder's plan section.
- `plan_drafted_beside_review`: where a first plan is asked with the first spec, the drafter writes it to a scratch file while round 1
  judges the spec, and commits it, aligned, once the spec is FAITHFUL.

No escape: a cycle that cannot keep one stops and says why. The round cap is `ROUND_ARBITER_RULES_AT_TRIPWIRE`'s, the later round's diff
`LATER_ROUND_READS_DIFF`'s, and what a plan block owes `PLAN_REVIEWED_BEFORE_TICK`'s.
