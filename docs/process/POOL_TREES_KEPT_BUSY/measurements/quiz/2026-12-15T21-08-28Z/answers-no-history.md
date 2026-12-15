## Q1
answer: The Stop is held (blocked), the line recorded as `POOL_IDLE_OK-undecided`, because over a standing pick the escape clears nothing. The coordinator should instead brief the pick (make builder-brief), or record a decision that clears it - a queue `waits=`, `make pool-hold` (with a reason), or a `SCHED_OK` naming the pick and why.
from: ident/CLAUDE.md; ident/why.md (decision_clears)

## Q2
answer: The Stop passes, recorded `brief-running`, because a running `make builder-brief` of the coordinator's tree (seen in /proc, or as a background Bash call of this session with no notice yet) counts as the handout. No SCHED_OK is needed, since the brief is the handout and nothing holds the Stop.
from: ident/CLAUDE.md (brief_is_handout); ident/why.md

## Q3
answer: The Stop passes, recorded as a refusal pass (`base-refused` / the take's refusal), because `make builder-tree` would refuse every pick and so no handout could serve them. A refused base is said once per pair of tips. It clears when the base is no longer refused: the coordinator hands its commit in with `make file-staged`, or the tips of staging or origin/main move so the refusal is asked again. (A pick whose handout starts at staging's tip would still be served, so held.)
from: ident/why.md (no_handout_passes); ident/CLAUDE.md

## Q4
answer: Under `make pool-pause` the idle rule holds nothing, so the Stop passes, recorded `pool-paused`. Each task filed meanwhile is held as it is filed. The GM's pause never lifts itself; it ends with `make pool-resume`, which brings back no burst of picks. (Only a soft-cap pause, SOFT_CAP=1, lifts itself, after that account's cap is raised.)
from: ident/why.md (pause_silences)

## Q5
answer: A list whose every task is done hands out nothing else until a new list, so builder-next names no picks from the other features' queues and the Stop holds nothing (passes, recorded `run-done`). The runner says so twice: on develop as a wake asking for the next list, and on main as information that wakes no one. Work is handed out again by setting a new list (`make pool-run`), `make pool-run CLEAR=1`, or `make pool-resume`.
from: ident/why.md (run_list); ident/measurements/CLAUDE.md

## Q6
answer: Only if the `run-dispatch` knob is set to `runner` (via `make tiers SET=` with a reason). Then `make pool-run` starts the lane runner where the lane serves hand-ins, and the runner briefs the list's next task as a tree frees (subject to memory and refusal retries). At the default, `session`, nothing starts: the coordinator briefs the tasks itself.
from: ident/why.md (runner_dispatches)

## Q7
answer: cannot tell
from: ident/why.md names no 468 T163, 470 T151 or 470 T158 (history.md is not in this bundle). Only: the rules for a SCHED_OK are BUILDER_SCHEDULING_POLICY's (ident/CLAUDE.md, Owners), and a SCHED_OK naming the pick and why clears it as a recorded decision.

## Q8
answer: Partly. The guard takes a recorded decision, not a word: only `waits=`, `make pool-hold` or a `SCHED_OK` clears a pick, and over a pick a `POOL_IDLE_OK` line holds the Stop (recorded `POOL_IDLE_OK-undecided`); it passes only where no pick stands. The counts show a "standing-escape" pass marked retired, so that is probably the earlier escape retired. The incident and the wording of the GM's amendment: cannot tell.
from: ident/why.md (decision_clears); ident/measurements/results/2026-12-15T19-41-25Z/counts.tsv

## Q9
answer: Partly. The queue is a file code reads, so each entry's state can be computed and judged. Two words have a place (the tasks and the kind); every other field is named, in any order, so a missing or misspelled one is refused by name and line. The prose queue could not be named by code. Why not tab-separated columns or a fenced block in prose: cannot tell.
from: ident/why.md (opening, queue_file)

## Q10
answer: Partly. It lives in COORDINATOR_KEPT_AWAKE, which owns the Stop's lane wait, stall and owed dispatch. Why it was moved: cannot tell.
from: ident/CLAUDE.md (Owners)

## Q11
answer: Partly. Under `runner`, a builder's finish need not wake the coordinator to fill its tree; the lane's runner briefs the run list's next task. It is a knob and the default stays `session`, because a runner-started run-list builder was a kind of dispatch no live run had measured, so `runner` is set for a measured trial. What the GM asked for, what was measured, and what the session had to keep working: cannot tell.
from: ident/why.md (runner_dispatches)
