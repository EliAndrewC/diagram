Compiles share one machine-wide pool of compiler places, and the builds most work waits on go first

A place is one compiler running at once (a `token` in the code). A build starts on one, its first, and grows by others while they are free.

- `one_pool`: the bound is on compilers at once over the whole machine, never on a build: no cargo has a fixed `-j`. The count is the
  setting `compiler-places`, 8 where none is set (a GUESS). To change it: `make tiers SET=compiler-places=<n> REASON="<why>"`; builds
  that start afterwards read it.
- `every_cargo_joins`: every real cargo that compiles joins the pool, whatever target or slot directory it names, tool builds and
  measurements too. Outside it: a test's stand-in cargo, and a build told that it has nothing to compile, which runs at `-j 1`.
- `slots_hold_nothing_back`: a build waits for its first place alone, with no ceiling. The build slots, the older bound on cargo calls,
  stand at 16, past every first place; the policy word `places` brings back four and stops the lending.
- `awaited_is_critical`: critical are the checks of promotion and of the landing gate, develop's tool refresh, a repair that promotion or
  validation waits for, main's conflict while validation stands for it, and a batch's fix-up. No other builder's build is.
- `critical_first`: places 0 and 1 are the critical builds' own. While one waits for its first, the next place freed is its; while one is
  short of a further place, no other build grows.
- `idle_critical_place_lent`: no ordinary build grows by those two. The long build first in line may start on place 1 once it has stood
  idle 10 s (a GUESS) with place 0 free, and gives it back for a common one.
- `short_builds_apart`: a build told beforehand to compile one crate alone has a lane two wide and places 2 and 3 for its first, and goes
  before a long build. Others may grow by those two while no short or critical build waits.
- `extra_short_place`: one place past the count, a short build's first alone, where every other is held; left empty near the memory
  guard's line, at a count set by hand or lowered, and at the policy words `eight` and `places`.
- `gate_build_first`: a builder's `l7r-gate` build goes before long builds for its first place and before every growth but a critical
  build's. On trial.
- `longest_waiter_first`: among builds that may start on the same places, the longest waiter goes first.
- `one_wait_a_run`: a run keeps its place from one build it owes to the next, before any test; it gives it up where a critical build waits.
- `builds_joined_by_family`: the test builds and compiles a run owes are made by one cargo call a family - the gate's crates, or the
  guard's - and so is each pass of a lint fix; each crate is then judged and named by its own check. Up to 8 crates (a GUESS), each told to
  compile alone, are built in turn in the short lane instead, but not in a critical run or a lint fix. A fresh run joins nothing.
- `no_place_held_idle`: a build keeps a place only with its target directory's turn; where another holds that directory it gives the
  place back and waits with none.
- `abandoned_place_taken_back`: a waiter ends a process that holds a place with its working directory deleted and no compiler under it, at
  two looks a minute apart. A holder with a live directory is never touched.
- `limit_lowers_places`: under a lowered memory limit the slots and places fall at the next take: 2 and 8 at 10 GiB, 1 and 4 at 8. A build
  under way keeps what it has. The session tells the GM and does nothing else.
- `builders_yield_cpu`: a run in a builder's tree lowers its CPU priority (`L7R_BUILDER_NICE`, 10, a GUESS); a critical one keeps its own.
- `coordinator_waits_ahead`: a tool build in the coordinator's tree that waits for a counted slot has the next one freed.

**Back-outs**, no escape: a word in a file under `~/.cache/l7r-build-slots/`: `policy` (`places`, `eight`, `one`, `all`), `lend-idle`
(`off`), `gate-first` (`off`).

Owners: a prioritized task's build, `BUILDER_SCHEDULING_POLICY.first_at_every_wait`'s; the builder count, `MEASURED_MAX_BUILDERS`'s.
