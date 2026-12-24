Several sessions run gates and renders at once under one memory limit of 10 GB. A session that is a second slower goes unnoticed; one
that takes the last of the memory stops them all.

- **`slower_is_fine`: time lost is one session's and small, memory is everyone's.** It covers what runs beside other work, and gives no
  leave to be slow where no memory is saved.
- **`width_measured`: running more at once is where the memory goes**, since each holds a document of its own. A finer grid of tiles
  was tried and saved 10 to 20 MB more, and each one broke the bound on time.
- **`record_takes_turns`: sessions start these commands within the same minute**, and together they fill the memory; the guard on memory
  then kills other work, a compiler or the lane's runner. The list is `HEAVY` in `rust/gate/crates/record/src/record/places.rs`, and a
  verb of the record in neither it nor its tests' list of light ones fails a test.
  - A wait with an end would let calls that started together run out of patience together, the same burst again. A landing's ends
    because it waits with the lane held, and everyone's work behind it: in the record gate, the preflight and the push checks. A
    hand-in holds no lane, so its wait has no end.
  - Where the directory of the places cannot be used, the command runs with none.
- **`undoing_put_to_gm`: a cap on how many run at once looks like an oversight** to a session asked for speed. It binds the trades in
  the table, not every change that uses memory.
