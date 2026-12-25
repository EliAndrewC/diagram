### {T} (the readers of the legacy maps' old path, and the link's end)

- **Serves**: FR-027, FR-009, FR-003.
- **What changes**: each live reference to `legacy-hand-authored-pool/` names `pool/legacy/`: Rust, scripts, the Makefile, documents, links, agent files,
  comments, the old rules of `.gitignore`. In any order, a crate at a time. Last the link, and what the earlier task taught of the old path.
- **An open feature's branch**: as T57, for this folder's old path; found on 2026-12-22: 444 T43.
- **Done**: `git grep` finds the old path only in records of the past, and the link is gone (SC-001, SC-002).

### {T} Approach (checklist part A)

1. **The goal, in the world.** Nothing live names the old folder, and the root no longer shows it.
2. **The constraints.** FR-027: the link goes last. FR-003: records of the past are not rewritten.
3. **Where each comes from.** G: his words of 9:55, and of 2026-12-25, 5:41 PM. O: `git grep` for the old path.
4. **Do they describe the world here?** The sites are listed again by `git grep` when the task starts, since they change daily.
5. **The order.** After T54.
6. **The exits.** Green: `make builder-checks` and `make static` pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** A path put together from pieces: the readers' tests, run once with the link away.
8. **The budget.** One landing a task.
9. **Done, measured.** SC-001 and SC-002 for this folder.
10. **Before moving a constant.** N/A: no constant moves.
11. **Before fitting things into room.** N/A: nothing is fitted into room.
