# 451 T373 - which guard makes a hook on an Edit take ten times a hook on a Bash call - part 2 of 2

Part 2 of [t373-results.md](../t373-results.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## (3) The levers, each priced against (1). None built.

| lever | saves a call | saves a day (the counts above) | what it risks | filed |
|---|---|---|---|---|
| A. `reversal` screens each line for `"tool":"Edit"` and the path's own JSON text BEFORE parsing it, as `launch_line` (line 834) already does for an id | 265 to 290 ms of 333 (leaves the 47 ms read and a parse of the file's own lines; 67.6 ms measured at load 18) | 214 x 0.28 = 60 s | the screen must be the writer's own serialization of the path (a path with a quote, a backslash or non-ASCII), or a reversal is MISSED - the tripwire is the arbiter's and must not miss; a differential over the log's 4,691 Edit lines proves it | T383 |
| A2. the alternative: the Edit lines kept in a side file beside the log (1.5 MB of 41), read instead | about 330 ms | 214 x 0.33 = 70 s | two files to keep in step: `make events-refile` moves lines between features, and a line missing from the index is a missed reversal | in T383, as the option not taken first |
| B. clone-sync asks for the session's name only where it reads it (`canonical` after `dirty`, lazily) | 383 ms of 480 on a dirty clone's Edit or Write (1.4 ms a MB of transcript) | at most 48 x 0.38 = 18 s (the dirty share is not in the log) | none to a verdict: `canon` reaches only `misrouted`, which runs only on a clean clone | T384 |
| C. `titled` reads the transcript from its END, block by block, to the last whole `custom-title` record | 383 ms, on the clean path too, and for every other caller of the session's name (17 files name `canonical`, `clone_dir`, `name` or the transcript's text; the Stop and prompt events were not timed here); the backward read is 0.0 ms and one 64 KiB block against 755 ms forward (LOADED, `t373-levers.txt`) - the record recurs every 56 KB on average | 18 s on Edit and Write; more on the events not timed | parity at the edge: today a line that holds `custom-title` and is not a JSON object ENDS the lookup with no name; read backward, one before the last good record is never seen. The last record must still win | T385 |
| D. clone-sync's clean path reads the sessions directory ONCE (a map of session id to pid) and skips an empty claim file by its size | about 130 of the 147 ms a clean clone adds | at most 48 x 0.13 = 6 s (clean edits are the first after a commit: fewer) | the live-claim refusal must still find a live session claiming the clone; the 1,581 empty and the long-dead claim files could also be pruned, which is a deletion and needs its own rule | T386 |
| E. the plan hold stops rewriting `checks-open.json` on every Bash call: save only where the snapshot changed, and prune the 3,054 dispatches the file keeps (3.0 MB) | 100 to 115 ms of 150 on a Bash call under a hold; 98 ms on every Agent PostToolUse | 1,176 x 0.115 = 135 s, and 212 x 0.098 = 21 s | the hold exists to put back held text a command overwrote: a snapshot skipped where the text DID change loses the restore; what the dispatch records are read for must be known before any is dropped | T387 |
| F. the cheaper dirty test (`git diff-index --quiet HEAD` first: 52.1 ms against 110.9 for `status --porcelain`, a dirty clone, LOADED) | about 40 to 60 ms | at most 48 x 0.05 = 2 s | untracked files alone must still read as dirty (a second call on a clean answer) | not filed: under 3 s a day; noted in T384 |
| G. Agent hooks: pair-hooks 88 ms, check-bundle-hooks 35 ms, checks-hooks 98 ms | not priced: the cause was not read | about 60 s | - | T388, a measurement |

Order by the day: E (156 s), A (60 s), then B and C together (18 s, but the session's own every-edit wait: 824 ms to about 440),
then D. A and B are each one function's change; C changes what every guard that names the session reads.

## Files

Scripts: `t373-shim.c` (the tracing preload), `t373-payloads.py`, `t373-time.py`, `t373-probe.py`, `t373-runall.sh`,
`t373-runall2.sh`, `t373-top3.py`, `t373-events.py`, `t373-holds.py`, `t373-git.py`, `t373-levers.rs` (std only, `rustc -O`),
`t373-snapshot.sh`. Tables (columns in `t373-head.tsv`): `t373-guards.tsv` (the first table), `t373-worktree.tsv`,
`t373-sizes2.tsv`, `t373-tools-first-pass.tsv`, `t373-tools2.tsv`, `t373-nohold.tsv`, `t373-sizes-first-pass-loaded.tsv` (load 8 to
31, kept and not used), `t373-try1-misnamed-clone.tsv` (the refused first attempt, kept and not used). Outputs: `t373-top3.txt`,
`t373-events.txt`, `t373-holds.txt`, `t373-levers.txt`, `t373-git.txt`, `t373-probes.txt`, `t373-leak-check.txt`.

The sandbox itself (3.6 GB under the scratchpad's `t373/`) is not in the record and was left in place.

## Not measured

- The share of clean against dirty clones among the 48 edits in the clone itself; a Write outside any clone (taken as a worktree's).
- Whether each `spec-fidelity` run of the day was a plan review: the 28% hold share, the 135 s and lever E's day figure are upper bounds.
- Lever E's saving a call (100 to 115 ms) is the whole extra under a hold: the state's load and save were not separated from the snapshot's read of the plan.
- The Agent PostToolUse's 98 ms in `checks-hooks`: attributed by reading, not probed. Its 21 s is counted in lever E and again inside lever G's 60 s; T388 is the measurement that settles which.
- The Stop, UserPromptSubmit and SessionStart events (never fired here), so lever C's saving outside Edit and Write.
- The worktree Edit row (230 of the 306 calls) exists only at load 13 to 53; its minimum, 344.6 ms, and event-log alone at 333.0 ms (load 5 to 17) bracket it.
- The launcher's 16 ms floor was observed, not priced as a lever, and is not filed.
