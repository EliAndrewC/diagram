# Tasks - feature 516, 511's successor at its task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t01-to-t09.md`
- `tasks/02-t11-to-t12.md`
- `tasks/03-t14-to-t25.md`
- `tasks/04-t30-to-t33.md`
- `tasks/05-t32-to-t48.md`
- `tasks/06-t50-to-t49.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T53 [kind: local/tooling] make prioritize drops in silence a queue entry wait written <feature>:T<n>, a form make queue-add accepts: Reader::feature in rust/gate/crates/task_brief/src/pool_hold/run/prioritize.rs keeps only the waits l7r_base::py_text::is_task reads, so such a wait is neither pulled ahead of the prioritized task nor said (found reading the code, 509 T28); pull it as a line-s <feature> T<n> is, or say it, with a test
      research: rendering
- [ ] T54 [blocking] [bugfix] [kind: mechanism/tooling] a promotion's check tree runs a kept l7r-rust and waits for no shared build (the fix 516 T51 measured; the GM, 2026-12-23: "we *never* recompile or retest our tooling unless there's a strong reason"): (1) where the snapshot leaves l7r-rust's own crates (rust/gate/crates/rustc, rustc_base) as develop has them, develop's kept l7r-rust runs, as a builder's tree already does by tools_beside (scripts/hooks/lib/tool-source.sh, 489 T66, today for a task/ branch alone); (2) where it changes them, the check tree builds l7r-rust at once, with no tools_staging_wait first; (3) a staging build whose tip has moved on, and which no tree waits for, gives its compiler tokens up while compiling, not only while in line (tools_leave). Measured over 2026-12-21T17:00Z to 2026-12-23T17:00Z, 188 promotion runs that ran a test: 40 waited for or built tools, 172 minutes, every one of them blocking; 23 of the 40, 90 minutes, would be served by (1), and (2) takes up to 32 minutes of waits from the other 17, less the builds four of them would then make; staging builds of tips no promotion tested ran about 125 minutes beside promotions, an upper bound for (3), to be weighed against the builders' trees they serve. Record: docs/records/measurements/2026-12-23/516-t51-promotion-tools/results.md
      research: rendering
- [ ] T55 [perf] [kind: speed/tooling] [benefit: 150 min/day, GUESS, an upper bound: half the 307 minutes promotions' tests ran over the two days of 516 T51's record] a promotion's first tests start when the first group of test programs is built, not after every group: rust test --own (rust/gate/crates/rustc) compiles rust/gate's test programs, then rust/guard's, and starts no test until the last is done - check-3717 (2026-12-23) had the first at 16:46:24Z and ran its first test at 16:49:42Z. Over 2026-12-21T17:00Z to 2026-12-23T17:00Z, 127 promotion runs stood 1,013 minutes between their first finished build and their first test (median 2.9, 90th percentile 17.8), and compiling test programs with its token waits was 1,297 of the 1,661 minutes before a first test. What a whole run can save is bounded by the 307 minutes the tests themselves took, less what they slow the compile beside them; settle first which builds come one after another in the long runs (check-3647, 113 minutes to its first test; check-3583, 107). Record: docs/records/measurements/2026-12-23/516-t51-promotion-tools/results.md, beside.py
      research: rendering
- [ ] T67 [bugfix] [kind: local/tooling] the ARBITER OWED line and the coordinator's arbiter-bundle BATCH=1 leave out a round on a page a live page session's tree holds, as plan_tree does for a builder's plan review (494 T63); the round is named again once that session ends (2026-12-23: a second arbiter was sent over twelve rounds, six of which pages9 was ruling itself)
      research: rendering
