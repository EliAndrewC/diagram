## Shared agents, each decision's criteria in the bundle (2026-12-07, 479 request.md, "Amendment 1"; 479 FR-020, 479 D17)

- **Weighed**: the GM's question there: a reviewer brief for each standard, or shared reviewers with one brief each, fed what is particular
  to a decision.
- **Rejected**: a reviewer for each decision: a criterion alone does not meet the condition `no_agent_for_one_criterion` sets for a new
  agent.
- **Taken**: `criterion_kept_with_decision`, `no_agent_for_one_criterion` and `shared_agent_fed_criteria`. The session's answer, which the
  GM approved with the rest of amendments 1 and 2. Answers RN-098 with `criterion_kept_with_decision`.
  Answers RN-098 with `no_agent_for_one_criterion`.
- **Reopens**: a criterion that no existing agent can judge with its own verdicts, reading and tools.

## The tier review carries them first (2026-12-07, 479 T11)

- **Weighed**: which text the reviewer is given, from which commit, and where it is told how to use it. The commit, ef786f0b66, records this
  entry's choices and reasons; the task's line does not.
- **Rejected**: the whole of `criteria.md`: the agent would judge criteria meant for another.
- **Rejected**: the text in the working tree: it is not what the change under review left.
- **Rejected**: a line in `spec-fidelity`'s own file on how to apply them: it would reach every mode of that agent, and only a bundle
  that holds criteria needs it.
- **Weighed**: the agent named inside `what`, as 479 D17 can be read, or in a field of its own.
- **Rejected**: inside `what`: no tool could read it there and check it.
- **Weighed**: which lines of a diff count as a citation, and whether a fix-up's check carries the criteria. The commit gives the reasons
  for what was taken, in `why.md` now, and records no other option.
- **Taken**: the `agent` field, in `criterion_kept_with_decision`; every line of a diff, and the fix-up's check too.
- **Taken**: the matching sections alone, at the last citing change, under a heading of the bundle that says how to apply them.
- **Reopens**: a criterion naming an agent whose bundle does not carry it.

## An ident of its own (2026-12-25, 528 T75)

- **Weighed**: which decision owns the rules: `AGENT_SHARED_PROMPT_IN_FILE`, `DECISION_FILES_HELD_TO_FORMAT`, `REVIEWER_CALIBRATION`, or an
  ident of its own; and one rule or three.
- **Rejected**: `AGENT_SHARED_PROMPT_IN_FILE`: it keeps text that every dispatch repeats out of the prompts, for the cost of sending it.
  It does not say where a decision's criterion lives, and either could change with the other standing.
- **Rejected**: `DECISION_FILES_HELD_TO_FORMAT`: it governs how a decision's files are written, not how a reviewer is given its criterion.
- **Rejected**: `REVIEWER_CALIBRATION`: it measures how harsh a reviewer is, whatever it is asked to judge.
- **Rejected**: one rule: the check holds the first, half of the second and none of the third, so a citation of one rule could not say
  which.
- **Taken**: this ident with three rules; no behavior changed. That 11 criteria reach no bundle is left standing: S10
  chooses between bundles that carry them and a changed rule.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T08-11-10Z/` - 11 criteria of 9 decisions, naming 11 agents; none names `spec-fidelity`, the one agent
    whose bundle carries them.
- **Reopens**: S10's outcome.

## One criterion in the plan review's bundle (2026-12-26, 529 T03)

- **Weighed**: every criterion of `spec-fidelity` in a plan review's bundle, or the one of `PROCESS_CHANGE_NAMES_ITS_RULE`.
- **Taken**: `shared_agent_fed_criteria` for the one: it holds for each tooling task, whatever its files cite, and at the plan there is no change
  yet whose citations would name the others.
- **Reopens**: a second criterion written for the plan review.
