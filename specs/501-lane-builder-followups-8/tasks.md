# Tasks - feature 501, 499's successor at its task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
- [ ] T01 [kind: local/tooling] promotion's hooks-changed reds check-3479 (l7r-gate.sh case 1: 'the refusal names each file once, from the tree's root' saw cargo's raw error and no refusal line) and its bisect prefix p56 (l7r-gate.sh case 12: 'rust-compiles: its Phase line') do not reproduce: tests/hooks/test-l7r-gate.1.sh passes in the coordinator's tree on the same scripts (no commit to scripts/gates/l7r-gate.sh or the test since snapshot cbe3cf9a43) - find what the correctness tier's environment changes (a kept or built l7r-gate binary from 499 T38's split or 499 T78's older-build route, the tier's env, a shared target dir) and make both cases independent of it; failure logs in .git/l7r-hooks-failed/20261221T105011* and 20261221T120345*
      research: rendering
- [ ] T02 [kind: local/tooling] the status segment reads docs/settings/status-line.txt from the coordinator's tree (at staging) but renders with the kept good l7r-gate build (develop's or older), so a format that names a field newer than the build breaks the line: on 2026-12-21 499 T81's {fix} reached staging while the good build (02:20Z) lacked it, and the line showed 'docs/settings/status-line.txt does not read (no field {fix} ...' after the built-in format - read the format from the commit the build was made from (or fall back field by field), and pin it with a test
      research: rendering
- [ ] T03 [kind: local/tooling] the correctness tier's bisection, when a prefix goes red on a different case of the same suite than the snapshot did, stops bisecting, re-runs the suite, and holds the batch only if the same case fails twice (the round arbiter, ask:check-3479-frozen, 2026-12-21: check-3479's hooks red on l7r-gate.sh case 1 and its prefix p56's on case 12 were both environmental, and bisecting them froze promotion about 8 hours)
      research: rendering
- [ ] T04 [kind: speed/tooling] each correctness-tier run logs which checks it ran and each one's minutes (its run line in l7r-lane/lane.jsonl names only the red ones), so the rise in promotion's run times can be placed: daily median minutes over full runs went from about 1 (12-10 to 12-16) to 5.2 (12-20), the daily max from 35-50 to 69-73 (a measure-reader over lane.jsonl, 2026-12-21, 3649 runs); the backlogs of a frozen tier explain the largest, the rest needs the per-check figures
      research: rendering
