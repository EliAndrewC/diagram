# Implementation Plan: the scheduler works only what the GM designates, and what comes of it

**Spec**: [spec.md](spec.md) | **Date**: 2026-12-27

## Summary

The designation is a second form of the run list, not a mechanism beside it: the same reader, the same confining step, the same ranking. What
is stored is only what was named and whose follow-up each new filing is; who is in the set is worked out at each ranking, so nothing is held
and nothing has to be cleared. T01 is the mode, usable alone; T02 is the status line and the watchdog.

## Rules Check

- **The historical grounding bookends**: N/A, nothing drawn or stated of the world.
- **The GM's setting**: N/A, tooling.
- **Placed right, never repaired**: N/A, no map.

## Decisions

### D1 The designation is a run list with a record of its own (T01, T02; FR-001, FR-007)

`Run` (`rust/guard/shared/lane/src/pool_hold/run.rs`) gains a `designated` part: the tasks and features named, when, the week's reset, and the
marks of D3. `run::read` fills it, so each reader of the run list meets it, with `tasks` empty, and says "designated" where it says "run list"
now.

The part is kept in a file of its own in the git common directory, `pool-designated.json`, beside `pool-hold.json` and not in it. A tree built
before T01 writes `pool-hold.json` whole and drops what it does not know, so one hold from such a tree would end the mode. A category's hold
has a file of its own for the same reason (S1565, `pool_hold/category.rs`). The file is written under a lock, and `write_run` never writes a
designation into the old one. What such a tree files is not marked as a follow-up, since its build does not know the mode: `ADD=` takes it in,
until the last of those trees has handed in.

`make pool-run` stays as it is, for a list worked in a given order. The two never stand together: each refuses while the other stands,
naming the command that ends it. Where an older tree sets a list all the same, the designation rules and `make designate` names the list.
Turned down: replacing `pool-run`, which was not asked for.

### D2 The set is worked out at each ranking, never stored (T01, T02; FR-002 to FR-006, FR-014, FR-015)

One function beside `confine` (`rust/guard/shared/queue/src/builder_queue/policy/run.rs`) gives each member with why it is in. It starts
from what was named, the open tasks of a named feature, the follow-ups of repairs and the showstoppers D3 marks; it adds what each open
member waits on and what the record of D3 says came of any member, open or done, until nothing is added. A task already met is not walked
again, so a ring of waits ends. Owed repairs are offered as today.

`confine` drops every other piece of work. The order is the policy's own with `make prioritize`'s names ahead (`prioritized`, not `order`), so
a prioritized task outside the set is dropped like any other. The ranking, the listing and T02 all ask this one function. What a task waits on
comes from the policy's own reader of waits; `prioritize.rs`'s follows more forms of a wait but stands in a crate above, so a form only it
knows is moved down, not copied.

The research places are filled by a second ranking, `look` (`rust/gate/crates/lane_dispatch/src/research.rs`), which reads no run list. It asks
the same function: under a designation it keeps the tasks that are members, and the pages trees whose task is one; a tree whose task cannot be
told is left out. The runner's hand-out and the watchdog's `research_idle` both read `look`, so both follow.

Turned down: adding each member to a stored list as it is found, which goes stale when a wait changes or `DROP=` takes its cause away.

### D3 A filing's parent is written down as it is filed (T01; FR-003, FR-004, FR-014, FR-015)

While a designation stands, `hold_filed` (`rust/guard/shared/lane/src/pool_hold.rs`) writes the filing's parents into the record, member or
not, and holds nothing. They come from the filing tree, as today (`task_add/src/task_add/parents.rs`), or from a new variable of
`make task-add`, `OF="530 T09"`. A filing from the tree of a lane repair or a validation fix-up is marked as come of a repair, which puts it in.
`OF=` serves as well for a task a member needs.

A showstopper is marked in the record the same way, which puts it in: a filing the policy ranks `[blocking]`, by its tag or by its words
(`policy/stopped.rs`), and a task `make task-tag` gives the tag. A mark made at that moment is what tells a new one from one that stood
before; the listing finds the older ones by the ranking's own reading of the class.

A `[detection]` filing, which joins a run list at once today (`pool_hold/detection.rs`), joins nothing under a designation: it is in where one
of the marks above puts it in, and passed over otherwise.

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
pause and `run-dispatch` at `runner`, setting it starts a runner where none lives, as `pool-run` does; at `session`, where the scheduler is
off, no runner starts a builder for it.

### D6 The GM's words lift a hold, a name alone does not (T01; FR-010)

`make designate` cannot tell whose choice a name is, so `WORK=`, `ADD=` and `LAST=` take `GM="<his words>"`: with it, the hold of each task named by
itself is lifted and that is said; without it, the hold stays and the answer says how to lift it. It uses `pool-run`'s own lift. A feature's
name lifts nothing, and neither the research switch nor a category on hold is touched.

### D7 The last ones wait for the rest (T01; FR-016)

The record keeps the names given by `LAST=` apart. D2's function walks from the others first, with the repairs and showstoppers, then from
these; what the second walk alone finds is marked last. `confine` drops a last one while any other member is open, whether it can start, is
at work or waits on one that will be done, since the usage is to go to those first. A held one, and one that waits on it directly or through
others, hold nothing back, since a hold may stand for days; `policy/queued.rs` knows such a chain already.

### D8 A tree left by work outside the set holds back no member (T01; FR-001)

`unclash` (`policy/held.rs`) passes over a task that overlaps a held tree's crates, a builder in it or not. A builder outside the set that
stopped short keeps its tree and is not started again, so a member that touches the same crate would wait until the reset with nobody told.
Under a designation a held tree with no builder in it whose tasks are all outside the set is left out of that check. Its work stays in its
tree, and meets the member's as any two hand-ins do, when it is started again. Where a builder is at work in it, the member waits as today.

### D9 Each brief says whether it was for a member (T01; SC-001)

The record goes at the reset, and the set with it, so a later look could not tell who was in. While the mode stands each `brief` line of
`/diagram/.git/builder-pool.log` carries `designated`: why the task is in, or `outside`.

## Tasks

| task | requirements | what will be seen when it is done | after |
|---|---|---|---|
| T01 the mode | FR-001 to FR-011, FR-014 to FR-016 | `make designate WORK="530 503 S2117"` stands, `make builder-next` offers members alone, bare it lists them with why | - |
| T02 the status line and the watchdog | FR-012, FR-013 | the line reads `21 designated queued`, the members' count, and names none; empty trees wake nobody | T01 |
