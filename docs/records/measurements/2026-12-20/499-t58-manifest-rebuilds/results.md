# Why a manifest edit seemed to rebuild gate crates outside its closure (499 T58, 2026-12-20)

The question (`specs/499-lane-builder-followups-7/tasks.md`, T58): 499 T50's one-hour census
(`../499-t50-gate-build-seconds/results.md`, 23:02Z to 00:02Z) saw 4 of 9 builder-tree `l7r-gate` builds compile 6 to 25 crates
outside the closure of what changed. Each build was told `newer: rust/Cargo.lock` or a crate's `Cargo.toml`. 497 T06's three builds
in b3, a `checks` edit, compiled 37, 28 and 16 crates against the 13 a `checks` edit reaches. Why?

**Answer: the manifest did not cause them.** Every one of the 60 crates past the content was a crate whose files the tree's own
checkouts had rewritten since its previous build. Each of those builds ran inside a hand-in (`make builder-done`), which lays the
task's commit on `staging`'s tip and checks that commit out in the tree. Cargo recompiled what `staging` had moved past the tree's
base. The `told` field names one newer path, the first the telling finds. It is not a list of what cargo will recompile.

## Method

1. **What cargo says when a manifest alone moves.** These runs were in this tree (b5), on the tool profile `l7r-gate` builds,
   through the gate's own launcher (`make rust-tooling`, which builds `l7r-gate` when its sources are newer). `CARGO_LOG` was set to
   `cargo::core::compiler::fingerprint=info`, so cargo logs each unit it finds dirty and why. The launcher passes that variable
   through and prints cargo's stderr. Each run's Phase line (`tool-build`, `make: rust-tooling`, task T58, 2026-12-21T01:37Z to
   01:41Z) is in the feature's event log.
   - *Run 2* (`probe-run2.txt`): the tree's first build after it was moved to develop's tip. It was told `newer: rust/Cargo.lock`.
     Cargo's one root cause was `stale: changed ".../rust/guard/shared/base/src/lib.rs"`, a source the base move changed. Every
     other dirty unit is `StaleDepFingerprint` on a crate built below it. No manifest is named.
   - *Run 3* (`probe-run3.txt`): a comment line added to `rust/gate/crates/checks/Cargo.toml`. It was told `newer:
     rust/gate/crates/checks/Cargo.toml` and ran 3.9 s. Cargo recompiled no crate. The binary's own unit was relinked, because run
     2's rlib was newer than the binary.
   - *Run 4* (`probe-run4.txt`, empty): an entry added to that file's `[package.metadata.l7r] readers` list, 497 T06's own kind of
     edit. Cargo ran for 0.2 s and found nothing dirty.
   - *Run 5*: `touch rust/Cargo.lock rust/Cargo.toml` with the content unchanged. The launcher's telling found nothing owed and
     ran no cargo.
   - All edits were put back.
2. **What the census builds' trees had moved.**
   - `replay.py` takes the tree's reflog (`git reflog`, epoch times) between its previous tool build and this one. It unions the
     files changed between each pair of consecutive states, since a checkout rewrites exactly the files whose content differs and
     cargo judges path crates by file time. It maps them on 499 T31's crate graph (`../499-t31-gate-split/graph.json`) with T50's
     `graphlib.py`: the changed crates and every crate of `l7r-gate` built on them. Its input is `builds.json` and its output
     `replay.txt`.
   - b4's reflog begins at 23:40:13Z, after its 23:07:57Z build (the tree was made again). For b4, `staging.py` takes `staging`'s
     own move over the same window instead: its reflog at the tree's previous build (22:27:35Z) against its reflog at this one
     (`staging.txt`).
   - `compare.py` sets each build's crates past the content (`../499-t50-gate-build-seconds/census_join.txt`, `extra`) against
     those sets. Its output is `compare.txt`.

## The census's crates past the content, explained

| build | told | crates seen | past the content | by | inside the rewritten set |
|---|---|---|---|---|---|
| b4 23:07:57 (499 T26 hand-in) | newer: rust/Cargo.lock | 10 | 10 | staging's move | 10 |
| b3 23:10:12 (497 T06 hand-in) | newer: rust/Cargo.lock | 37 | 25 | reflog | 25 |
| b3 23:15:47 (497 T06 hand-in) | newer: checks/Cargo.toml | 28 | 17 | reflog | 17 |
| b3 23:18:48 (497 T06 hand-in) | newer: checks/Cargo.toml | 16 | 6 | reflog | 6 |
| b1 23:36:50 (495 T58) | newer: rust/Cargo.lock | 25 | 2 | reflog | 2 |

60 of 60. The b3 builds are 497 T06's hand-in attempts:
- **23:10:12.** The tree went from its base `5d0540f5a5` to T06 laid on `staging` (`6458799c74`). 117 files were rewritten, over
  40 crates of the binary.
- **23:15:47.** The tree went back to `b005dd17f0`, then to T06 laid on the newer tip `7cc90a2670`. 62 files were rewritten, over
  40 crates.
- **23:18:48.** The tree went to `604b1384ff`. 64 files were rewritten, over 21 crates.

The manifests in these moves were T06's own `readers` line and, in the first move only, `rust/Cargo.lock` and `rust/gate/Cargo.toml`
from 499 T37 on `staging`. Run 4 shows the first recompiles nothing. A changed lockfile entry recompiles the crates that use it,
which this record does not test.

## A defect in T50's estimate, found here

T50's content estimate gave each of these builds no base move (`census_join.txt`, `base_kl: 0`), and its `want` was the task's edit
alone. The cause is a time parse.
- `builds.py`'s `ts()` reads the Phase lines' UTC times (`...Z`) as naive local times, and this container runs on
  `TZ=America/New_York`. Every build's start comes out 18,000 s late (`2026-12-20T23:10:12Z` read as 1797826212 against the true
  1797808212).
- `heads.py` compares that start with the reflog's true epoch times. It so takes each tree's HEAD five hours after the build: for a
  build late in the day, the last HEAD before the logs were copied, the same for the build and the one before it.
- `classes.py`, `conc.py` and `served.py` parse their times the same naive way. They compare them only with each other, so their
  offsets cancel. `census_join.py` parses as UTC.

So T50's base-move figures are wrong: its classes by base move, the 1,573 s and 6,661 s base-move prices (499 T56's lever), and the
split of the modeled 9,239 s between edit and base. Its census tables, crowding and served figures stand. The re-run is filed (see
the plan section, T58's Found and left).

## Limits

- **The cause is shown for 5 builds**: the census's 4 that T58 names and b1's, whose 2 past the content are explained the same way.
  Over a day, hand-ins laid on a moved `staging` are T50's base-move question, re-run under the filed task.
- **b4 by staging's move**, not its own reflog: the set is what `staging` moved over the window, an estimate of what the hand-in
  laid under the tree. It holds all 10.
- **The rewritten set is an upper bound** on what cargo had to recompile. The census saw a crate only when it compiled over a 2 s
  look, so the seen sets are a lower bound. Every seen crate falling inside the set is the test. The set is not shown tight.
- **The probes are one tree, one manifest.** A lockfile edit that changes a dependency's version or features rebuilds its users by
  design, and was not probed.
