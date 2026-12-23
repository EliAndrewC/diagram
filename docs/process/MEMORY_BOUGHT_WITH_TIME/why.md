Several sessions run gates and renders at once under one memory limit of 10 GB. A session that is a second slower goes unnoticed; one
that takes the last of the memory stops them all.

- **`slower_is_fine`: time lost is one session's and small, memory is everyone's.** It covers what runs beside other work, and gives no
  leave to be slow where no memory is saved.
- **`width_measured`: running more at once is where the memory goes**, since each holds a document of its own. A finer grid of tiles
  was tried and saved 10 to 20 MB more, and each one broke the bound on time.
- **`undoing_put_to_gm`: a cap on how many run at once looks like an oversight** to a session asked for speed. It binds the trades in
  the table, not every change that uses memory.
