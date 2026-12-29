## The closing half of a task put first (2026-12-25, S1717)

- **Weighed**: a listed task's closing half at the task's place in the list, against ahead of every listed task not begun.
- **Taken**: ahead (`closing_half_ahead`), in the one ranking; two closing halves keep the list's order.
- **Rejected**: the runner starting it as the build half ends (527 T09's reason: a second order beside the ranking); ahead for an unlisted
  task too, which nobody put first.
- **Reopens**: a task put first that waits for a tree behind closing halves alone.

## One ranking a sweep, and one reading of the logs a command (2026-12-25, S1751, S1768)

- **Weighed**: a ranking for each pick of the runner's sweep, against one for the whole sweep; and each part of `make builder-next` reading
  the lane's and the pool's logs for itself, against one reading shared.
- **Taken**: the sweep's first ranking serves its later picks, made again where work moved and past 60 s (S1751); one reading a command
  (S1768), which the lane's step before the ranking shares unless it wrote to the logs (S1810, 2026-12-26; figures in
  `docs/process/audits/ranking-asks-refs-once.md`). The order is `one_ranking`'s, unchanged.
- **Measurements**: `make builder-next` took 126 s of processor before S1751. On the kept build that holds both, at a load of 22 to 28, a
  median 4.0 s wall, and `make builder-brief` by hand 4.1 s; one run of five of each passed 5 s (S1790, 2026-12-25, `time`).
- **Rejected**: a reading kept between runs: `docs/process/audits/declined-pool-idle-ranking-parts.md` declined it for the Stop.
- **Reopens**: a median `make builder-next` past 5 s on a kept build at such a load.

## A moved task's class, read by one reader (2026-12-26, S1223)

- **Weighed**: a further attempt after 461 T222 and 489 T05, not enough because a plain bug: each taught one of two readers one more form
  of a moved task's old reference. The move's words added to the `[perf]` reader's pattern, against one reader for all the class tags.
- **Taken**: one reader, `l7r_records::features::line_tags`, which passes over the reference in either form and wherever it stands among the
  tags, since a task's own file is read with its fields first. `rank_order` is unchanged.
- **Rejected**: the pattern widened alone: the next form of a line would again reach one reader and not the other.
- **Reopens**: a moved task found ranked below its class.

## A fix whose steps say "measure first" is no measurement (2026-12-26, S1339)

- **Weighed**: the kind tag settling the whole reading of a line as a measurement, or only the words `measure first` and `first measure`,
  which were looked for anywhere in it.
- **Taken**: those words alone, in the one reader, `l7r_lane_facts::builder_brief::measurement`: a line with a kind tag is not a measurement
  for holding them. `rank_order` is unchanged.
- **Rejected**: the tag settling an opening `measure` too: a measurement carries the kind of the change it leads to, so it would be ranked
  and briefed as a fix.
- **Measurements**: of 2,373 archived task lines with a kind tag, 8 hold the words, each as a first step of other work; 15 open on
  `measure`, 12 of them tagged `local`, `speed` or `mechanism` (2026-12-26, `git grep` of the box lines under `specs/`, each match read).
- **Reopens**: a measurement tagged with a kind that is briefed as a fix because only those words said what it was.

## Designated work in the ranking's own order (2026-12-27, 531 T01, `rank_order`)

- **Weighed**: the members of `make designate` handed out in the order named, as `make pool-run` does, against the ranking's.
- **Rejected**: the order named: the GM settled that priorities still set the order within the set.
- **Taken**: `rank_order` orders them, `make prioritize`'s names first; what `LAST=` named waits until no other member is left to do but a held
  one and what waits on it. Which tasks are in is `POOL_TREES_KEPT_BUSY.designated_only`'s, since this decision is of the order alone (528 T51).
- **Reopens**: a last one handed out while another member could still be done, or kept waiting by a held one.

## 2026-12-27: the policy's file is TOML and holds no class (503 T70)

- **Weighed**: his three classes written in the file as they stood, or left out, since the default ranks them so.
- **Taken**: left out: `policy_record` holds what differs from the default, a table a class. His words for each class, and for ranking
  `perf` by its benefit, are in `F503/rulings-2026-12-27.md`; the order is unchanged.
- **Reopens**: his word for another order, which names every class in the file.

## Tasks the session starts by name: held to the pick, or to a reason (2026-12-27, S2203, `departure_refused`)

- **Weighed**: each task of `make builders-start` ranked, with a `SCHED_OK` for each, or one `REASON=` for the ask.
- **Rejected**: ranked: the pick moves with each start, so the session's script read each refusal and wrote the pick it named into the
  next try, a ground no one had thought about.
- **Taken**: a further attempt after 511 T23, not enough because its escape is written for one start, and a set of twelve was answered by a
  script: one reason for the ask, kept with its tasks in the lane's log as a `run-named` move.
- **Reopens**: work the GM named critical left waiting while tasks so started ran; once (a GUESS).

## What the GM called out goes first by itself (2026-12-28, S2287, `priority_asked`, `rank_order`)

- **Weighed**: a further attempt after 511 T22, 528 T73, 501 T23, 511 T23 and S2203, not enough because each rule was too loose or not enforced: the first refused
  `no` only where the quoted words call the task a priority, nothing refused an untagged task under the second, and the third put his named
  first behind blocking work for `first` features alone; the last two guard a start against
  passing the pick, and a task never put first is no pick. This takes out the part of 491 T01's and 477 T626's order that stood a priority
  ahead of `[blocking]`. The GM, 2026-12-28 (S2287's title): what he noticed enough to call out goes to the front, but for a showstopper.
- **Taken**: `priority_asked` refuses `no` for any quoted words or named message of his of the last 7 days, and `make queue` names what stands
  behind. `rank_order` puts `[blocking]` work before the priority's names, which stood before it, under a run list too, as the GM ruled on
  2026-12-21 (501's request).
- **Rejected**: every citation of his with a date (`the GM, 2026-12-25`): it mostly names a ruling the work rests on. A place given by the
  tool without asking: it cannot tell what he put off. `[detection]` before the names too: he excepted showstoppers alone.
- **Reopens**: a task he called out found behind other work with no word of his that puts it off.

## The queue's order weighed on past filings (2026-12-28, S2456, before S2451 builds one)

- **Weighed**: the queue of 2026-12-25 to 28 replayed in the order that stands, by number, by saving over cost, and with each idea of the GM's of that morning
  taken off or added (`measurements/2026-12-28/s2456-order-weighed/results.md`). No rule changes here.
- **Taken**: for S2451 to build, five classes, each by number: blocking work and the GM's names; bugs that happened and did harm unseen; every task that
  says it saves time, whatever its size; other bugs that happened; the rest. A filing that names a cost in minutes is asked whether it saves them.
- **Rejected**: a part for the size of a saving, for age, for type, for tokens or for the task's own cost. None lowered the minutes lost by 10%, and age raised
  them. The size said at filing hardly follows what came (rank correlation 0.27).
- **Reopens**: over 40 tasks that save time standing unstarted (a GUESS), when their size begins to matter; or, 700 tasks finished under it, more than 1 in 20 of them
  waiting over 50 tasks, or serious bugs waiting over 10 at the middle.

## A bug's severity answers whether it is blocking (2026-12-28, S2665, `perf_by_benefit`)

- **Weighed**: a further attempt after 501 T23, not enough because other: its question asked a bug's filer for a place in the order, and the
  GM on 2026-12-28 wants what happened told, with no question added. `BLOCKING=` kept beside the severity, or answered by it.
- **Taken**: `perf_by_benefit` as it now reads. A showstopper is written `[blocking]`; `BLOCKING=1` and `PERF=1` are taken of any bug that gives
  them, and `stopped_bugfix_blocking` still lifts one that names a stopped lane, runner or landing (461 T228, T248).
- **Rejected**: both asked: two answers to one question, which could disagree.
- **Reopens**: a bug that stopped the lane or a runner found filed as less than a showstopper and ranked behind other work.

## A bug of the status line comes right after the showstoppers (2026-12-29, S2852, `status_line_bug_next`)

- **Weighed**: the GM, 2026-12-29: "the status line is a key part of how I interact with the system. So, bugs in that should be treated as ...
  not showstopper, but they are right below that, and always worked even when the scheduler is being run in restricted mode". A first attempt: a tag the filer gives, or the task's line read; the files, or the title too.
- **Taken**: the line read at each ranking, so a task that stands already is ranked by it too. Of the 12 `[bugfix]` tasks that named the status
  line or its files on 2026-12-29, open and closed, it takes 9, all the line's own bugs (7 by the opening clause, 2 by a file), and leaves 3 of
  other things.
- **Rejected**: every file the status line reads: the lane's log and the pool's record serve many others. The bugs already open when a
  designation is set are named by `make designate` and not taken in, as showstoppers are.
- **Reopens**: a bug of the status line found ranked behind other work, or work on another thing found ranked as one.
