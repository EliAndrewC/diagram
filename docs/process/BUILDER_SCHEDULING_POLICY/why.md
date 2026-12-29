Who gets a free builder was the session's to remember, and one evening it gave a feature's disk work builders that another
feature's ready tasks could have used. The GM asked for his priorities - a feature given every builder it can use, one held to
a floor, performance and process bugfixes first whatever their feature - to be enforced by the tools, so the session need not
remember them. So the order is written down, every handout reads it, and a departure from it says why.

- **`policy_record`: the order is the GM's, so only his words write it.** Each line carries them after `note=`, dated, and a change he
  directs changes the file, never an escape. The class lines are rules and stay in git. A feature's form is status that changes often, and
  each change was a commit to promote, so the forms leave it. A file with no class line keeps measurement, perf then bugfix, so his
  standing performance-first rule is never dropped by an omission; `class none` alone ranks no class. A malformed class file ranks as the
  default and every reader says its errors, so a broken record never hands out by an order nobody wrote. A form's line that does not read
  is said and left out alone, so one bad line does not put every feature back to `share`. The record sets the order alone: whether a task
  is open, waits or overlaps a held tree is `POOL_TREES_KEPT_BUSY.ready_entry`'s.
- **`one_ranking`: two orders cannot disagree where there is one.** It covers the handout paths named; which pick a path
  serves where the handout refuses the first (the builder count, the memory line) is the handout's own, not the ranking's.
- **`category_held`: a hold a task holds only the tasks there are.** Map work was held by some 60 of them, and a map task filed the next
  day by none. So the category is judged as a task is picked, and nothing is written for a task.
- **`closing_half_ahead`: what is begun is finished first.** A task put first keeps only its place in the list, and the names put first after
  it stood before its closing half: one, first at 2:57 PM on 2026-12-25, was 13th at 4:50 PM, its closing half not started.
- **`rank_order`: what blocks everything outranks what waits on it.** An owed repair or fix-up is its batch's critical path: a fix-up the
  lane owed was refused as departing from a performance pick and passed only by an escape, so it ranks above every class, `[blocking]`
  too, keeping its own class beside. `[detection]` - a task closing a gap the session found by hand - ranks first after an owed repair,
  above `[blocking]`, since the GM put such a task at the front at once; no record line names or moves it. `[blocking]` - a defect that
  breaks the lane, a runner, a guard's named escape or the tools every session runs - ranks above the classes, since such a defect filed
  as an ordinary bugfix waited in the queue until the GM asked; the record cannot name or move it. A class outranks every feature form,
  since the GM put his classes first whatever their feature. A floor not yet met ranks before `all`, since an `all` feature would
  otherwise starve it, which his floor of one builder rules out; the record is silent where both stand, and the guarantee is the stronger
  word. Tasks rank by number within that; `make prioritize` or the run list puts one
  first. A build half's closing half is offered from the pool's log, whose `done` line says that its build half is in. A feature `first`
  ranks its every task after the showstoppers and above the classes, measurement too, since the GM put what he named first right after the
  fixes that block everything, ahead of everything else. Its own tasks rank by benefit, as class perf's do. A measurement ranks right
  after that form, ahead of every other class, since the GM put measurement ahead of other bugfix, tooling and process work: a measurement
  is how the work that does the most good is found, and one that compiles nothing runs in a light tree, beside the Rust builders' work
  rather than for their trees. A measurement is a box tagged `[measurement]` or `[measure]`, a line the brief reads as one, or a queue
  entry briefed KIND=measurement. Its place is fixed, so its line must be the file's first class line: anywhere else it is refused as
  malformed, the file read as the default and the error said. The default ranks it too, as it ranks perf and bugfix. Under a `make
  pool-run` list an owed repair still comes first, on the list or off it; after it the order is the list's
  (`POOL_TREES_KEPT_BUSY.run_list`), the set the GM chose being worked as he chose it. Where names were put first on the list, its
  `[blocking]` tasks go before them, as with no list. `make designate`'s
  work keeps this order, since he settled that priorities order it. A `make prioritize` priority puts its task
  after an owed repair, `[blocking]` work and the bugs of the status line, ahead of `[detection]` too, and leaves the rest in this order: what the GM called out goes
  first unless something has stopped all work. Blocking work passes `[detection]` while such a priority stands, and only then.
- **`perf_by_benefit`: performance work is ranked by what it saves.** A level class lets a sub-minute saving take a builder
  a stall-costing task needs. A task's line carries
  its estimate and its source (`make task-add BENEFIT=` asks one of a performance filing, refusing it with none; for a benefit not known, `BENEFIT_OK="<why
  unknown>"` files it `[benefit: unknown, GUESS]`, ranked as unestimated). Under `PERF_OVER_BUGFIX_MIN`, 5
  min/day (a GUESS no count sized), a performance task ranks just after class bugfix: below the line a bugfix that stops work outranks a small
  saving.
- **`stopped_bugfix_blocking`: a bugfix that stops the lane is blocking whether or not it was filed so.** A bugfix that
  refused every landing was filed with no `[blocking]` tag, and its brief was refused as a departure. The line is read for a
  stop word within 3 words (`NEAR_WORDS`) of `lane`, `runner` or `landing` or a batch's name; the lists and the window are
  GUESSes set on one day's 135 bugfix lines (`docs/process/audits/bugfix-stop-reading.md`). A stop said in other words is not
  lifted: file it `make task-add BLOCKING=1`, or tag it `make task-tag`.
- **`status_line_bug_next`: a fault in the line the GM steers by misleads each decision he takes from it.** It stops no one, so it is no
  showstopper; at the severity its cost alone gives it, it waited behind other work, and unworked while only designated work was. The line is
  read and no tag is asked, as with `stopped_bugfix_blocking`. What the status line shares with other readers is left to the title: most
  bugs of the lane's log never reach it. A bug that only its details tie to the status line is missed: name the line first in its title.
- **`departure_refused`: a departure is the GM's order broken, so it is refused unless it says why.** Its escape is for a pick that cannot
  be worked yet for a reason the tool cannot see - it waits on another task's landing, a tree its files hold, the GM's word - and the
  ground is logged on the brief's line of the pool's log. The text names the start, the pick and the reason, and serves one brief by hand,
  because a standing text once passed every later start. The reason holds to `GUARD_ESCAPE_STATES_REASON`'s floor. The runner's own brief
  is not asked: the walk that made it seconds before is this test (`history.md`, 2026-12-25). Each kind of tree has its own pick because a light tree cannot take
  Rust work: held to one pick, it stood idle while the Rust trees were full. A re-brief of tasks a tree already holds spends no free
  builder. A close-out's fix round, briefed by the close-out with `make builder-brief CLOSE_OUT=<the procedure task>` (one `KIND=fix` task
  whose line names a round of that task), is no departure either: the close-out waits on its builder inside one turn, so a round queued
  behind the pick is a round never run. A pick that waits is quieted by its `waits-on` or a hold, so it is not escaped
  brief after brief. `make task-start` is held to the class pick alone (performance work or a process bugfix), not the features' forms: a
  start is no handout, its builder already briefed past the forms' test, so the one rule a start ever held, performance first, stays the
  class's. A start of the task its own pool tree is held for is not ranked again: its brief ranked it, and the pick may have moved since.
  The pick is `make builder-next`'s one offer: a run-list pick the lane's runner takes is not one, and a pick the brief refuses as built
  is passed over, because the brief and builder-next once named different picks over one state.
- **`wait_never_passed`: `SCHED_OK` sets aside the policy's pick, never a wait.** The brief once asked the departure alone, so a task
  whose own line said what it waited on could be briefed, its work then built on a base that lacked what it was to build on. It has no
  escape because the line is the record: a wait that no longer holds is reworded out of it, and every reader then sees the same. A task
  briefed together with the one it waits on does not wait. Only the clause is read, after the line's tags or at its end: in mid-line it is
  how a line quotes one. The other holds the ranking knows, a GM question or an `after`, meet `departure_refused` instead. The clause has
  no form for another feature's task: written as one it is refused at filing and read as no wait, and such a wait goes in
  its file's `waits-on` or in `make pool-hold ON=`, so the ranking holds it. No source gives the reason for that boundary. A repair the lane owes is briefed
  for its entry, not its task's line, so it is not asked.
- **`pass_kept`: a pass good for one turn is asked again at every turn**, so a pass stands while its pick's state reads the same. No Stop
  records a pass now, the turn-end demand being retired (`POOL_TREES_KEPT_BUSY.idle_pick`); a pass already kept stands to its end. It is
  kept in its own file, never with the GM's holds, where a pass would read as a hold. A pass ends when its pick changes or at `make
  pool-hold CLEAR=1`, and lapses after 4 hours (`LAPSE_SECS`, a GUESS longer than a builder's usual task), and `make builder-next` lists
  those over an hour (`STALE_SECS`, a GUESS), since a pass can outlive its reason. A pass naming an owed repair ends when that repair
  holds a tree; one naming a held tree, when that tree frees. A pass file that does not parse keeps nothing: failing open costs one wake
  naming the pick.
- **`ruled_priority_given_unasked`: a ruling on a kind of work is a ruling on each task of that kind.** The ranking reads tags, not prose,
  so a saving stated in prose alone gives a task no rank. The GM should not have to rank each task himself. The rule reaches what a ruling
  already covers and stops there: the record's own lines stay his (`policy_record`). The tools hold part of it. `make task-add` asks a
  speed filing its benefit and whether it blocks, and a fix its class (`perf_by_benefit`); a `structural` filing that saves time is asked
  neither, nothing looks again at a standing task whose worth is learned later, and nothing refuses a task left untagged. A standing task
  that earns `[perf]` has no command that writes the tag yet, a gap that is filed; until then `make prioritize` puts it first.
- **`first_at_every_wait`: a place in the ranking hands out the next free builder and nothing else.** A task first in it still waited for
  its filing's promotion and for a compile place. Only the head of the list goes first, since a class that everyone is in puts nobody first.
  Its builds yield to critical ones, which promotion and the landing gate wait on, and to short ones, of one crate, as every long build does
  (`COMPILER_PLACES_SHARED.awaited_is_critical`, `COMPILER_PLACES_SHARED.short_builds_apart`). A hand-in that ticks a task takes it off the
  list, so finished names do not fill the places.
- **`priority_asked`: a filing can carry the GM's priority without quoting or naming him**, so no reading of its title would catch it, and
  the filer must say. A tool can test only his words quoted in the title, which is where the check on `no` stops.
  What he noticed enough to call out goes to the front whether or not he calls it a priority, so any fresh words of his in the title are
  enough; an old word is mostly a ruling cited, hence the bound in days. A program's filing is asked nothing and work filed before the rule
  was not either, so `make queue` names what still stands behind.
- **`follow_by_kind`: a kind of change that leaves more work behind follows further.** The GM asked that each category of task
  carry its own defaults for how many follow-ups join a run and how deep. Each kind's depth and cap is a GUESS read off its
  expected follow-ups a landed change (`BUILDER_PRE_REVIEW.follow_ups_by_kind`): `structural` 3 levels and 12 joined,
  `mechanism` 2 and 8, `local` 1 and 2, `speed` 1 and 4 (its trend is the next cost found, which a deeper run would chase
  without end), `docs` 1 and 2. The cap counts the follow-ups under the kind of the task that shook them out. A follow-up takes its
  parent's remaining depth less one, and joins only while that is above zero, whatever its own kind. A task with no
  kind, or a tag that does not read, takes `run-follow-depth` 2 and `run-follow-cap` 10, the GM's defaults, GUESSes. Past a
  cap the next follow-up is held as any filing and the run goes on with its list as it was, never stopped: the GM's cap
  limits which follow-ups are worked, never the list he named. One list, set by `make pool-run`, which the session's handouts
  and the lane's runner both read. The run list itself is `POOL_TREES_KEPT_BUSY.run_list`'s.
