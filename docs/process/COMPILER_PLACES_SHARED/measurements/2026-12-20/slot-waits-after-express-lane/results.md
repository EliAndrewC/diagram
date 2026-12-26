# Build slot waits before and after the express lane (489 T47)

The lane reached develop at 2026-12-19T18:21Z. Read from the usage log's task lines, 2026-12-18T16:48Z to 2026-12-20T02:30Z, tasks with a build and a known first brief, fix-ups left out.

- Started before it: 72 tasks, 2,090 of 6,919 min waiting on a build slot, 30.2%; 50 s a build; median 15.8 min a task.
- Started after it: 26 tasks, 565 of 1,868 min, 30.3%; 49 s a build; median 16.2 min a task.
- `make task-time` says 15% and 9% for the same spans, since it ties only part of the waits to a run: 725 of 3,566 min untied before, 964 of 1,845 min after.
