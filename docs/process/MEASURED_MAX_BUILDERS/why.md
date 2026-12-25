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
  A count is judged on the tasks it lands because that is what more builders are for: waits and memory in use rise with nearly any
  added builder, so a judgment that let them vote would send back a count that lands more. A kill by the memory guard has no vote
  either: a load that makes something grow until it is killed is what shows the fault, and a lower count would hide it and leave it in
  place. The one ground for lowering the count then is other urgent work the kills would hold up, named in the change's `REASON`.
  The sampler's steps are no such judgment: they lower the count kept filled for a while and leave the recorded one alone.
  The GM is not asked for a count the measurements support, since he approved those beforehand.
- **`raised_quickly`: an idle machine costs finished work as an overloaded one does.** A count that has run before is known to fit, so
  climbing back to it a builder at a time only leaves places empty for hours, and a count set too high is quickly set back. So a
  limit reached now and then is a sign that it is set right. It binds whoever sets the count: no tool checks the size of a change or
  reports a count never reached. A count the machine has not carried is a trial, which `count_recorded` judges.
- **`filled_to_count`: the count is a target and a limit in one.** Below it a free tree is a builder's place lost, so
  `POOL_TREES_KEPT_BUSY` offers a task for it; at it, nothing more is offered, since the count is what the machine was judged to
  carry. A stepped count only ever lowers it: the recorded count is the ceiling someone chose. It is read only while the sampler that
  wrote it lives, since one killed outright would leave its low count behind for good. Which picks pass it is `POOL_TREES_KEPT_BUSY`'s
  `no_handout_passes`.
- **`stepped_by_sampler`: the load changes by the minute, the recorded count when someone looks.** Another container's compile, a
  lowered memory limit or a filled process table asks for fewer builders now and for all of them again soon after, so the
  builders give way and come back with no one stepping the count by hand. It goes down one at a time, since a reading shows what
  one builder fewer did only some minutes later. It comes back all the way at once, since one builder a gap left places empty for
  most of an hour after the cause had gone. Each step is owed to the reading that took it and given back on that reading's own
  calm, because all readings are calm at once too seldom. At the full memory limit no step is taken on memory: a builder held adds
  about 0.1 GiB on the mean, and the compiles that fill the memory are bounded by the build slots.
  A reading is let step the count only for what it tells of the builders: the host's io was mostly this container's own gate, no
  builder was slower while it was high and no step lowered it, so a step on it gave up a builder for nothing. The floor of 2 is a GUESS.
- **`refused_at_count`: a builder at work is a tree held.** Every reading that lowers the count is of a load that builders at work add
  to, and one that has its tree compiles when it will, so the handout is the one place to say no without stopping work. The pool's
  cap cannot do it: it reads the recorded count and refuses only a tree not yet made, so a free warm one would go out whatever the
  step. What passes is what other work waits on, and the runner's builders, whose start is light and whose compiles wait for a
  build slot. It has no escape because each way past it is an act: a hand-in, a step back up, or a new recorded count.
- **`idle_hold_uncounted`: the count is of builders at work, and a tree can be held with none.** Finished work may wait in its tree on
  another task. Counted, such a tree fills the count with fewer builders at work, and the last place can be refused to the very task
  the held tree waits for. The tree, its work and its build cache stay as they are.
  - The end of a run-list builder is the one the lane's runner logs. Any other builder's is recorded as it stops, and stands only while
    its transcript moves no more than 30 s past it (`MOVED_S`, a GUESS): a stop is often not the last, and a builder woken again is at
    work. A tree with a live builder in it is counted whatever the logs say.
  - A builder killed without a stop leaves no end, so its tree counts until the task is briefed again or the tree is freed.
  - A restart under review keeps its place because another builder would fill it meanwhile, and the resume would then make one more
    than the count.
- **`repair_tree_uncounted`: a repair is what the other work waits on.** Its start and the work between its compiles are light, and its
  compiles wait for a build slot as any do. Held to the count, it would wait for an ordinary builder's hand-in, and the lane with it;
  counted once started, it would keep an ordinary builder out. A repair briefed by hand is the same load as one the runner started.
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
