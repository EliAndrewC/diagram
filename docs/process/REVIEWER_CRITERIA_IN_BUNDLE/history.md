## Shared agents, each decision's criteria in the bundle (2026-12-07, 479 request.md, "Amendment 1"; 479 FR-020, 479 D17)

- **Weighed**: the GM's question there: a reviewer brief for each standard, or shared reviewers with one brief each, fed what is particular
  to a decision.
- **Rejected**: a reviewer for each decision: a new agent is worth making only where the verdicts, the reading or the tools differ.
- **Taken**: `criterion_kept_with_decision`, `no_agent_for_one_criterion` and `shared_agent_fed_criteria`. The session's answer, which the GM
  approved with the rest of amendments 1 and 2.
- **Reopens**: a criterion that no existing agent can judge with its own verdicts, reading and tools.

## The tier review carries them first (2026-12-07, 479 T11)

- **Weighed**: which text the reviewer is given, from which commit, and where it is told how to use it.
- **Rejected**: the whole of `criteria.md`: the agent would judge criteria meant for another.
- **Rejected**: the text in the working tree: it is not what the change under review left.
- **Rejected**: a line in `spec-fidelity`'s own file on how to apply them: it would reach every mode of that agent, and only a bundle
  that holds criteria needs it.
- **Taken**: the matching sections alone, at the last citing change, under a heading of the bundle that says how to apply them.
- **Reopens**: a criterion naming an agent whose bundle does not carry it.

## An ident of its own (2026-12-25, 528 T75)

- **Weighed**: which decision owns the rules: `AGENT_SHARED_PROMPT_IN_FILE`, `DECISION_FILES_HELD_TO_FORMAT`, `REVIEWER_CALIBRATION`, or an ident
  of its own; and one rule or three.
- **Rejected**: `AGENT_SHARED_PROMPT_IN_FILE`: it keeps text that every dispatch repeats out of the prompts, for the cost of sending it.
  It does not say where a decision's criterion lives, and either could change with the other standing.
- **Rejected**: `DECISION_FILES_HELD_TO_FORMAT`: it governs how a decision's files are written, not how a reviewer is given its criterion.
- **Rejected**: `REVIEWER_CALIBRATION`: it measures how harsh a reviewer is, whatever it is asked to judge.
- **Rejected**: one rule: the check holds the first, half of the second and none of the third, so a citation of one rule could not say which.
- **Taken**: this ident with three rules; no behavior changed. The bundles that carry no criterion are filed as a task of their own.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T08-11-10Z/` - 11 criteria of 9 decisions, naming 11 agents; none names `spec-fidelity`, the one agent whose
    bundle carries them.
- **Reopens**: the filed task's outcome: other bundles carrying the criteria, or the rule changed.
