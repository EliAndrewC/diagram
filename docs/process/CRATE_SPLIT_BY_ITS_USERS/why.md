An edit of a crate recompiles it and every crate above it. A cut helps only where it leaves some of those crates out, and that turns on
who uses which part, not on how long the crate is.

- `users_not_lines`: where every crate above uses every part, each of them is still recompiled after a cut, with one crate more to
  build. Where the users are apart, an edit of one part leaves the other part's users alone, even in a small crate.
  - A line count was tried as the aim and proved a figure from memory: a search found no standard crate size, only advice on the
    shape of the dependencies. Lines still tell what a recompile costs, so a replay counts them.
  - Modules that all call one another are one knot, and cannot be parted until the calls that close the circle are moved down.
- `saving_outweighs_cut`: a cut that looks right by its users can save almost nothing, since a commit that edits both halves
  recompiles both. Making every module of the three most shared crates a crate would have saved 5.0% of the lines recompiled, while
  three smaller changes saved 5.9% (both modeled 2026-12-23). A replay shows this before any code is moved.
  - The replay's seconds are modeled from line counts, and it charges a build of everything after each commit. A builder waits on less.
  - Compile memory is apart because a cut can lower the peak and save hardly any recompiling: the split of the old shared crate in
    five took its largest compile from 1.45 GB to 0.66 GB (measured 2026-12-18), and a commit from 32 crates to 27.9.
  - Why no figure says how much saving is enough is unexplained, no source giving a reason.
- `pieces_named`: a crate that re-exports the pieces is recompiled by an edit of any of them, and everything above it follows, so the
  cut would save nothing. The rule stops at the pieces of a cut: a crate may re-export an item of a crate it builds on for its own
  work, and many do. A program at the top, which nothing builds on, may re-export too: the guard's own crate does so with its seven
  families. No check reads any of this.
- `program_per_area`: with one program, an edit of any gate crate rebuilt the whole of it before any verb could run. By a replay of
  one day (2026-12-20), programs apart save 2,060 to 3,726 s of the 10,380 s its builds took.
  - The areas share crates low in the graph, so an edit there still rebuilds several programs: each area's crates came to 25% to 89%
    of the whole when the areas were drawn. Why these seven areas and not others is unexplained, no source giving a reason.
  - The shared builds stay whole because the lane's runner, the guards that watch it and the shared build of `develop` know the
    program by the name `l7r-gate`.
