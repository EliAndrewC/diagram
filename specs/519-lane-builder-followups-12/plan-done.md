# 519-lane-builder-followups-12 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-23 -->
### T07 (the push checks build the record in the hand-in's own process and hold none of 511 T93's places)

- **Approach**: the push row `record` (`rust/gate/crates/cohort/src/push.rs`) calls the record's build in process, so no `record` command runs and nothing
  takes one of the record's places. Three changes, one of them the fix and two what it needs:
  1. `run_row` asks for a place before every row it runs in process and holds it to the row's end. It asks by the row's command form
     (`record check record`), so `HEAVY` in `rust/gate/crates/record/src/record/places.rs` still decides alone what is heavy: the glossary's row and the make
     page's ask and get none. The caller hands the function in (`held_in_push`), since `cohort` builds on no `record` crate and the crates of the landing build on `cohort`.
  2. The longest wait: a landing's call, told no `L7R_DELTA_BASE`, ends its wait at 15 minutes (900 s, a GUESS, `PUSH_MOST`) and runs with no place, saying so;
     a hand-in's, told its base, waits with no end. It is the rule and the figure of `scripts/gates/entry-gate.sh`. A wait the call names itself stands.
  3. `scripts/gates/l7r-gate.sh` names the places' directory for `push-checks` too; without it no place is held.
- **The cause**: a place is taken where a command is dispatched, and this build is reached by a function call. The other callers of the check
  (`git grep` for `memo::cli`, `memo::preset`, `site::check` and `record_owed::`, observed 2026-12-23, method: every caller outside the tests read) are the `record` command itself,
  which holds one, and the glossary's row, which is light. The push's rows run as commands (`record downloads`, `money-candidates`) take their own turn, or need none. So
  the class is every in-process row, and the fix stands at the one place all of them pass.
- **No wait on itself**: the rows start at once, and one alone is heavy; no caller of `push-checks` holds a place while it asks.
- **Left as it is**: a push whose record pass is kept still takes a place before it is replayed, as `record check record` does since 511 T93; and the wait's
  notice goes to stderr, where a hand-in's or landing's first pass drops a passing row's words. The notice never enters the row's own lines, so it cannot push out
  the line that names a refusal's file.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the hold | `push/tests.rs`: an in-process row's check finds the place held, by its command form, and free after; a row run as a command asks for none | n/a | none | n/a |
| the wait's end | `places/tests.rs`: 900 with no base, none with one, a named wait kept | n/a | none | n/a |

### T07 Approach (checklist part A)

1. **The goal, in the world.** Hand-ins and landings run side by side, and no process is killed for the memory their record builds hold.
2. **The constraints.** 511 T04's places as they are, their count and waits; a landing never waits without end, since it holds the lane.
3. **Where each comes from.** G: the task line (a place around that row, a landing's wait ended at the 15 minutes (GUESS) of 511 T93). O: its peaks, 427 MB for the check alone and 339 to 392 MB
   for hand-ins, measured 2026-12-23 (`/usr/bin/time`; the memory sampler's log).
4. **Do they describe the world here?** Yes: this machine's own runs over the whole record.
5. **The order.** After 511 T93 (31a5fcf49c), whose list it reads.
6. **The exits.** Green: the row's build holds a place in a hand-in and a landing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One hand-in.
9. **Done, measured.** The tests above, and one real `push-checks` run seen to hold a place; the container's memory after the change is not measured.
10. **Before moving a constant.** `PUSH_MOST` is new, a GUESS, in `docs/process/audits/record-places.md`.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Hand-ins at once each hold the peak of item 3 past the places' count, on a container where memguard has killed processes at its cap.

**Found and left?** none

**Performance work?** no - it bounds memory; no time is claimed.

**Decided by a measurement?** no - the task line names the row and the wait; the figures only show its size.

