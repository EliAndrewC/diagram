# Drawing the pool's maps, and the cache that saves it

Load this file when: a map is drawn again, or not drawn again, and you do not see why; you are about to test whether an edit makes it be
drawn again; or you change how maps are drawn or what runs after a landing.

What makes a map be drawn again, and how a stale one is kept from being served, is `docs/process/MAP_CACHE_SERVES_NO_STALE_MAP/`; the
walk that finds the maps, `docs/process/POOL_SHAPE_ASKED_OF_WALK/`.

## The commands

    make map MAP=pool/hamlets/sawada        # one map: CACHED, REGENERATED (with why) or FROZEN
    make map MAP=--all                      # every live map
    make rust-test CRATE=rust/building_maps        # every building sheet of the pool through its checks

`src/map.rs` is the one driver, over the cache of `src/cache.rs`. The kind the walk gives a folder names the engine and the spec:

| the folder holds | drawn by |
|---|---|
| `<map>.spec.json` | the `hamlet` binary of `rust/phases` |
| `<map>.compound.json` | `l7r-building-maps compound` |
| `<map>.svg`, in a tier drawn by hand | `l7r-building-maps hand-sheet` |

`make map` prints what it did, map by map. `reviews owed` asks the same cache which maps are current and draws none; the review gate then
draws each map it names. A sweep of the whole pool is never a step before the gate.

`pool/index.html` is written from the walk (`src/index.rs`), every map of both trees on one page. A hamlet's row links only what the Rust
driver writes, whatever older files lie beside it.

## `make render-sync`: the main checkout's renders

`scripts/sync-with-main.sh render-sync` runs it in `/diagram` after every promotion and landing, in the background, under the sync lock. Its log and
status are `.render-sync.log` and `.render-sync.status` in `/diagram/.worktrees/`. `DIAGRAM_ALLOW_MAIN=1` lets that one run past the
Makefile's guard on the main checkout. It has three steps:

1. every live map through the driver (`pool map --all`);
2. the pool's index (`pool index`);
3. the research record's site, built where the record's files, the glossary or the gate's binary changed (`record site-stale`, which
   prints `fresh` or `rebuilt`).

It draws the tree it runs in, and refuses `ARGS` that name another. A failed map stops none of the rest:
`docs/process/FAILED_MAP_STOPS_NO_OTHER/`.

## What the cache cannot see

- A file put back with its old size, times and inode, which no ordinary tool does.
- A library, other than the fonts, that an engine loads at run time. The binary's build id covers what is linked in.
- A file the engine reads and does not report.

## The trap when you test it

A miss writes the entry again from the sources as they stand at that moment. So edit a file and draw the map, rightly a miss; take the edit
back with `git checkout`, and the next run is a miss too, and rightly. To ask whether an edit to some file draws a map again, first run
until you see `CACHED`, and do so before every trial. Three wrong conclusions in one session came of not doing it.

## Its counted work

The `pipeline` stage of the work budget (`rust/gate/crates/trials/work-budget.json`) is what a run counts when every map is current, taken by
`l7r-pool counts <tree>` on the second of two runs back to back, and held at the push by `make work-budget-review`.
