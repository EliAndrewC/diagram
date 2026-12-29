Two runs of the Rust checks take turns in a target directory, and a second copy of a run is refused

- `checks_take_turns`: each check, a call of `karo-gate rust`, holds every directory it writes from its start to its end: its target
  directory and the coverage directory an override names. A check of another run waits, saying at once and every 30 s (a GUESS) who holds
  the directory. A holder whose process is gone holds nothing. A check that writes none of them (a usage error, a one-file format, a
  step or a light tree that compiles nothing) holds and waits for nothing.
- `run_is_outermost_make`: a run is the outermost `make` above the check, or the check itself where there is none. The checks of one run
  hold the directory together, side by side.
- `wait_bounded`: a check that has waited 1,800 s (a GUESS) is refused, the holder's run and pid named. Instead: wait for that run to end,
  or stop it, and run again. `KARO_RUST_LOCK_CEILING` sets another number of seconds, for a holder known to be still at work.
- `second_same_run_refused`: a run whose `make` has the command line and the working directory of one started before it and still live is
  refused at once, at its first check, the first's pid named. Instead: wait for the first to end and read its output, or stop it and run
  again.

No escape: a longer wait still lets no two runs in together.

Owners: the same check asked again by a pool builder, which follows the first, `CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted`'s; a wait
on cargo's own lock of the directory, `COMPILER_PLACES_SHARED.no_place_held_idle`'s.
