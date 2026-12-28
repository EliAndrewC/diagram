# What does promotion's second tree compile that the compiler cache holds? (S2216)

2026-12-27. **Answer**: its libraries: 332 of the 560 compile seconds of its one first build. A tree with the cache was served 82 of the 84 libraries it asked for. The
other 228 seconds are test programs, which the cache does not keep.

| | the second tree, no cache, 41 crates | a trial tree with the cache, its first 5 crates |
|---|---|---|
| libraries compiled, and served | 117, 0 | 3, 82 |
| compile seconds of libraries | 332 | 95, 77 of them on those served |
| test programs and build scripts, and their seconds | 50, 228 | 11, 349 |
| wall seconds of the builds with a library in them, and of the others | 211, 212 | 270, 165 |

The two columns' seconds do not compare: the trial ran at a load of 25 to 117, and was stopped after five crates for the load it added.

## The size

The second tree's build directory held 6,027,504 KiB once built and 6,027,600 three hours later, against a size of 6,291,456 at which it was to be emptied: 3,737,540 of them in
`debug/incremental` and 2,283,004 in `debug/deps`. A library served leaves nothing in the first. The first tree's directory held 10,497,488 KiB.

## How it was got

`python3 units.py '/diagram/.git/l7r-events/*.jsonl' /diagram/.worktrees/check-develop`; the trial: a shared copy of `develop` whose registry gave it to a task with no change,
`make rust-test CRATE=<crate> AGAIN=none::none L7R_RUST_FRESH=1` for the crates of the lane log's `develop-built` row in their order, and `units.py` over its own event
lines. Sizes by `du -sk`.

**Not sure**: what the whole first build takes with the cache, and what it then holds. The next `develop-built` row says both.
