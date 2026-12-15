## Q1
answer: The Stop is held. A POOL_IDLE_OK line over a standing pick is not taken at its word: the Stop stays held and the firing is recorded `POOL_IDLE_OK-undecided`. The escape passes only where no pick stands. The coordinator should brief the pick (the `make builder-brief` command the block names). If something really keeps it from being worked, it should record a decision: the line's `waits=`, `make pool-hold` with a reason, or a `SCHED_OK` naming the pick and why. A pause also works.
from: ident/CLAUDE.md, ident/why.md (decision_clears)

## Q2
answer: The Stop passes, recorded `brief-running`. A `make builder-brief` of the coordinator's tree that is running counts as the handout. That covers one found in /proc, or a background Bash call of this session running one with no notice yet. No SCHED_OK is needed. The history rejected holding over a running brief because it forced SCHED_OK answers that set the pick aside for 4 h.
from: ident/CLAUDE.md (brief_is_handout), ident/why.md, ident/history.md

## Q3
answer: The Stop passes, because `no_handout_passes` asks the same decision `make builder-tree` makes. The tool refuses every pick for the coordinator's own commits that its hand-in base (staged) lacks, so no handout would serve any pick. The pass is recorded as a refusal pass (the measurements list `clone-refused` and `handout-refused`; I take this case to be the clone refusal, but the files do not say so outright). The refusal is said once for a pair of tips, since the same tips meet the same refusal. What clears it is the coordinator's commit reaching `staging` through `make file-staged`, which removes the cause. The files do not say outright whether a tip moving also clears it.
from: ident/why.md (no_handout_passes), ident/history.md, measurements counts.tsv

## Q4
answer: Under `make pool-pause` the idle rule holds nothing, and the Stop passes, recorded `pool-paused`. Each task filed meanwhile is held as it is filed. So `make pool-resume` brings back no burst of picks. The GM's own pause never lifts itself. It ends by `make pool-resume`. A `make pool-run` list setting also lifts a standing pause, and `pool-run CLEAR=1` puts it back. Only a soft-cap pause (`SOFT_CAP=1`) is lifted by the first Stop after that account's cap is raised above the recorded figure. What the pause leaves holding (the open batch and owed lines) is `COORDINATOR_KEPT_AWAKE.pause_holds_wake`'s.
from: ident/why.md (pause_silences), ident/history.md, ident/CLAUDE.md

## Q5
answer: A list whose every task is done hands out nothing else until a new list, `make pool-run CLEAR=1` or `make pool-resume`. So the Stop holds nothing and passes, recorded `run-done`. I take `builder-next` to offer nothing else too, but the files do not say what it prints. The runner says the list is done twice: on `develop` as a wake asking for the next list, and on main as information that wakes no one. The session gets work handed out again by setting a new `make pool-run TASKS=...`, or by `make pool-run CLEAR=1` or `make pool-resume`. The other features' READY entries stay off the list and hold no Stop.
from: ident/why.md (run_list), ident/ident.json, measurements commands.txt

## Q6
answer: Only under a condition. At the default `run-dispatch` = `session`, nothing starts building them, and the coordinator briefs each task itself. With the knob at `runner` (set by `make tiers SET=` with a reason), `make pool-run` starts the lane's runner where the lane serves hand-ins. That runner then briefs the list's tasks in order as trees free, with no hand briefing. A run list set with no runner alive would otherwise start nothing. The runner also retries a refused brief after 60 s (`LANE_RUN_RETRY_S`), resumes a stopped builder up to twice, and takes no second launch into a tree a live builder works.
from: ident/why.md (runner_dispatches), ident/CLAUDE.md

## Q7
answer: What 468 T163 did: it weighed a `SCHED_OK` remembered as a hold. It also held a lane repair by its id, because "never held" had left the Stop naming repair r224, which waited on an unlanded arbiter fix, at every turn from ~04:10Z on 2026-12-05. What 470 T151 changed: only `make pool-hold` writes a hold, and it is lifted at its task's tick. A remembered SCHED_OK was rejected because on 2026-12-05 468 T228 and 470 T136 stood held until lifted by hand, done tasks too. Why 470 T158 reversed part of that: the files do not say what it reversed or why. They only say the SCHED_OK pass went into a record of its own. Where a SCHED_OK's pass lives now: in a record of its own, `BUILDER_SCHEDULING_POLICY`'s, not in a pool-hold.
from: ident/history.md (What a wait or a hold clears), ident/why.md

## Q8
answer: Because the stated reason let the coordinator escape while work was waiting. From ~18:40Z on 2026-12-05 the coordinator ended turns with `POOL_IDLE_OK` saying nothing else could be briefed, while `make builder-next` offered tasks filed since (468 T209, T211, 470 T132). Those tasks stayed unbriefed until the GM asked (470 T133). The GM's amendment made the test a recorded decision (`decision_clears`: the guard computes the pick itself, and the escape passes only where nothing can be briefed). 468 T107's standing escape, one POOL_IDLE_OK passing every later Stop over the same pick, was retired with it.
from: ident/history.md

## Q9
answer: A prose `queue.md` was kept in the session's memory and handed out from it, so code could not name the next task. Typed states in it ("LANDED", "In flight") went stale. A file with one entry per line, two words by place and every other field named, can be parsed by code, and its state is computed from the task boxes, the pool's log and its registry. A missing or misspelled field is refused by name and line. Tab-separated columns were rejected because a tab cannot be seen and a row a cell short reads as another row. A fenced block in prose was rejected because it breaks with the prose.
from: ident/history.md, ident/why.md

## Q10
answer: It lives now in `COORDINATOR_KEPT_AWAKE.unwoken_stop` (477 T399), with its reasons in that decision's history. It was moved because the wake source is the wake layers' decision (the GM, RN-188, in 477's `request.md`). Kept here as a rule, it could not change without changing `COORDINATOR_KEPT_AWAKE`.
from: ident/history.md

## Q11
answer: So that a builder's finish wakes the coordinator only when its report owes it something, and not at every freed tree. The coordinator briefing each next task at each freed tree was weighed against the lane's runner briefing it (477 T416, RN-191), and the runner was taken, with `make pool-run` starting the runner (477 T420). The files do not say what the GM asked in his own words, and they record no measurement behind the change. The knob `run-dispatch` defaults to `session`, because a runner-started run-list builder was a kind of dispatch no live run had measured, and `runner` is set for a measured trial. For the session to keep working, the coordinator's own walk passes the runner's picks over while the runner lives. It names them again once no runner lives, and it handles refusals and reports that owe it something. A ~15% share of the coordinator's turns were wakes with nothing to do (477 T546), but that figure is for the later wake filter, not for T416.
from: ident/history.md, ident/why.md
