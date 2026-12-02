# 473 T08 - the hooks suites' TMPDIR on a tmpfs: what it costs in memory

Load this file when: you change how tests/hooks/hookrun.sh wraps a suite (its tmpfs), raise its size cap, or a suite's fixture
starts copying a repository into its TMPDIR.

A tmpfs's pages are shared memory charged to the container's cgroup, the same 10 GB cap every session shares, so moving the suites'
TMPDIR off the disk is held to adding no more than a few hundred MB at a full run's peak (the coordinating session, 2026-12-01).

## Measured, 2026-12-01 (load 20-45, other sessions running)

| arm | how | peak |
|---|---|---|
| before: on the disk | `L7R_TESTS_TMPFS=0 HOOKS_ALL=1 make hooks-test`, `du -sk` of each suite's TMPDIR each pass (`473-t08-persuite.sh`) | 858 MB summed across concurrent suites; wall 263 s |
| entry-gate.sh alone on the tmpfs, fixture clone unchanged | `473-t08-one.sh`, the cgroup's `shmem` minus its value at the start | 757 MB; 83.2 s |
| entry-gate.sh alone, clone `--shared` | same | 143 MB; 46.1 s |
| sync-with-main.sh alone, template objects hardlinked | same | 92 MB; 44.2 s |
| after: every suite on the tmpfs | `473-t08-full.sh`: `HOOKS_ALL=1 make hooks-test`, cgroup `shmem` delta each 0.5 s | **193 MB**; wall 90 s |

The per-suite peaks of the before arm are `before-per-suite-kb.tsv`: entry-gate.sh 758 MB, sync-with-main.sh 172 MB, review-gate.sh
22 MB, and every other suite at most 7 MB. The after arm's samples are `after-shmem.samples` (`<epoch> <shmem delta MB> <cgroup MB>`).
The two walls ran at different loads, so they are recorded here, not compared.

## Why two fixtures had to change first

- **entry-gate.sh** cloned the real repository (`git clone --no-checkout "$REAL"`). On the disk a local clone hardlinks the objects,
  so its 758 MB on disk cost the disk almost nothing. On a tmpfs it cannot hardlink across filesystems and copied about 315 MB of
  objects a clone. `--shared` reads them through alternates, and the fixture's own new objects are written beside them.
- **sync-with-main.sh** keeps all 51 of its per-case `cp -a` copies of the template until the suite ends. A copy now hardlinks the
  template's git objects, which git never rewrites in place, and copies everything else (refs, index, config, working files).

## The cap

The size cap is `size=2g` per suite, as for the Rust runners (462 T565), a GUESS knob. It bounds a single suite, not the sum across
suites. A suite that writes past it fails with ENOSPC.
