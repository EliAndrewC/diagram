The machine is shared by every tree, and what runs out is compilers: past a number of them the processor and the memory are both spent and
every build slows. A limit on each build bounds the wrong thing, since a build alone then leaves most cores idle and many together still run past it.

- `one_pool`: eight is a GUESS, from a line fitted to measured builds: 3.83 GiB with no compiler running and 0.235 for each put eight at 5.7
  GiB, well under about 9.3, where the memory guard kills. The processor bounds it too: the machine has 22 cores. A holder that dies frees
  its places, since each is a file's lock. A changed count is read by the builds that start after it.
- `every_cargo_joins`: it holds whatever target or slot directory the cargo names. Outside it stand a test's stand-in cargo, and a build
  told that it has nothing to compile, which runs at `-j 1`. A cargo outside the pool adds its compilers to all of the pool's. A launcher
  used to read a named target directory as a test's fake build, and such builds ran outside. A build told that it has nothing to compile may
  be told wrong: it then runs one compiler past the count, a bounded price for never waiting. Where the code falls short: only the project's
  own launchers join. A cargo typed by hand is `EVERYTHING_RUNS_THROUGH_MAKE.cargo_refused`'s to refuse, and some pass that guard uncounted
  (the last run has two such bursts).
- `slots_hold_nothing_back`: a build holds its first place to its end, so the places already bound the builds at once, and a slot beside
  them only made a build wait while places stood free. The first place has no ceiling because a build let go without one would compile
  outside the count. The slots stand at 16, a GUESS set past every waiter seen, so none is waited for. The policy word `places` brings back
  four: a replay had a fourth cut the wait for a slot by two thirds (69%; `history.md`, "Short
  builds"), and past four is a GUESS.
- `awaited_is_critical`: every change behind such a build waits as long as it does. Each run reads for itself whether its tree's repair is
  awaited, so that ends with the tree's hold.
- `critical_first`: a place borrowed comes back only when its borrower's cargo has no crate ready, so the pool cannot take one back when it
  is needed; some are therefore kept. That the critical builds have two is a GUESS. That neither is grown by rests on a replay of two days:
  with one kept ordinary builds waited less, and a critical build could be left on it alone. A critical build grows by neither, since
  develop's tool refresh, which follows every promotion, grew onto both, and the next batch found no place to start on.
- `idle_critical_place_lent`: builds waited while a place stood free. One at a time, so that a critical build finds the other at once. Once one has, the lent place is the next critical build's only one, so it
  comes back first. The
  lent one goes back for a common place as soon as the borrower could have one. Ten seconds is past the gap between one cargo call of a
  critical run and its next, a GUESS.
- `short_builds_apart`: behind long builds a short one waits many times its own length. The lane is two wide since a third saved almost
  nothing, and has two places because one left it waiting (509 minutes in a replay of 12 hours at one, 64 at two, 2 at three). A lane and
  not a pass: a build told short wrongly is still bounded. Others may grow by its two places while no short or critical build waits.
- `extra_short_place`: short builds still queued on places that running builds had grown by. It is an extra, so it is left empty with no
  memory reading of the last 60 s (a GUESS, six of the sampler's looks) or under 2,171 MiB of room, a GUESS sized from two figures: about
  0.70 GiB for the guard's line and 1.42 for the largest build of one crate measured. It is left empty too at a count set by hand for one
  run or lowered by the memory limit. A critical build may start on it too, since another can hold place 0 while a borrower holds place 1.
- `gate_build_first`: a builder waits on that build, and beside other compiles it ran at 3.5 to 4.8 times its time alone. Its place goes to no more
  compilers, only to it before others. Over its trial the wait for a place fell
  from a mean 131 s to 14 at like load, and nothing beside it was measurably slower. The two exceptions keep the GM's own asks, for promotion and for short builds.
- `longest_waiter_first`: it moves waiting between trees and takes none off the total. A line holds only builds that may take the same
  places, so it leaves none idle.
- `one_wait_a_run`: a run of many builds stood in line again at each. Another tree's single wait can be longer for it.
  An ordinary run's lints give their place back at each pass, since the short builds' lane they stand in is two wide.
- `builds_joined_by_family`: a crate's build of its own stood in line for a place each time, and those waits were most of a check over
  several crates; the compile itself takes about as long joined.
  - Each crate is judged and named by its own check after the joined call.
  - A joined call that fails says nothing of its own: the crate that fails names itself when it is asked alone. A joined fix that fails is
    first undone, a builder's edit made meanwhile left standing.
  - A joined call stands in the common line, so a few short builds wait less in turn in their lane. The two come out even at about nine by
    one day's mean waits, from which 8 is set, a GUESS. A critical run and a lint fix join their short ones too; no source says why.
  - A fresh run (`FRESH=1`, which takes no kept result) joins nothing: what a run owes is read from the kept results, and it reads none.
- `no_place_held_idle`: cargo locks its build directory, so a second cargo there holds a place and compiles nothing. This wait has no ceiling,
  since past one the place would stand idle after all.
- `abandoned_place_taken_back`: a lock ends only with its holder, so the holder is ended. Two looks are taken, so that one between its take
  and its cargo is not. The minute between them has no recorded basis: it is a GUESS. A live directory may mean somebody still waits for it.
- `limit_lowers_places`: the places are as many as fit under the limit less 3 GiB, by `one_pool`'s line: 8 from 10 GiB down to about 8.7, 4
  at 8, and never under one. The two counted slots, the first of `slots_hold_nothing_back`'s 16, go to one under about 8.9 GiB, and the
  other 14 are then shut. A build under way keeps what it has. The counts were measured at 10 GiB, and the GM lowers the limit for work of
  his own on the host while ours goes on. The lowered figures are reckoned from the fitted line, never measured under a lowered limit.
- `builders_yield_cpu`: the pool says how many compilers run, not whose get the cores, and test runs take no place at all. Of its two levers only
  the process's own priority works in the container, so 10 gives promotion 3 times a builder's share of a core and not the 9 the code's comment
  reckons.
- `coordinator_waits_ahead`: a message the GM types is read only once that call ends. It acts on the counted slots, which hold nothing back but at
  the word `places`, and the coordinator's tree now runs kept tools and compiles none, so today it seldom has anything to do.

The back-outs, each a word in the file named, read by every build that starts after it; the file removed, the rule is back.

- `policy`: `places` where the memory guard kills with the slots past the count in use: four slots, nothing lent and no extra short place.
  `eight` where it kills with two short builds running: `extra_short_place` alone goes. `one` where ordinary builds wait too long for the
  two kept places: they may grow by place 1, and place 0 stays the critical builds' (`critical_first`). `all`, for the same waits where
  `one` is not enough: both are lent.
- `lend-idle`: `off` where a critical build waits behind the build on place 1 (`idle_critical_place_lent`); a number is the seconds idle.
- `gate-first`: `off` where the other builds lose more than the gate's gain (`gate_build_first`).
