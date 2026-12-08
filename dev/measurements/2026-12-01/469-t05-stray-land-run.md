# 469 T05: who ran the land crate's test binary under /tmp (2026-12-01)

Load this file when: you are weighing whether a test binary runs outside the leak pin (`leak_checked`), or you meet
`l7r-<tag>-p<pid>-<seq>` directories at the top of `/tmp/l7r-tmp/`.

The finding (451 T365, `dev/measurements/2026-11-26/tmp-clutter/t365-results.md`, section 3): 29 `l7r-gate-ci-stop-handler-p<pid>-<seq>`
directories at `/tmp`'s top level, written 2026-11-26 12:46 to 14:07 (-05:00), sequence numbers 71 to 99, every pid dead.

## Who ran it: a builder by hand, not a target

Method: every Bash call in the session transcripts (`~/.claude/projects/-diagram/**/*.jsonl`) on 2026-11-26 whose command names a
`l7r_gate_land-<hash>` binary (a scan of `tool_use` blocks, 2026-12-01). One run fits the window: 451 T304's builder (its flake
measurement, `agent-a00532c4ee79993ee`), from 17:40:29Z (12:40 -05:00), copied the land test binary into its scratch and started
12 background loops of the crate's WHOLE suite as load (`for k in $(seq 12); do ( while [ ! -f $S/t304-stop ]; do $B; done ) & done`),
again at 17:49Z, with no `TMPDIR`: so every run's `TempDir`s went to `/tmp`. A loop ended by its stop file lets the run in hand
finish; a loop ended by the Bash call's end or a kill ends the binary mid-run. The stop-handler test is the suite's slowest (it
starts a child, waits for its note, TERMs it and waits for it and its sleeper to end), so a kill lands in it most often, about the
70th to 100th `TempDir` of its process - the sequence numbers seen, and three near pids (656574, 656578, 656579) within nine seconds
are three of the twelve loops' runs. The directory left is the parent's, holding the child's note (the sleeper's pid, 8 bytes).

## Every runner the checks own is pinned

Searched 2026-12-01 on develop's tip 03fb2111d8 (`grep -rn '"test"'` over `rust/`, then each file read): a crate's `cargo test`
(`run.rs` `tested`), its built binaries side by side (`side.rs`), the coverage run (`cover.rs`) all run inside `leak_checked`;
`times.rs` (`make test-times`) gives each test run a fresh `TMPDIR`; the pre-warm (`prewarm.rs`) and `kept.rs` only build
(`--no-run`); the idle run is `make idle-tests`, through the same runner. No make target, hook or gate step runs a test binary with
`/tmp` as its temp directory.

## It still happens, by hand, and is now harmless

Today's `/tmp/l7r-tmp/` holds 38 `l7r-tempdir-signal-note-*`, `l7r-tempdir-signaled-*` and `-kept-*` directories of dead pids,
2026-12-01 10:00 and 10:03 (-05:00): 469 T03's builder SIGKILLing the shared crate's signal test parent by hand, on purpose, from its
scratch with no `TMPDIR` (its transcript `agent-a46c664dc65ee0955`, 14:59Z to 15:03Z). Same class: a hand run, not a runner.

Since 462 T371 every `TempDir` is made in `<temp dir>/l7r-tmp/`, and the process's first one sweeps that subdirectory's dead pids'
directories older than three hours (`rust/guard/shared/src/tempdir.rs`), so a hand run's leftovers no longer reach `/tmp`'s top
level, cost no `/tmp` listing (the 14 to 16 ms a `TempDir` the finding priced), and go with the next hand run past three hours.

Nothing changed in code: no runner to route through the pin. A guard on hand runs was not built: a measurement's direct run of a
test binary is a legitimate method (451 T315's `run.py` sets its own `TMPDIR`), T304's ran a copy under another name, and what such a
run leaves is now swept.
