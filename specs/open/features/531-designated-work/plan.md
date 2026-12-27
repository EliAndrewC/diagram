# Implementation Plan: the scheduler works only what the GM designates, and what comes of it

**Spec**: [spec.md](spec.md) | **Date**: 2026-12-27

## Summary

The designation is a second form of the run list, not a mechanism beside it: the same file, the same confining step, the same ranking. What
is stored is only what was named and whose follow-up each new filing is; who is in the set is worked out at each ranking, so nothing is held
and nothing has to be cleared. T01 is the mode, usable alone; T02 is the status line and the watchdog.

## Rules Check

- **The historical grounding bookends**: N/A, nothing drawn or stated of the world.
- **The GM's setting**: N/A, tooling.
- **Placed right, never repaired**: N/A, no map.

## Decisions

### D1 The designation stands in the run list's record (T01, T02; FR-001)

`Run` (`rust/guard/shared/lane/src/pool_hold/run.rs`) gains a `designated` part: the tasks and features named, when, the week's reset, and the
parents of D3. A run list that has it carries no `tasks` of its own, and `of` reads it as standing all the same. Each reader of the run list
then meets it, and says "designated" where it says "run list" now.

`make pool-run` stays as it is, for a list worked in a given order. The two never stand together: each refuses while the other stands,
naming the command that ends it. Turned down: replacing `pool-run`, which was not asked for; a file of its own, which every reader would
have to learn.

### D2 The set is worked out at each ranking, never stored (T01, T02; FR-002 to FR-006, FR-014, FR-015)

One function beside `confine` (`rust/guard/shared/queue/src/builder_queue/policy/run.rs`) gives each member with why it is in. It starts
from what was named, the open tasks of a named feature, the follow-ups of repairs and the showstoppers D3 marks; it adds what each open
member waits on and what the record of D3 says came of any member, open or done, until nothing is added. A task already met is not walked
again, so a ring of waits ends. Owed repairs are offered as today.

`confine` drops every other piece of work. The order is the policy's own with `make prioritize`'s names ahead (`prioritized`, not `order`), so
a prioritized task outside the set is dropped like any other. The ranking, the listing and T02 all ask this one function. What a task waits on
comes from the policy's own reader of waits; `prioritize.rs`'s follows more forms of a wait but stands in a crate above, so a form only it
knows is moved down, not copied.

Turned down: adding each member to a stored list as it is found, which goes stale when a wait changes or `DROP=` takes its cause away.

### D3 A filing's parent is written down as it is filed (T01; FR-003, FR-004, FR-014, FR-015)

While a designation stands, `hold_filed` (`rust/guard/shared/lane/src/pool_hold.rs`) writes the filing's parents into the record, member or
not, and holds nothing. They come from the filing tree, as today (`task_add/src/task_add/parents.rs`), or from a new variable of
`make task-add`, `OF="530 T09"`. A filing from the tree of a lane repair or a validation fix-up is marked as come of a repair, which puts it in.
`OF=` serves as well for a task a member needs.

A showstopper is marked in the record the same way, which puts it in: a filing the policy ranks `[blocking]`, by its tag or by its words
(`policy/stopped.rs`), and a task `make task-tag` gives the tag. A mark made at that moment is what tells a new one from one that stood
before; the listing finds the older ones by the ranking's own reading of the class.

Any other filing with no parent is said, as it is filed, to be outside the set, with `OF=` and `ADD=` named. A task moved to another number
keeps its place, as `turned` does for the priority.

A pause standing as well holds the filing as it does today, and its end lets it go.

### D4 The reset ends it by the clock (T01; FR-007)

The reset is written when the mode is set, from the newest live usage reading (`newest`, `lane_dispatch/src/dispatch/run/soft_cap.rs`); with
none, the runner's next sweep that finds one writes it. Once written it is never moved, since a later reading names the next week. Every
reader takes a designation past its reset as none, so it ends with no runner alive; the next sweep or `make designate` removes the record and
logs the end.

### D5 Setting it lifts no pause, and resuming does not end it (T01; FR-009)

`make pool-run` lifts a pause and `make pool-resume` ends a run list. Neither holds here: `make designate` leaves a pause standing, and
`make pool-resume` lifts the pause and keeps the designation, since the GM designates first and has the scheduler turned on after. With no
pause and `run-dispatch` at `runner`, setting it starts a runner where none lives, as `pool-run` does.

### D6 The GM's words lift a hold, a name alone does not (T01; FR-010)

`make designate` cannot tell whose choice a name is, so `WORK=` and `ADD=` take `GM="<his words>"`: with it, the hold of each task named by
itself is lifted and that is said; without it, the hold stays and the answer says how to lift it. It uses `pool-run`'s own lift. A feature's
name lifts nothing, and neither the research switch nor a category on hold is touched.

## Tasks

| task | requirements | what will be seen when it is done | after |
|---|---|---|---|
| T01 the mode | FR-001 to FR-011, FR-014, FR-015 | `make designate WORK="530 503 S2117"` stands, `make builder-next` offers members alone, bare it lists them with why | - |
| T02 the status line and the watchdog | FR-012, FR-013 | the line reads `only: 530, 503, S2117` with the members' count; empty trees wake nobody | T01 |
