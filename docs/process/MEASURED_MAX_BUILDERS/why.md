One builder more means more tasks landed only while the machine and whoever hands out the work can carry it; past that, memory runs
out, builds wait on each other and each task takes longer. No one figure is right for long, so the decision is that the count is
measured and recorded, and the figure itself is a setting.

- **`count_recorded`: one record, because separate copies disagreed.** The count once stood in two environment variables, and a
  running session cannot change its hooks' environment, so a count kept there cannot be moved for every reader at once. A variable
  also reaches every program its shell starts, so it can stand over the recorded count unseen. So nothing but the record is read, from any
  tree of the repository, and a change holds at once with no restart.
  The setting takes a whole number, 1 or more; `make builders-set` with no `N=` is refused, naming the form.
  Where no count is recorded, or the record does not read, the default of 4 stands: a GUESS from resources alone, memory having
  peaked at 59% of 10 GiB at four trees against 31% at three. Nothing yet shows that four finishes work faster than three or five.
- **`filled_to_count`: the count is a target and a limit in one.** Below it a free tree is a builder's place lost, so
  `POOL_TREES_KEPT_BUSY` offers a task for it; at it, nothing more is offered, since the count is what the machine was judged to
  carry. The sampler may step the count down for some minutes while the machine is loaded, and readers then fill only to the
  stepped figure, so builders give way to another container's load with no one stepping the count by hand. A step only
  ever lowers: the recorded count is the ceiling someone chose. It is read only while the sampler that wrote it lives, since one
  killed outright would leave its low count behind for good. Which trees are outside the count, and which picks pass it, is
  `POOL_TREES_KEPT_BUSY`'s `idle_pick` and `no_handout_passes`.
- **`cap_follows_count`: the cap must not move with a step.** A step down is one builder fewer for a while, not one tree fewer. A
  tree dropped at a step would come back with a cold build cache, 14 to 30 minutes of compiling (observed on a repair's
  tree dropped four times on 2026-12-21), for a step that may last ten (the sampler's `PIDS_UP_S`; three process-slot steps on
  2026-12-20 were given back after 10 to 10.5 minutes).
  So the cap reads the recorded count, and its own default is held equal to the count's by a test. What is added to the count for
  spare trees, and what happens to a tree past the cap, is `BUILDER_TREES_FROM_POOL`'s `shed_past_count`.
- **`light_counted_apart`: the load that limits the builder count is compiling.** A light builder changes documents, comments and
  records, and nothing compiles in its tree, so a place taken from the builder count for it would be a place lost to code for no
  memory saved. A measurement is light whatever its kind tag, since that tag names the kind of its follow-up's change and the
  measurement itself runs built tools on records; one that needs a build is turned back to a Rust builder. A bundle is
  light only where each of its tasks is, since one Rust task in it needs a compile. Why the other two
  are told by their tags alone, never by the rest of the line, is unexplained. For the same reason the sampler's step
  leaves the light count alone. It has a limit of its own because nothing else bounds the set.
  Three handouts take a light tree past it, as they pass the builder count, so that none waits longer for having a
  light tree: an owed repair, the critical path of its batch; a task that builds its feature's open tooling fix, which the feature's
  other hand-ins wait on; and a close-out's fix round, since each round whose brief was refused cost the main session a resume.
  The default of 2 is a GUESS: more than one was wanted, and two is the least that is.
