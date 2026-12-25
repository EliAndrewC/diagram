## One agent runs the loop (2026-11-29, 464 T84)

- **Weighed**: the session running each step of an amendment's review, an agent that runs them all, or a saved workflow script.
- **Rejected**: the session, which had been refused the spec edits and was left running the loop, at six turns and as many wakes a
  review (the GM's question, 464 T84); the workflow, since a script cannot read a verdict or align a task line.
- **Taken**: `one_agent_runs_loop`.
- **Reopens**: over 1 in 10 of the last 40 amendments finished by the session by hand after a STOPPED line (a GUESS).

## The request frozen at the cycle's start (2026-12-12, 477 T389)

- **Weighed**: the request read live, frozen at the first round's draft, or frozen at the cycle's start. The GM asked for the fix (his words of
  2026-12-12, 477 T389).
- **Rejected**: live, which had widened one amendment mid-run; frozen at the draft, since the drafter would have read the live file before
  the freeze and the reviewer the frozen one.
- **Taken**: `request_frozen`, the text committed at the start; the diff leaves the request out only for a prompt that names the commit.
- **Reopens**: a cycle whose frozen request had to be thrown away for the GM's later words.

## One drafter across the rounds (2026-12-12, 477 T390)

- **Weighed**: a fresh drafter each round, a fresh one given only the verdict and the diff, or the first one resumed. The GM asked for the
  fix (his words of 2026-12-12, 477 T390).
- **Rejected**: fresh each round, which 464 T84 had chosen because a resumed agent's reply came only after its dispatcher's turn had
  ended, a reason that fell once the reply could be waited on in the turn; fresh with the diff, since it still reads the files the
  items name. That one is kept as the fallback.
- **Rejected**: the new reply told by counting the prompts in the transcript, where the harness writes some of its own.
- **Taken**: `one_drafter_kept` and `earlier_reply_skipped`.
- **Reopens**: a later round of a resumed drafter with a median over the fresh one's 4.1 minutes.

## The plan review inside the cycle (2026-12-13, 477 T435)

- **Weighed**: an amendment's changed plan blocks reviewed by the session after the cycle, or by the cycle before it closes.
- **Rejected**: after it, by the session: feature 485's amendment came back FAITHFUL with three blocks unreviewed, and a batch was refused.
- **Taken**: `plan_review_inside`.
- **Reopens**: a batch refused at the plan gate for blocks a cycle had changed and reported FAITHFUL.

## Open items go to the round's reviewer (2026-12-13, 477 T508)

- **Weighed**: every item a drafter leaves open stopping the cycle for the session, or only those no reviewer can rule.
- **Rejected**: every item: feature 486's cycles had stopped six times that day.
- **Taken**: `open_items_ruled_in_round`.
- **Reopens**: a reviewer's ruling on an open item that the GM overturns.

## An ident of its own (2026-12-25, 528 T41)

- **Weighed**: which decision owns these rules, cited until now as guesses: `LATER_ROUND_READS_DIFF`, `COORDINATOR_ONLY_ORCHESTRATES`,
  `SPEC_REVIEWED_BEFORE_BUILD`, `PLAN_REVIEWED_BEFORE_TICK`, `CHECKS_DECIDE_THEN_FREEZE`, or an ident of their own.
- **Rejected**: `LATER_ROUND_READS_DIFF`: it says what a later round's reviewer reads, not who drafts or from which text of the request.
- **Rejected**: `COORDINATOR_ONLY_ORCHESTRATES`: it says what the session may not write, and would stand whoever ran the loop.
- **Rejected**: `SPEC_REVIEWED_BEFORE_BUILD` and `PLAN_REVIEWED_BEFORE_TICK`: they say that a review is owed, not how an amendment gets to one.
- **Rejected**: `CHECKS_DECIDE_THEN_FREEZE`: it freezes the text a check judges; the request is what the text is judged against.
- **Taken**: this ident, each rule as the agents' files and the code have it; no behavior changed. The plan's wording linted only after
  FAITHFUL is filed as 528 T106.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-22-48Z/` - from 2026-12-14 to 2026-12-25, a resumed drafter applied a verdict in a median 63 s
    (43 rounds) and a fresh one in 124 s (11). Of 78 cycle reports 32 told of a stop: 11 on an item not settled, 8 on the plan's
    wording after FAITHFUL.
- **Reopens**: a rule of the cycle found in its agent's file that this card does not hold.
