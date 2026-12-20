# Tasks - feature 499, 497's overflow at its task cap

## Tasks
- [ ] T01 [measurement] [kind: docs/tooling] how many tool builds still repeat content already built, once the store of 497 T90 is live: the built, served and waited lines of ~/.cache/l7r-tools/store/asks.log over a night of at least 8 h, a built line whose key an earlier line has being a repeat, with the cause of each line not kept; and the tool builds an hour
      research: rendering
- [ ] T04 [kind: local/tooling] promotion blames the change that made a hook suite run, not the one that broke it: check-3378 (5931903489, 2026-12-20) was red in sync-with-main.sh over a stale list written by 495 T77's close-out (c28b1759c6), and ejected 496 T20 (b09d4238ca) as r667, whose only part was to edit scripts/sync-with-main.sh, without which hooks-changed passes the suite over ('46 suite(s) whose key moved but whose hook did not change since develop not run'). A prefix of the bisection runs the suite that was red by name, whether or not its hook changed there, and where the red stands on the prefix before the blamed change that change is not ejected. Red-first on that snapshot's shape: a docs change that breaks a suite, then a change that touches its hook
      research: rendering
