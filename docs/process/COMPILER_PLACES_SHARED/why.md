The machine is shared by every tree, and what runs out is compilers: past a number of them the processor and the memory are both spent and
every build slows. A limit on each build bounds the wrong thing, since a build alone then leaves most cores idle and many together still run past it.

- `one_pool`: eight is a GUESS, from a line fitted to measured builds: 3.83 GiB with no compiler running and 0.235 for each put eight at 5.7 GiB,
  well under about 9.3, where the memory guard kills. Twelve with eight builders ran compiles at about half the speed, so the processor bounds it
  too. A holder that dies frees its places, since each is a file's lock. The count is written beside the locks because a kept tool knows that
  directory and no repository.
- `every_cargo_joins`: a cargo outside the pool adds its compilers to all of the pool's. A launcher used to read a named target directory as a
  test's fake build, and such builds ran outside. A build told that it has nothing to compile may be told wrong: it then runs one compiler past
  the count, a bounded price for never waiting. Where the code falls short: only the project's own launchers join. A cargo typed by hand is
  `EVERYTHING_RUNS_THROUGH_MAKE.cargo_refused`'s to refuse, and some pass that guard uncounted (the last run has two such bursts).
- `slots_hold_nothing_back`: a build holds its first place to its end, so the places already bound the builds at once, and a slot beside them only
  made a build wait while places stood free. The first place has no ceiling because a build let go without one would compile outside the count.
- `awaited_is_critical`: every change behind such a build waits as long as it does. Each run reads for itself whether its tree's repair is
  awaited, so that ends with the tree's hold.
- `critical_first`: a place borrowed comes back only when its borrower's cargo has no crate ready, so the pool cannot take one back when it is
  needed; two are therefore kept. A FIRST place does not yield to a critical build that is only growing: critical builds run for more than half
  of a busy day, and ordinary ones would stand still through them.
- `idle_critical_place_lent`: builds waited while a place stood free. One at a time, so that a critical build finds the other at once. Ten seconds
  is past the gap between one cargo call of a critical run and its next, a GUESS.
- `short_builds_apart`: behind long builds a short one waits many times its own length. The lane is two wide since a third saved almost nothing, and
  has two places because one left it waiting (509 minutes in a replay of 12 hours at one, 64 at two, 2 at three). A lane and not a pass: a build
  told short wrongly is still bounded.
- `extra_short_place`: short builds still queued on places that running builds had grown by. It is an extra, so with no fresh memory reading, or
  under 2,171 MiB of room, it is left empty: about 0.70 GiB for the guard's line and 1.42 for the largest build of one crate measured.
- `gate_build_first`: a builder waits on that build, and beside other compiles it ran at 3.5 to 4.8 times its time alone. Its place goes to no more
  compilers, only to it before others. The two exceptions keep the GM's own asks, for promotion and for short builds.
- `longest_waiter_first`: whoever looked first took a freed place, so a build just come passed ones that had waited half an hour. It moves waiting
  between trees and takes none off the total. A line holds only builds that may take the same places, so it leaves none idle.
- `one_wait_a_run`: a run of many builds stood in line again at each. Another tree's single wait can be longer for it.
- `builds_joined_by_family`: a crate's build of its own stood in line for a place each time, and those waits were most of a check over
  several crates; the compile itself takes about as long joined. Never both families in one call: the guard's tests turn on features of
  crates the two share, and cargo would compile those a second way.
  - A joined call that fails says nothing of its own: each crate is asked alone after it, and the one that fails names itself. A joined fix
    that fails is first put back whole.
  - A joined call stands in the common line, so a few short builds wait less in turn in their lane. The two come out even at about nine by
    one day's mean waits, from which 8 is set, a GUESS. No source says why a lint fix joins its short ones too.
- `no_place_held_idle`: cargo locks its build directory, so a second cargo there holds a place and compiles nothing. This wait has no ceiling,
  since past one the place would stand idle after all.
- `abandoned_place_taken_back`: a lock ends only with its holder, so the holder is ended. Two looks, so that one between its take and its cargo is
  not; a live directory may mean somebody still waits for it.
- `limit_lowers_places`: the counts were measured at 10 GiB, and the GM lowers the limit for work of his own on the host while ours goes on. The
  lowered figures are reckoned from the fitted line, never measured under a lowered limit.
- `builders_yield_cpu`: the pool says how many compilers run, not whose get the cores, and test runs take no place at all. Of its two levers only
  the process's own priority works in the container, so 10 gives promotion 3 times a builder's share of a core and not the 9 the code's comment
  reckons.
- `coordinator_waits_ahead`: a message the GM types is read only once that call ends. It acts on the counted slots, which hold nothing back but at
  the word `places`, and the coordinator's tree now runs kept tools and compiles none, so today it seldom has anything to do.
