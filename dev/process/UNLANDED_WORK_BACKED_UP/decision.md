# UNLANDED_WORK_BACKED_UP: unlanded work is backed up off the machine

## The decision

At every `done` or `push`, landed or refused, the tree's HEAD is pushed to a remote-only backup branch, fast-forward only and never forced, and the backup is deleted once `main` holds it.

Label `RULED`: the GM's words stand in `specs/321-clone-backup-branches/request.md` (2026-10-04).

## Its guards

| rule | mechanism |
|---|---|
| **unlanded work is backed up, to a branch that is not a local branch** (feature 321, GM 2026-10-04: push *"any time we are finishing work"*, never per save, and *"deleted after their contents have been merged into main"*). At every `done` or `push`, landed or refused - the open-task refusal is the case that most needs it - `sync-with-main.sh` pushes the clone's HEAD to the remote-only `refs/heads/backup/<clone-name>` on GitHub, fast-forward only and never forced, unless it is already there or `main` holds it; a backup that would need a force is left as it is, and the step says HEAD is NOT backed up and prints the fetch-merge-push that resolves it, the GM's to run. It deletes the clone's own backup once `main` contains it, and sweeps every other `backup/*` that `main` contains; a delete is conditional on the tip it judged. No local branch is created, so `no-branch-hooks.sh` has nothing to refuse, and neither it nor `repo_safety_hooks.rs` refuses the push or its delete. A failure is one line and never changes the stop's outcome | an EXIT trap in [`scripts/sync-with-main.sh`](../../../scripts/sync-with-main.sh) (`backup_step`); `tests/hooks/test-sync-with-main.sh` 11-14; the permitted push and delete pinned in `tests/hooks/test-no-branch-hooks.sh` and `rust/guard/src/guards/case_tables/repo_safety.rs` |
