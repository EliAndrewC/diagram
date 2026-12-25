A task in the middle of its work leaves half-done commits in the tree that works it; the hold keeps them off `main` until the task
is handed in, while every finished task of the same feature lands without waiting for the feature to close.

`active_task_holds` holds a landing through the tasks being worked, not through every open box: only a task being worked leaves half-done
commits, so a box nobody has started is just a box. A box nested under the started task's line, a research pass's, is part of that task,
so while one is open the task is not done and holds as its own box does. This tree's own started task holds whatever the delta carries,
since the delta is that tree's work; another tree's started task holds only where the push carries its edits, because another tree's
started task says nothing about a push that carries none of its edits. That reach is what the event log's edit lines show: an edit of
another tree the log does not record holds nothing. The delta is read against `develop` at a landing too: what stands there came by a
hand-in or a filing, so half-done work is not on it, and a started task's edits stay in its own tree. A mark whose tree no longer exists
is no start, since no tree is left whose half-done work it could stand for. An error or no answer counts as holding at the push, so a
misread fails closed there; why the CI merge reads one as holding nothing is unexplained. A feature whose status line closes it (Done,
Superseded by, Withdrawn) holds nothing whatever its boxes. Why the GM-review box holds nothing is unexplained. The push asks the hold
before its slower checks, so that a push it refuses has not waited for them.

`spec_claim_passes` is the spec-number claim: a feature's number is claimed by the push of its `specs/` directory alone. It passes while
the feature's tasks are open so that a session working beside it sees the number taken. It is that feature's own directory alone, since
whatever rode along would be landed with the work unfinished.

`landing_own_tasks`: the tasks a landing carries are finished by that landing, so they hold nothing. Since each box is ticked in
the hand-in that carries its work (`TASK_TICK_BRANCH`, `docs/process/TASK_TICK_BRANCH/`), a landed task's box is ticked before the
push and holds nothing of itself, so the ids matter there to the ready ruling (`ready_beside`). Their ids are read in the feature
`SPECIFY_FEATURE` names alone, since another feature can have a started task of the same id.

`ready_beside` exists because several tasks are started at once, and a finished one need not wait for another still open. The plan, tasks
and plan-review files are judged by section, and the review ledger by nobody, since every task writes them. The exemption is the landed
feature's alone, since another feature's started task whose edits the delta carries is unfinished work of that feature. A landing of
several features names each other ready group as `<feature>:<task>`, so a completed group is not left for the next landing.

`waits_on_holds_ticks`: why a feature's ticks wait on the feature its spec names, rather than its landing, is unexplained in the
sources read.

`filing_holds_back` takes the landing's own readings (the review gate's spec verdict, the Affects check, the push's closing check), never
a copy of them, of every feature directory the filing's delta touches, read from the commit `staging` would move to. A feature directory
the landing refuses stops every batch behind it, and no builder in the batch can answer the refusal. `develop` is asked for itself,
because the two branches hold different files: a row green on `staging` may lean on one that waits there. What fails on `develop` only
waits, since it stands on `staging` already. The whole directory is held, and the filing tree keeps the drafts merged under `staging`'s
new tip, so its later filings build on what `staging` holds. A reviewer note whose pointer reaches a held directory is held with it, since
it would land pointing at nothing. The rows that read what a push changes (the plan gate, spec-lint, the pointers, the conflict markers,
the GM's questions) are asked of what the filing brings alone: a feature refused already is refused whatever the filing does, and the
filing may be its cure. A check that reads the whole tree is asked only where the filing's own diff can trip it, since it takes seconds
and most filings write task lines alone; its finding names no one directory to hold, so it stops the filing. The audit register's escape
is that check's own, asked here as at a hand-in; no other check of the filing has one to honor. The closing check needs the code's claims,
so it runs in a detached worktree of that commit, made only for a filing that reads closed (3.4 s to add one, measured on 2026-12-06's
repository of 23,403 files: `history.md`, the entry of 2026-12-07).
