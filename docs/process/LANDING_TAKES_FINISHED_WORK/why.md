A task in the middle of its work leaves half-done commits in the tree that works it; the hold keeps them off `main` until the task
is handed in, while every finished task of the same feature lands without waiting for the feature to close.

`active_task_holds` holds a landing through the tasks being worked, not through every open box: only a task being worked leaves
half-done commits, so a box nobody has started is just a box. A box nested under the started task's line, a research pass's, is
part of that task, so while one is open the task is not done and holds as its own box does. This tree's own started task holds
whatever the delta carries, since the delta is that tree's work; another tree's started task holds only where the push carries its
edits, because with builders in parallel trees (2026-11-25) one builder's start refused another's push of an unrelated task. That
reach is what the event log's edit lines show: an edit of another tree the log does not record holds nothing. The delta is read
against `develop` at a landing too: what stands there came by a hand-in or a filing, so half-done work is not on it, and a started
task's edits stay in its own tree. Read against `main`, the hold would have refused 8 of the last 250 pushes to 2026-12-21, each for
another task's own commit of a file the started task was editing. A mark whose tree no
longer exists is no start, since its task can then be neither unstarted nor withdrawn from that tree. An error or no answer counts
as holding at the push, so a misread fails closed there; why the CI merge reads one as holding nothing is unexplained. A feature
whose status line closes it (Done, Superseded by, Withdrawn) holds nothing whatever its boxes. Why the GM-review box holds nothing
is unexplained. The hold is asked at the push (`scripts/sync-with-main.sh`, before its slower checks), and the same reading is
asked in process by `make land` and by the CI merge.

`spec_claim_passes` is the spec-number claim: a feature's number is claimed by the push of its `specs/` directory alone. Two
features held at once, or any path outside that directory, refuse as before; why the claim passes while the feature's tasks are
open is unexplained beyond the claim itself.

`landing_own_tasks`: the tasks a landing carries are finished by that landing, so they hold nothing. Since each box is ticked in
the hand-in that carries its work (`TASK_TICK_BRANCH`, `docs/process/TASK_TICK_BRANCH/`), a landed task's box is ticked before the
push and holds nothing of itself, so the ids matter there to the ready ruling (`ready_beside`). Their ids are read in the feature
`SPECIFY_FEATURE` names alone, since another feature can have a started task of the same id.

`ready_beside` exists because the coordinator's tree ran several builders and the one started mark names whichever task started
last: on 2026-11-21 three tasks, each CLEAR and closing-checked, were refused as held by a fourth started 61 s earlier, and the
session moved the mark by hand to land them. A task ruled ready is started (`task-starts.jsonl`), its plan section carries a
current CLEAR, and none of the delta's files holds an edit another open task's line names; the plan, tasks and plan-review files
are judged by section, and the review ledger by nobody, since every task writes them. The exemption is the landed feature's alone,
since another feature's started task whose edits the delta carries is unfinished work of that feature. A landing of several features names
each other ready group as `<feature>:<task>`, so a completed group is not left for the next landing.

`waits_on_holds_ticks`: why a feature's ticks wait on the feature its spec names, rather than its landing, is unexplained in the
sources read.

`filing_holds_back` takes the landing's own readings (the review gate's spec verdict, the Affects check, the push's closing
check), never a copy of them, of every feature directory the filing's delta touches, read from the commit `staging` would move to.
Without it, drafts filed onto `staging` on 2026-12-01 stopped every lane batch on its first pass with a refusal no builder could
answer, and on 2026-12-07 a closing report filed spec-only refused a whole batch at its push. The whole directory is held, and the
filing tree keeps the drafts merged under `staging`'s new tip, so its later filings build on what `staging` holds. A reviewer note whose pointer reaches a held directory is held with it, since it would land pointing at
nothing. The rows that read what a push changes (the plan gate, spec-lint, the
pointers, the conflict markers, the GM's questions) are asked of what the filing brings alone: a feature refused already is refused
whatever the filing does, and the filing may be its cure. `develop` is asked apart from `staging` because the review a tick leans
on may stand on `staging` alone. A check that reads the whole tree is asked only where the filing's own diff can trip it, since it
takes seconds and most filings write task lines alone; its finding names no one directory to hold, so it stops the filing. The closing check needs the code's claims, so it runs in a detached worktree of that commit, made only for a filing that
reads closed (3.4 s to add one, measured on 2026-12-06's repository of 23,403 files).
