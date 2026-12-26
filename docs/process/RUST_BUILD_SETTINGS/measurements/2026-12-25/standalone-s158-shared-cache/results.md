# Is a compiler cache shared between builders' trees worth trying again? (S158)

2026-12-25. Question: `docs/process/audits/declined-build-levers.md` declined sccache on 0 hits of 18 and a cold build 23% slower. Why did
the 18 miss, has that a cure, and what do a hit and a miss cost on two trees?

**Answer.** Yes, for a task's first build only. The misses came from the target directory's path, which sccache 0.13.0 put in its key.
sccache 0.23.0 leaves it out, and with three settings every cacheable compile was served from the other tree: 24 of 24 on each of three
real moves of staging. A build served so took 61% less CPU than a plain one; a build that found nothing took 14% more. The trial to
build is filed as S1527.

## Why the 18 missed

sccache 0.13.0 hashes every `CARGO_*` variable but a few, and `CARGO_TARGET_DIR` is not among the few
(`src/compiler/rust.rs`). Each tree has its own, so nothing was ever shared. Shown by changing one thing at a time (two shared-crate
targets, cold, a fresh cache):

| second build | hits |
|---|---|
| same tree, new target directory | 0 of 22 |
| same tree, same target directory path, emptied | 22 of 22 |
| other tree, same target directory path, emptied | 22 of 22 |

So the tree's own path, the first suspect, was not what those calls missed on. It matters for the project's own crates, which 0.13.0
never cached at all, since cargo builds them incrementally (8 calls a build).

## The cure

sccache 0.23.0 (2026-12-23) leaves `CARGO_TARGET_DIR` out of the key. Three settings do the rest:

- `SCCACHE_ALLOW_INCREMENTAL=cache`: the project's own crates are cached too.
- `SCCACHE_BASEDIRS=<the tree>`: the tree's path is taken out of the key. Without it, 19 of 28 hit; with it, 28 of 28.
- `SCCACHE_BASEDIRS_VERBATIM_ENV_DEPS=CARGO_MANIFEST_DIR,CARGO_MANIFEST_PATH`: a crate with its tree's path compiled in stays apart.

**The last one is what makes it sound.** A probe library returned `env!("CARGO_MANIFEST_DIR")`, and a dependent's test compared it with its
own tree. With the setting the second tree missed and passed. Without it the second tree was served the first one's library and
the test failed, reading tree a's path: the fault that sank the one shared target folder. Test programs are never cached (they link), so
the many tests that name their tree are safe either way.

## What a hit and a miss cost

CPU seconds of the whole check, the cache server's compiles included. Clock times are in `table.txt` but decide nothing: the load ran from
9 to 50, and one miss was timed at 231 s beside others at 9 to 34.

| case | plain | miss | hit |
|---|---|---|---|
| **warm tree moved across staging, 25 crates** (3 moves: eight hours back, then two hours forward twice) | 214, 178, 127 | 259, 185, 148 | 74, 65, 62 |
| sum | 520 | 591 (+14%) | 201 (-61%) |
| a one-line edit of `l7r_base`, 17 crates (5 rounds) | 34, 21, 25, 32, 41 | 32, 34, 26, 35, 50 | 16, 22, 18, 30, 23 |
| sum | 152 | 176 (+16%) | 109 (-28%) |
| everything cold, 30 crates | 266, 238 | 243 | 67 (same tree), 57 (other tree) |

At these costs a build must be served at least 19% of its compiles to break even (14 / (61 + 14)).

Turning the wrapper off again compiled nothing: cargo does not count it as a change. So it can be on for one build and off for the next.

## What it could save

Upper bounds, from `wide-compiles.md`'s six hours (1-7 AM ET, 56 tasks): 159 minutes went on crates another tree had compiled at the
same content, 132 of them where a task took a newer develop, nearly all in its first build. First wide builds took 266 minutes in all.

- First builds only: 61% of 132 saved, 14% of the other 134 lost, about 62 minutes net, 1.1 a task. A day held six times those hours'
  build minutes (7,261 against 1,209), so about 370 minutes a day if the rest of the day is like them (GUESS).
- Every wide build: the later ones add about 16 minutes saved and 18 lost, so nothing. One- to three-crate builds, a builder's own
  edits, would only lose. Hence first builds only.

## Not settled, for the trial

- The hit share. The 132 minutes share a build's time equally among its crates, and count a crate as served if any tree had built it before.
- The compiler tokens. The server runs the compiles, on a job count of its own unless it is started inside one (sccache's README), so
  they may pass the machine's token pool, and may run on after their build is stopped. Neither was measured.
- Whether the first own edit after a hit is slower: a hit leaves the incremental directory as it was. Not measured (the `own-*` rows
  compiled other crates beside the edited one).
- Disk: 323 MB of cache during the trial, two crate sets at a handful of contents.

## Method

Two scratch clones (`a`, `b`) of 56d5b17303, each check run by the tree's own `l7r-gate.sh rust test` under the build slots, a target
directory each. `run.sh` runs one build and appends its row to `raw.tsv`; `table.sh` makes `table.txt` from it, the `build` column being the
gate's own `Phase` rows, net of slot waits. `q1.sh`, `q3.sh` to `q7.sh` are the runs in order, the paths those of the scratch copies;
`hops.txt` the staging commits. Orders alternate in the wide rounds and the moves. Two of the five planned moves were not run: the
machine was at load 80. The first soundness attempt (`sound-*`, 0 crates built) was refused by the readers check and proves nothing;
`sound6-*` is the one read. sccache's binaries and sources are its GitHub releases v0.13.0 and v0.23.0.
