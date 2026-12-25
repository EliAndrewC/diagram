Cargo locks its build directory for its own builds alone. The checks also write there what that lock does not cover - the coverage families'
views of each crate, and the test binaries they start themselves - so two runs side by side spoil each other's coverage profiles, and a check
turns red on the collision with nothing wrong in the code.

- `checks_take_turns`: the lock is a check's, not its whole run's. A lock held for the run would keep the directory for as long as a long
  `make` lives that ran one check, and a run that waits on a child it set apart, a run of its own, would then deadlock on it.
  - So two different runs in one tree pass the directory back and forth, check by check, and each can wait on the other many times.
  - The holder is known by its pid and its start time, since a pid is given again to another process. Nothing is left to clear by hand
    after a run is killed.
  - Where a check writes several directories it takes them in one sorted order, so that no two checks each hold what the other wants.
  - A load run (`make under-load`) joins no lock itself: its copies' own checks do.
  - The 30 s between a waiter's lines is a GUESS: often enough to be seen in a log, seldom enough to read.
- `run_is_outermost_make`: one `make` runs several checks side by side, and a check's own tests can start another. As runs of their own
  they would wait on each other.
- `wait_bounded`: the ceiling is meant to outlast any one check of another run, a cold coverage run of every crate the longest, and still to
  give up within the hour on a holder that hangs. Its 1,800 s was never measured.
- `second_same_run_refused`: two copies of one run creep through each other's checks, each naming the other as its holder, which reads as a
  deadlock; and the second's result is the first's. A run of another command, or in another directory, is no copy and takes its turn.
  - A copy started from another directory (`make -C <tree>`) is not seen as one and takes turns.
  - `make` runs each step of a refused run all the same, so the refusal can be printed once a step.
