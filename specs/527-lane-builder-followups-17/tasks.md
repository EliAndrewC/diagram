# Tasks - feature 527, 526's successor at its task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
- [ ] T01 [detection] [bugfix] [kind: local/tooling] make guard-messages in a builder's tree leaves a build of the guard behind it: 522 T33's run in b11 ended and its scripts/hooks/l7r-guard.sh still waited on a compiler token 22 minutes later, its parent dead, for a tool no builder is to build (the GM, 2026-12-23); the build is not started there, or ends with the run that started it (found 2026-12-24)
      research: rendering
- [ ] T02 [detection] [bugfix] [kind: local/tooling] a hook suite starts a real build of develop's tools in its temporary folder and leaves it behind: the escalation hook's detached 'log goals owe', run by tests/hooks/test-escalation-hooks.sh, had tool-source.sh refresh and stage develop's tools under /tmp/l7r-hooks-suite-escalation-hooks.sh-*/tools, 14 minutes after its suite was ended (seen in main's tip of the tooling, 2026-12-24); the suite gives the call a seam that builds nothing and ends its children, checked on develop's copy first
      research: rendering
- [ ] T03 [detection] [bugfix] [kind: mechanism/tooling] a closed feature that lacks its report is found at promotion, not in a builder's hand-in: the promotion check asks the closing check (closing_owed in rust/gate/crates/cohort/src/close_check.rs, as make file-staged does) of each feature directory a batch turned to closed, once a batch, and names the change; 522 T36 had put it into every hand-in, a builder step nobody approved, taken out on 2026-12-24 (f1b17e28ad holds the code and tests to carry over)
      research: rendering
- [ ] T04 [detection] [bugfix] [kind: local/tooling] a disk sweep that starts and never ends leaves no trace: the run the runner started at 6:47 PM ET on 2026-12-24 wrote no row to disk-sweep.jsonl, and neither memguard nor the kernel killed anything then (Host's logs); the runner was replaced at 6:53 PM (the lane's record), which is to be ruled in or out as the cause; a row is written at the start as well as the end, and the watchdog's existing sweep line tells of a start with no end after its time limit
      research: rendering
- [ ] T05 [detection] [bugfix] [kind: local/tooling] a finding of a shell check that one change of a snapshot makes in a file only a later change edited (a check whose rule the first change altered, say) is placed on the later change, which is ejected for it: rust/gate/crates/lane_tier/src/snapshot/red/bisect/placed.rs asks develop alone, where a hook suite's red is asked of the prefix before the change (stands_before in red/bisect.rs); read in the code 2026-12-24 by 526 T94's plan review, never observed
      research: rendering
