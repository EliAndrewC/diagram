# Tasks - feature 509, the comments in the Rust code, second part

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
- [ ] T34 [kind: docs/tooling] (waits: T01-T33 land) taken once 505's batches have landed too (FR-002): the comments of part of rust/parked to the comment standard of spec 505, comments alone: row T34 of batch-files.tsv, and every .rs file no record of 505 or 509 names as done, so that all of 505 is read (FR-002)
      research: rendering
- [ ] T35 [kind: local/tooling] the behind-main notice of clone-sync-hooks calls no Rust file an engine path: ENGINE_PATH in rust/guard/upkeep/src/guards/clone_sync_hooks.rs matches l7r/*.py, of which git holds none, and pool json and svg, so a tree behind a Rust engine change is told its gate result still stands; its tests in clone_sync_hooks/tests.rs use l7r/x.py (found by 505 T70)
      research: rendering
- [ ] T36 [bugfix] [kind: local/tooling] a restart review misses, and a CONTINUE can overwrite, the moved-aside reports of a task the runner took over from a stopped hand builder: resume.rs again() moves a report to -ended-<n>.md with n = attempted(), which adds the hold's earlier briefs (stopped::BEFORE), while restart.rs attempt() looks for -ended-<i>.md by its place in attempts() and granted() numbers its brief by attempts().len(), both without them; with BEFORE 1 the first report goes to -ended-2.md, the bundle says it left no report, and the CONTINUE renames the next report over it (read from the code, not run; found by 505 T86)
      research: rendering
- [ ] T37 [kind: local/tooling] a fix-up check's stops: no finding whose filing as a task fails is lost: its fixed line names it in carried, which answers it (rust/gate/crates/reviews/src/reviews/tier_review.rs, fixed and answered), and the uncarried line the carry writes is read of a record's own marked findings alone (tier_review/carrying.rs, held), so the batch reads green and only the printed make task-add holds the finding (rust/gate/crates/lane_dispatch/src/review/carry.rs, file_each)
      research: rendering
- [ ] T38 [kind: local/tooling] an ended batch's fix-up handed in as two commits parks both at one ref: fixup_ended in rust/gate/crates/lane_dispatch/src/moot.rs calls folded::park for each commit, and park (rust/gate/crates/land_carry/src/folded.rs) update-refs the one ref refs/l7r/fixup-ended/<batch>, so the second overwrites the first, whose done refs are deleted, and the first commit stands on no ref
      research: rendering
- [ ] T39 [bugfix] [kind: local/tooling] the correctness tier's stop (rust/gate/crates/lane_runner/src/runner/check.rs, stop) says 'no correctness tier's runner' and exits 0 where the lock is still held but the file names no live holder after SETTLE_S (2 s), the runner left alive; the lane's stop (runner.rs, stop) asks held() there and says so
      research: rendering
- [ ] T40 [kind: local/tooling] a page-session queue that ends on an error says nothing of why: work's Err in rust/gate/crates/pages/src/runner/work.rs goes only to the runner's stderr, which detach in runner.rs sets to /dev/null, so the run log holds neither the reason nor ALL DONE, and a mark that cannot be written ends the queue as silently
      research: rendering
- [ ] T41 [kind: local/tooling] a claims sheet move that cannot re-read the sheet after its reown leaves the claims with the new owner: reown_at in rust/gate/crates/pages/src/research_claims/moving.rs returns at its read before the give-back lines exist, while the old sheet is still live
      research: rendering
- [ ] T42 [kind: local/tooling] a range of item ids in a page-session brief counts two questions whatever its length: D52-D56 counts as D52 and D56 in rust/gate/crates/pages/src/brief_load.rs, which its test pins, so a write brief assigning five questions passes the cap of four
      research: rendering
- [ ] T43 [kind: local/tooling] a const in an inline mod block that is no test is held to no settings rule: rust_items in rust/gate/crates/claims/src/claims.rs enters no mod block and constants in rust/gate/crates/process_checks/src/checks/process_idents/settings.rs enters functions alone, so check process-idents never asks such a setting for its PROCESS: marker; seen reading, no instance looked for
      research: rendering
- [ ] T44 [kind: local/tooling] before_conversion in rust/gate/crates/claims/src/claims/process/bundles.rs reads history.md alone from git, so the claims bundle of a converted decision whose history already stood in parts (history/<nn>.md) lacks the older entries; five idents hold a history/ today, none of them of the old layout
      research: rendering
- [ ] T45 [kind: local/map] only when the GM resumes the parked stages: rust/parked/src/homesteads/row_seat.rs one_reach cuts a street only where a run of hard ground starts, so a seat beside the run and one past it are kept as one stretch and the street between them crosses the rest of the run, which its comment says it never does; and rust/parked/src/law/tree_tests.rs asserts 'admits or not admits' of a way hosted on an earlier one, which can never fail
      research: rendering
- [ ] T46 [bugfix] [kind: local/tooling] make builder-next says a wrong moment for a box's tick: the line 'handed in, owed its promotion ... its box ticked when it reaches develop' in rust/gate/crates/task_brief/src/builder_queue.rs, pinned by builder_queue/tests/owed_tick.rs, though a box ticks inside its hand-in and no promotion ticks anything (rust/guard/shared/queue/src/builder_queue/policy/on_main.rs)
      research: rendering
- [ ] T47 [kind: local/tooling] a failed git add inside a repository is dropped in silence where a rolled-over file is staged: rust/guard/shared/records/src/features/archive/request.rs (write) and archive/series.rs (write_room and tidy) discard the result of git add, though only 'no repository' is safe to ignore; archive.rs stage_paths treats the same failure as an error, and new parts left unstaged are missed by a filing of tracked changes
      research: rendering
- [ ] T48 [kind: docs/tooling] the Makefile's help of archive-split is stale: it says parts of at most 64 KiB where MD_BOUND is 20,000 bytes, and that it is the one way a feature is first split where a tick also splits a flat record past TRIGGER (Makefile:833)
      research: rendering
- [ ] T49 [bugfix] [kind: local/tooling] the discard guard misreads two forms: `git checkout Makefile` (one name with no slash or dot, no `--`) passes as a branch switch though git restores the file, its uncommitted changes lost; and `git restore -S <file>`, the short form of --staged, is judged a discard (rust/guard/tree_rules/src/guards/discard_hooks.rs, targets; read from the code by 505 T69's reader, not run)
      research: rendering
- [ ] T50 [bugfix] [kind: local/tooling] an unreadable review ledger is refused with 'has a row short of a cell' and an empty list, never saying the file could not be read (rust/guard/tree_rules/src/guards/ledger_hooks.rs, judge; read from the code by 505 T69's reader, not run)
      research: rendering
- [ ] T51 [bugfix] [kind: local/tooling] possible: a record check refused as not owed or as pointing into the repository has already been counted as a dispatch, since judge calls handle('dispatch') before bundle_verdict; settle whether the row expires (rust/guard/tree_rules/src/guards/check_bundle_hooks.rs; read from the code by 505 T69's reader, not run)
      research: rendering
- [ ] T52 [kind: local/tooling] verbs and functions of the owed crate that only tests call: record moved-only and record americanize (rust/gate/crates/owed/src/record/leaves.rs), whose callers a search of the tracked files outside specs does not find, and Modal::json and Modal::from_json (record/modals.rs); moved-only also answers names that are not UTF-8 with nothing moved and exit 0 (found by 509 T01)
      research: rendering
- [ ] T53 [kind: local/tooling] a new CONVENTION item on a drawing page owes a modal-form look that its agent is told to leave: labeled::LABELS (rust/gate/crates/owed/src/record/modals/labeled.rs) holds CONVENTION, while .claude/agents/modal-form.md line 59 says a CONVENTION is the Depiction tab's (modal-depiction) and to leave it; the page's move owes modal-depiction already (read from the code, found by 509 T01)
      research: rendering
- [ ] T54 [bugfix] [kind: local/tooling] past the ceiling a waiter reads the signature of a slot nobody holds: rust/gate/crates/rustc/src/rustc/slot/hung.rs's live never asks whether the slot is held, so a free slot's old signer compiling elsewhere keeps a call waiting while ahead is held (found by reading, 509 T13)
      research: rendering
- [ ] T56 [kind: local/tooling] a GM-held task whose wait is a full day after a landing is listed as ready for the GM while that day still runs: readings.rs waits() answers the GM's question before it asks within_day, and readings/gm_ready.rs takes that answer as nothing else holding it (rust/guard/shared/queue/src/builder_queue); found by reading, not seen happen (505 T65)
      research: rendering
- [ ] T57 [kind: local/tooling] the test of a rolled-over tasks.md's parts asserts that no ticked task of a part is offered, but its fixture writes no ticked task, so the assertion cannot fail: split() in rust/guard/shared/queue/src/builder_queue/policy/tests/parts.rs (505 T65)
      research: rendering
- [ ] T55 [kind: local/tooling] scripts/state-sync.sh takes the soft cap's state for an event log: commit stages every regular file of l7r-events but *.tmp, and merge_in appends another tree's lines to it, so l7r-events/soft-cap-seen.json (one JSON object with no final newline, rust/guard/shared/event_log/src/guards/event_log_hooks/soft_cap.rs) becomes two objects on a merge, l7r_base::soft_cap::object reads it as empty and every stop and cap already logged is written again; pass over what does not end in .jsonl (found by reading in 505 T60, not seen happen)
      research: rendering
