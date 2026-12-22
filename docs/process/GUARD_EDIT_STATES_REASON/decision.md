# GUARD_EDIT_STATES_REASON: a guard file is edited only with its reason stated

## The decision

An edit of a guard file states its reason first: `make guard-edit FILE= WHY=` (a permit for an hour, recorded) or the `GUARD_EDIT_OK` marker with a reason, the root Makefile taking only the permit; a Read of a guard file says so before an edit is written.

## Its guards

| rule | mechanism |
|---|---|
| guard files are not edited casually | [`rust/guard/command_rules/src/guards/guard_file_hooks.rs`](../../../rust/guard/command_rules/src/guards/guard_file_hooks.rs) - and it says so when you OPEN one: a Read of a guard file carries the marker line, because 28 of its 29 recorded refusals were the same edit again with the marker added. The marker is judged only on a GUARD file. The reason can instead be given first with `make guard-edit FILE=<file> WHY="<reason>"` (a permit for an hour, recorded as `guard-permit` with its reason; feature 170 amendment 1), and the ROOT MAKEFILE takes only that: an edit adding `GUARD_EDIT_OK` to it is refused (`makefile-marker`), because a marker is a comment that outlives its edit - the file had grown to 2,452 lines of them. `tests/tooling/test_makefile_recipe_comments.py` holds it at zero |
