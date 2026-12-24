- `make guard-log GUARD=builder-pool FULL=1`: each firing of the rule `lane-runner-killed` (both refusals log under it), with its
  command, and each escape, `lane-kill-ok`. The run counts them and how many could not have reached a runner or its gate.
- The lane's log (`<git common dir>/l7r-lane/lane.jsonl`): the `stop` lines whose `why` is `make lane-stop NOW=1`, by runner.
- Its limits: the guard's log shows a refused command, never one the guard failed to refuse, and reaches back only a few days in full.
