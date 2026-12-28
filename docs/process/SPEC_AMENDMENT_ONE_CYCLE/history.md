## One agent runs the loop (2026-11-29, 464 T84)

- **Weighed**: the session running each step of an amendment's review, an agent that runs them all, or a saved workflow script.
- **Rejected**: the session, which had been refused the spec edits and was left running the loop, at six turns and as many wakes a review
  (the GM's question, 464 T84); the workflow, since a script cannot read a verdict or align a task line. Both reasons are in
  `docs/process/audits/review-cycle-agents.md`.
- **Taken**: `one_agent_runs_loop`, a new feature's first spec with it, since the refusal of the session's writes takes one in too (461 T129's
  plan section).
- **Reopens**: over 1 in 10 of the last 40 amendments finished by the session by hand after a STOPPED line (a GUESS).

## The request frozen at the cycle's start (2026-12-12, 477 T389)

- **Weighed**: the request read live, frozen at the first round's draft, or frozen at the cycle's start. The GM asked for the fix (his words of
  2026-12-12, 477 T389).
- **Rejected**: live: in one cycle the request changed four times, the draft widened to newer tasks, a reviewer judged words not yet
  committed, and it took five rounds, 42.5 minutes from first draft to last reply (477 T389's plan section).
- **Rejected**: frozen at the draft, since the drafter would have read the live file before the freeze and the reviewer the frozen one
  (the same section, D-T389-1).
- **Taken**: `request_frozen`, frozen at the cycle's start. Answers RN-187 with `request_frozen`.
- **Reopens**: a cycle whose frozen request had to be thrown away for the GM's later words.

## One drafter across the rounds (2026-12-12, 477 T390)

- **Weighed**: a fresh drafter each round, a fresh one given only the verdict and the diff, or the first one resumed. The GM asked for the
  fix (his words of 2026-12-12, 477 T390).
- **Rejected**: fresh each round, which 464 T84 had chosen because a resumed agent's reply came only after its dispatcher's turn had
  ended, a reason that fell once the reply could be waited on in the turn (`docs/process/audits/review-cycle-agents.md`); fresh with the
  diff, since it still reads the files the items name (477 T390's plan section). That one is kept as the fallback.
- **Rejected**: the new reply told by counting the prompts in the transcript, where the harness writes some of its own.
- **Taken**: `one_drafter_kept` and `earlier_reply_skipped`. A fresh drafter's later round had a median of 4.1 minutes over 45 rounds,
  2026-11-28 to 2026-12-12 (`docs/process/LATER_ROUND_READS_DIFF/measurements/2026-12-12/477-t390-spec-amend-rounds/`), a count that
  replaces the 5 to 6 minutes of 477 T390's line. The 45 minutes is the cycle's own no-reply ceiling, a GUESS.
  Answers RN-187 with `one_drafter_kept`.
- **Reopens**: over 1 in 4 of the last 40 later rounds of a resumed drafter longer than 124 s, the fresh drafter's median in the run of
  2026-12-25 below (a GUESS).

## The plan review inside the cycle (2026-12-13, 477 T435)

- **Weighed**: an amendment's changed plan blocks reviewed by the session after the cycle, or by the cycle before it closes.
- **Rejected**: after it, by the session: feature 485's amendment came back FAITHFUL with three blocks unreviewed, and a batch was refused.
- **Taken**: `plan_review_inside`.
- **Reopens**: a batch refused at the plan gate for blocks a cycle had changed and reported FAITHFUL.

## Open items go to the round's reviewer (2026-12-13, 477 T508)

- **Weighed**: every item a drafter leaves open stopping the cycle for the session, or only those no reviewer can rule.
- **Rejected**: every item: feature 486's cycles had stopped six times that day, each a fresh dispatch of about 2 to 20 minutes, and every
  ruling only restated the record or said to go on (477 T508's plan section; `.claude/agents/spec-cycle.md`).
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

## The draft sized to what was asked, and the plan beside the review (2026-12-25, S1585)

- **Weighed**: shorter templates alone, a cap on the size held by a check, a bound on what the drafter reads with a size as its sign, or a
  cheaper model for the draft; and the plan drafted after the spec's review or beside it. The GM asked why a small feature's spec took so
  long (his words of 2026-12-25, S1585's title).
- **Rejected**: shorter templates alone: the slow feature's drafter never opened one. They are shortened all the same, by the parts that
  builders and reviewers seldom read.
- **Rejected**: a check on the size: a drafter would trim to it, and trimming is not where the minutes go.
- **Rejected**: a cheaper model: untried, and it needs a trial of its own on recorded cases.
- **Taken**: `draft_sized_to_ask` and `plan_drafted_beside_review`, both held by the agents' files. The sizes are a GUESS from feature
  528's two files and the overflow specs.
- **Measurements**: the ten latest cycles by step, and what builders and reviewers open.
  - `measurements/results/2026-12-25T20-03-59Z/` - feature 525's first spec and plan took 46.2 minutes, 22.0 of them the two drafts; 27%
    of 1,788 builder runs opened a spec.
- **Reopens**: either of the next two features drafted this way over 30 minutes from dispatch to a CLEAR plan (a GUESS; about 24 is
  expected of four points), or a reviewer or builder stopped by something a short draft left out.

## The loop is a program (2026-12-28, S2616)

- **Weighed**: a further attempt after 464 T84, not enough because its agent paid a model for every turn of the loop (17.5 M over 67 runs):
  the agent kept at a cheaper tier, a workflow script, or a program that the lane's runner starts.
- **Rejected**: the agent at a cheaper tier: it still reads its whole context at each turn of a loop (S2603).
- **Rejected**: a workflow script, which reaches no shell (S2615's report).
- **Taken**: `one_agent_runs_loop` by `make spec-cycle`. What 464 T84 held against a script is gone: a reply is read by its form, and the
  drafter aligns the task line and judges the lines that may hold an old value, the one judgment the loop had (16 of 67 runs). The agent
  stands until two amendments have run so (S2631).
- **Reopens**: over 1 in 4 of the first 20 cycles by the program ended by its own fault (a GUESS).

## The plan's wording linted before the commit (2026-12-28, S1694)

- **Weighed**: a further attempt after 477 T435, not enough because other: it put the review inside the cycle and left the lint's refusal to
  end it. The lint run by the drafter alone, the refusal sent back alone, or both.
- **Rejected**: the drafter alone: a check that only an agent's file asks for can be skipped, and the cycle would stop as before.
- **Rejected**: the refusal sent back alone: the wording would change after the last round of every such amendment, where it can be right
  before the first.
- **Taken**: both, in `plan_review_inside`, by the program and by the agent `spec-cycle` while it stands. Only the lint's own refusal goes
  back, since a build that fails is not the drafter's; and a feature with no `plan.md` yet owes no plan review, where it had stopped one
  cycle. 8 of the 32 stops reported from 2026-12-14 to 2026-12-25 were this refusal (`measurements/results/2026-12-25T07-22-48Z/`).
- **Reopens**: over 1 in 20 of the next 40 cycle reports a stop on `plan-delta refused` (a GUESS; 8 of 78 before).
