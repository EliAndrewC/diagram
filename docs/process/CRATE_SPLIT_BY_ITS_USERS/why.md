An edit of a crate recompiles it and every crate above it. A cut helps only where it leaves some of those crates out, and that turns on
who uses which part, not on how long the crate is.

- `users_not_lines`: where every crate above uses every part, each of them is still recompiled after a cut, with one crate more to
  build. Where the users are apart, an edit of one part leaves the other part's users alone, even in a small crate.
  - Lines still tell what a recompile costs, so a replay counts them.
  - A crate's own tests are a user too. A group of them that alone needs many other crates is compiled again with every edit of the rest,
    and the rest with every edit of it (`karo_gate_lane_flow`).
  - Modules that all call one another are one knot, and cannot be parted until the calls that close the circle are moved down.
  - The rule holds for the map engine's crates as for the tools', since the reason is the same. The GM had them left out of the last
    round of cuts because nobody was working on the engine then, and this decision reads that as no bar to cutting one later.
- `saving_outweighs_cut`: a cut that looks right by its users can save almost nothing, since a commit that edits both halves recompiles
  both. A replay shows this before any code is moved.
  - The replay's seconds are modeled from line counts, and it charges a build of everything after each commit. A builder waits on less.
  - Compile memory is apart because a cut can lower the peak and save hardly any recompiling: the split of the old shared crate in
    five took its largest compile from 1.45 GB to 0.66 GB (measured 2026-12-18), and a commit from 32 crates to 27.9.
  - No window is set for the replay, and no figure for how much saving is enough; no source gives a reason for either. The saving turns
    on the commits replayed, so a record that did not name them could not be compared with a later one.
- `pieces_named`: a crate that re-exports the pieces is recompiled by an edit of any of them, and everything above it follows, so the
  cut would save nothing. The rule stops at the pieces of a cut: a crate may re-export an item of a crate it builds on for its own
  work, and many do. A program at the top, which nothing builds on, may re-export too: the guard's own crate does so with its seven
  families. No check reads any of this.
- `answers_named_by_tests`: `karo_os` stands under almost every crate and named the git in memory in its test build, so each edit of an
  answer compiled nearly all of them again, though no library reads an answer. Nothing else would fail were it named so again.
  - Four edits of it landed in one morning of 2026-12-28. The questions change far less often, which is why they stand apart.
- `program_per_area`: with one program, an edit of any gate crate rebuilt the whole of it before any verb could run. By a replay of
  one day (2026-12-20), programs apart save 2,060 to 3,726 s of the 10,380 s its builds took.
  - The areas share crates low in the graph, so an edit there still rebuilds several programs: each area's crates came to 25% to 89%
    of the whole when the areas were drawn. Why these seven areas and not others is unexplained, no source giving a reason.
  - The shared builds stay whole because the lane's runner, the guards that watch it and the shared build of `develop` know the
    program by the name `karo-gate`.
