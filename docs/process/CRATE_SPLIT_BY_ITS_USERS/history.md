## By the module graph, not in halves (2026-12-18, 494 T16, 494 T40)

- **Weighed**: the shared crate, 103k lines, cut in two by lines; cut in four or five along its module graph; and a crate left over the
  pieces so that no dependent's imports move.
- **Rejected**: two halves, the base against the rest: by the fit 0.15 GB less at the peak than the crate whole, and no rebuild saved
  (this and the next bullet: `docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-18/494-t16-shared-guard-split/results.md`). The task's line had projected
  halves by lines, at 0.85 GB.
- **Rejected**: four pieces: the largest peak 0.13 GB higher than with five, for one type fewer moved.
- **Rejected**: a crate over the pieces: it keeps the imports and loses the rebuild gain.
- **Taken**: five crates, `pieces_named`, and the peak as the ground of a cut made for memory, in `saving_outweighs_cut`.
- **Reopens**: a crate whose compile peak is what limits how many compiles run at once.

## One program for each area of the gate (2026-12-20, 499 T31, 499 T37, 499 T38)

- **Weighed**: one `l7r-gate`; a program an area with the task and hand-in verbs still calling into the lane; or the same with those
  calls cut out first.
- **Rejected**: one program: any gate edit rebuilt it whole.
- **Rejected**: the lane calls left in: 1,135 to 2,134 s saved of the day's 10,380 s
  (`docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-20/499-t31-gate-split/results.md`).
- **Taken**: `program_per_area`, the lane calls cut out first. The GM approved it on the measurement
  (`specs/499-lane-builder-followups-7/request.md`, 2026-12-20).
- **Reopens**: builds of the areas' programs that together take longer than the one program's did.

## Cuts ranked by a replay, toward a line count (2026-12-20 to 2026-12-22, 499 T91, 501 T90)

- **Weighed**: which of the crates over 20,000 lines (499 T91) and over 25,000 lines (501 T90) to cut, in what order, and whether to cut
  each at all.
- **Rejected**: cutting every crate on the list: `l7r_gate_rustc`, at 35.7k lines, is one knot, and moving three names out of it saved
  more than a split would (`docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-22/501-t90-four-crate-splits/results.md`).
- **Taken**: the replay before each cut, in `saving_outweighs_cut`. Lines chose which crates were looked at: 20,000 for 499 T91, 25,000
  for 501 T90, the map engine's left out at the GM's word (501's request.md, 2026-12-22). Answers RN-202 with `saving_outweighs_cut`.
  Answers RN-207 with `saving_outweighs_cut`. Answers RN-233 with `saving_outweighs_cut`. Answers RN-251 with `saving_outweighs_cut`.
- **Reopens**: closed by the next entry, which took the line count out.

## By who uses which item (2026-12-23, 519 T23, 519 T34, 519 T35, 519 T36)

- **Weighed**: going on by line counts, stopping, or asking of each crate who uses which part. The GM put the question
  (`specs/519-lane-builder-followups-12/request.md`, 2026-12-23, RN-251).
- **Rejected**: the line count: the 10,000 to 20,000 lines aimed at were a GUESS, a figure from memory. A search found no standard crate
  size, only advice on the shape of the dependencies (494 T16's line).
- **Rejected**: every module of the three shared crates a crate: 5.0% of the lines saved, against 5.9% by three smaller changes
  (`docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-23/519-t23-shared-crate-cuts/results.md`).
- **Rejected**: the idle handout out of `l7r_queue`: 0.22% of the modeled seconds saved and 197 crate builds added
  (`measurements/2026-12-24/519-t35-two-crate-cuts/results.md`), where the reading in the task's line had modeled 70 more builds.
- **Taken**: `users_not_lines`, and the replay run on the moved tree too, in `saving_outweighs_cut`. Answers RN-202 with `users_not_lines`.
  Answers RN-207 with `users_not_lines`. Answers RN-233 with `users_not_lines`. Answers RN-251 with `users_not_lines`.
- **Reopens**: a replay of the commits to `rust/` of the last 500 landed tasks (a GUESS) in which a declined cut saves more than 0.45% of
  the modeled seconds, a GUESS set at the least cut that was built.

## An ident of its own (2026-12-25, 528 T15)

- **Weighed**: `GUARD_CRATE_NOT_DEPENDED_ON`, an ident for the crates and another for the gate's programs, or one ident.
- **Rejected**: `GUARD_CRATE_NOT_DEPENDED_ON`: it bars one dependency outright, by a check, and stands whatever is cut elsewhere.
- **Rejected**: two idents: the gate's programs are parted by the same rule for the same reason, with whole programs as the users.
- **Taken**: this ident, each rule as its sources and the code have it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T05-23-45Z/` - over 949 commits the declined handout cut would save 0.16% of the modeled seconds
    and add 275 crate builds, so it stays declined; 34 crates stand above `l7r_gate_comments`, where 64 stand above the crate it left.
- **Reopens**: a cut made or declined on a ground this card does not name.

## What a replay reads and what follows a cut (2026-12-25, S65)

- **Weighed**: the time since a set date, or a run of landed tasks, as the window in which a declined cut is priced again; and whether
  the card says what becomes of a built cut whose saving does not show.
- **Rejected**: the set date: its window grows with every run, so two runs are not alike.
- **Taken**: the last 500 landed tasks, a GUESS beside the 773 commits the last cut was priced on. A built cut whose saving does not show
  is dropped, in `saving_outweighs_cut`, as 519 T35's line had it.
- **Reopens**: two replays over that window that put the same cut on opposite sides of the threshold.

## The crates builders compile again most (2026-12-25, S157, S164)

- **Weighed**: for each of the eight shared crates most often compiled again, the best cut by its users, replayed over the builders' own
  builds as well as over the commits. The replay by commits charges everything above an edit; a builder compiles only what its own
  crates need.
- **Taken**: `l7r_base` in three, filed as S164: 1.74% of 6,859 build minutes, and 0.57% of the modeled seconds by commits.
  Built 2026-12-25 as `l7r_text`, `l7r_os` and what is left of `l7r_base`, and replayed on the moved tree: 2.07%, so it stays.
- **Rejected**: a cut of any of the other seven: 0.1% of those minutes at most. A builder mostly compiles them again after taking a
  newer develop, which has often moved several of them at once.
- **Measurements**: `measurements/2026-12-25/standalone-s157-eight-crates/results.md`, and
  `measurements/2026-12-25/standalone-s164-base-in-three/results.md` on the moved tree.
- **Reopens**: a later week in which a cut of one of the seven spares more than
  0.45% of the build minutes.

## What a cut costs once is asked beside the replay (2026-12-27, 530 T16)

- **Weighed**: a further attempt after 494 T97, 501 T89, 501 T90 and 519 T23, not enough because a question was missing: the replay sets
  the compiling saved against the lines moved and the crate added, and nobody was asked of the tests moved off the code they cover, the
  manifests and the dead builds (RN-233). The sweep takes the dead builds since 494 T97 and 501 T89 (`DISK_SWEPT_BY_AGE.dead_builds`), but
  only those a `Cargo.lock` or `Cargo.toml` proves dead, and each of the two mended a kind that a split had already left behind. A
  question list of its own for a split, as the GM thought likely, or a line in the one for a move.
- **Taken**: the line, in question 6 of `docs/process/question-lists/moves.md`, with how often the crate changes; of dead builds it asks
  for a kind the sweep would not know. `saving_outweighs_cut` stands as it was.
- **Rejected**: a list of its own: a split of code is a move, and question 6 asked most of it already.
- **Reopens**: a cut whose cost outside the replay is found only after it is built.

## A crate's tests are a user of it too (2026-12-27, S2237)

- **Weighed**: a further attempt after 501 T90 and S1594, not enough because the first looked only at crates over 25,000 lines, and priced a cut
  by a crate's modules and not by which of its tests use what, and the second mended the cost of one crate by its optimization. Now:
  which crate's own test program costs builders most, S2213 having found it the largest part of a small change, and whether a cut pays.
- **Taken**: the lane's flow test out of `l7r_gate_lane` into `l7r_gate_lane_flow`, by `users_not_lines`: it alone used 12 of the crates
  the lane's tests were built with. Of the 171 minutes that test program took builders in 54 hours, 127 followed an edit of flow cases
  alone. Replayed on the moved tree by `saving_outweighs_cut`: 70 minutes spared, 1.02% of the
  builders' compile minutes; by a timed trial about 51, 0.75%. Either is over the 0.45% of the least cut built before.
  It gives up one thing: a builder who edits the lane's command line alone runs no flow case, which validation then does, as for the lane's other
  crates. 53 of 411 commits to the crate since 2026-12-18 changed its code and no flow case.
- **Rejected**: a cut of `l7r_gate_plan` or `l7r_gate_rustc`, the two that cost changes of 1 to 10 code lines most: each is a knot, and the
  best cut spares 1.2 of 13.9 minutes and 0.5 of 12.5.
- **Rejected**: cutting in this task `l7r_guard_command_rules` (S2263) and `l7r_guard_run_state` (S2264), where a cut would pay by the replay, but
  the same crates use all of it: each is weighed in a task of its own.
- **Measurements**: `measurements/2026-12-27/standalone-s2237-test-programs/results.md`.
- **Reopens**: a red of the flow test at validation, brought in by an edit of `rust/gate/crates/lane` whose builder ran no flow case, more
  than once in a week (a GUESS).

## A guard family that one crate uses whole (2026-12-28, S2263)

- **Weighed**: `l7r_guard_command_rules` in two between whole guards, which S2237 left to a task of its own because the replay favored it
  and `users_not_lines` did not.
- **Rejected**: the cut. `l7r_guard` alone builds on the crate and uses all of it, and its two halves' tests need 13 and 14 crates, all but
  three the same, so neither is a user apart as the lane's flow test was. The replay does not stand against that: 20 of its 34 minutes were from before
  S1594 made the crate's tests cheaper to compile, and since then it spares 0.42% of the builders' compile minutes, under the least cut built.
- **Measurements**: `measurements/2026-12-28/standalone-s2263-command-rules/results.md`.
- **Reopens**: a crate that uses one half alone, or a half whose tests alone need many other crates.

## The guard's `run_state` left whole (2026-12-28, S2264)

- **Weighed**: a further attempt after 501 T46, which cut the crate by its module graph and left it at 14.7k lines, since grown to 18.9k; and
  whether S2237's figure for this crate still holds. The cut: the six guards that `l7r_guard` alone uses, out of what `builders`, `questions` and
  `command_rules` use too, as `users_not_lines` asks.
- **Rejected**: the cut, by `saving_outweighs_cut`. Over S2237's hours it spares 0.52% of the builders' compile minutes; over the hours since
  S1906 took the guard's test builds to opt-level 0, 0.27%, under the 0.45% of the least cut built. Most of the first figure was compiles under a
  setting that is gone. It had been built and was green, and was taken out.
- **Measurements**: `measurements/2026-12-28/standalone-s2264-run-state/results.md`.
- **Reopens**: `replay.py` beside that record, run over a later week, showing the cut spares more than 0.45% of the builders' compile minutes.

## The tests' git in memory under no library (2026-12-28, S2363)

- **Weighed**: a further attempt after 451 T58 and T66, which cut the guard's dependents and hold that cut by a check, not enough because they
  cover the guard's crates alone; 501 T90, which moved three names out of `l7r_gate_rustc` and looked at large crates only; 519 T23, which ranked
  its cuts the day before this crate came in; and S164, which cut `l7r_base` in three so that an edit low down compiles less, not enough because it cut what the
  programs use and left what the tests use under every library: `l7r_os` named `l7r_held_git` in each test build, and four landings changed
  that crate in one morning.
- **Taken**: `l7r_git_seam`, by `users_not_lines`: the questions alone, which `l7r_os` and the libraries of fixtures name. `l7r_held_git` is
  named by test programs only (`use l7r_held_git as _;`), and gives itself to the seam as the program starts. By `saving_outweighs_cut` it spares
  132 of 8,066 builders' compile minutes, 1.64%. It gives up one thing: a crate whose tests are the first to ask the git in memory names it in two
  lines, and a test there stops with those lines until it does.
- **Rejected**: each fixture library handed the git as an argument: some 170 files of tests would pass it on. A symbol left to the linker: every
  test program without the crate would then fail to link, those that ask no git too.
- **Taken**: `answers_named_by_tests`, a check beside the guard's own, as 451 T66 chose: one new line in a manifest would bring the cost back and
  nothing else would fail. Of the manifests before the cut it catches 5 of the 5 libraries and stops 0 of the 4 crates that named it for their tests.
- **Rejected**: the look alone, which would count such a line's cost only while its three looks last.
- **Measurements**: `measurements/2026-12-28/standalone-s2363-held-git/results.md`.
- **Reopens**: a library that has to name `l7r_held_git`, or an edit of `l7r_git_seam` more than once in a week (a GUESS), which compiles
  what this spares.
