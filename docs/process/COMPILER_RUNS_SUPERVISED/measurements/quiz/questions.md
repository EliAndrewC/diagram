sources:
- /diagram/.git/l7r-decision-quiz/COMPILER_RUNS_SUPERVISED/writer/bundle.md
- /diagram/.git/l7r-decision-quiz/COMPILER_RUNS_SUPERVISED/writer/refs.json
- Makefile
- rust/gate/crates/rustc/src/rustc/alive.rs
- rust/gate/crates/rustc/src/rustc/cover.rs
- rust/gate/crates/rustc/src/rustc/drain.rs
- rust/gate/crates/rustc/src/rustc/left.rs
- rust/gate/crates/rustc/src/rustc/run.rs
- rust/gate/crates/rustc/src/rustc/stale.rs
- rust/gate/crates/rustc/src/rustc/under_load.rs
- rust/gate/crates/rustc/src/rustc/under_load/warden.rs
- specs/485-task-procedures-by-kind/tasks.md
- specs/485-task-procedures-by-kind/queue.txt
- specs/484-docs-dev-cleanup/moved.md
- specs/451-time-retro-and-efficiency/archive/tasks-done/005-T301-T344.md
- specs/451-time-retro-and-efficiency/archive/tasks-done/006-T345-T393.md
- specs/451-time-retro-and-efficiency/archive/tasks-done/008-T434-T466.md
- specs/451-time-retro-and-efficiency/archive/tasks-done/009-T467-T517.md
- specs/451-time-retro-and-efficiency/archive/tasks-done/010-T518-T539.md
- specs/461-landing-lane/archive/tasks-done/002-T60-T152.md
- specs/462-efficiency-backlog/tasks-done.md
- specs/468-landing-lane-pipeline/archive/tasks-done/004-T77-T90.md
- specs/468-landing-lane-pipeline/archive/tasks-done/026-T183-T191.md
- specs/469-flaky-red-tests/tasks-done.md
- specs/470-builder-throughput/tasks-done.md
- specs/481-guard-process-idents/archive/tasks-done/012-T15-T15.md
- specs/484-docs-dev-cleanup/archive/tasks-done/001-T01-T38.md

## Q1
kind: scenario
question: A builder trying to reproduce a flaky red under load runs make under-load with MAX_MINUTES=90, or with COPIES=50 BURNERS=30 on a 22-core machine. What happens, and what should the builder do instead?
answer: Both are refused before anything runs, with exit 2 and the usage line. MAX_MINUTES must be above 0 and at most 60. COPIES plus BURNERS may not pass 3 a core, which is 66 on 22 cores. The ceilings exist because builders held the machine at a load of 240 to 400 for over an hour by hand. The builder should ask for at most an hour and stay under 3 processes a core. It should also build first, because a kill at the bound can cut a rustc. A make rust-test loop needs FRESH=1 REASON=, because ONLY= reads a standing green and runs nothing. And the run goes ALONE in its batch. There is no escape flag that lifts the caps.
source: rust/gate/crates/rustc/src/rustc/under_load.rs line 141 (minutes <= 0.0 || minutes > MAX_MINUTES_CAP) and line 147 (copies + burners > most), returned with code 2 at line 175; Makefile line 1702 (the under-load target's help); 462 T321 (specs/462-efficiency-backlog/tasks-done.md), from 451 T104/T304

## Q2
kind: scenario
question: A crate's tests spawn a `sleep 30` child and never kill or wait it. The child holds no output pipe, and every test passes. What does the gate's test run do?
answer: The crate fails. The leak pin runs the tests with a TMPDIR of the run's own, and every process they start inherits it. Once the run is over, a live non-zombie process whose environment holds exactly that TMPDIR is a leftover. The run looks again after a 1 s grace, and a process still found both times is named, SIGKILLed and the crate made red. The fix is to kill and wait what a test starts (child.kill() then child.wait(), or a Drop guard), and to have a stand-in shell wait on its background process. Two cases escape: a process that ends within the grace, or a zombie, is not named. A process that clears its own environment escapes too, and none does.
source: rust/gate/crates/rustc/src/rustc/left.rs lines 62-72 (none found returns empty; GRACE, found again, SIGKILL); rust/gate/crates/rustc/src/rustc/run.rs lines 273-276 (left::ended, code = 1) and the fix text at line 279; 451 T363 (specs/451-time-retro-and-efficiency/archive/tasks-done/006-T345-T393.md), found by 451 T340

## Q3
kind: scenario
question: A test program has exited, but one of its output pipes is still open 250 ms later. When does the gate cut the pipe and move on, and when does it keep waiting?
answer: It asks /proc which other processes hold the pipe, then asks again 50 ms later. Only a process found both times counts as a holder. If a holder is found, the run takes what was read and goes on. It adds a "rust-checks: HELD" line naming the holders to stderr, and that line shows even on a green crate. The leak itself fails the crate through the leak pin, not through the drain. If no other process holds the pipe, the reader is only late on a loaded machine, so the run waits for the pipe's end and never cuts it, since a cut would lose the output's tail. A child of the gate's own program caught between its fork and its exec is never counted as a holder.
source: rust/gate/crates/rustc/src/rustc/drain.rs lines 96-110 (held = found twice AGAIN apart; none held: ended_by(None), waited, never cut) and lines 112-118 (the HELD line), holders() at line 158 (!forking()); 451 T364 (specs/451-time-retro-and-efficiency/archive/tasks-done/006-T345-T393.md), 451 T535 (specs/451-time-retro-and-efficiency/archive/tasks-done/010-T518-T539.md)

## Q4
kind: scenario
question: A crate's test build or coverage build fails to link with rust-lld "undefined hidden symbol", but a pre-warm's cargo holds the build directory's lock the whole time. What does the gate do, and what is the session left to do?
answer: The heal drops nothing and does not build again. It waits up to 120 s for cargo's lock, a limit set past the longest single-crate build measured (82.7 s), which a pre-warm finishing its crate can hold. If the lock is not had in that time, or the linker names no crate with an incremental directory under this tree's target, the red comes back as it is. A note says nothing was dropped and gives the repair: remove the crate's <target>/debug/incremental/<crate>-* directories and run again. When the heal does run, it drops every incremental directory of each named crate and each named build's fingerprint, then builds ONCE more, never again. Any other build failure comes back unhealed.
source: rust/gate/crates/rustc/src/rustc/stale.rs line 146 (green or no SIGN: returned as is) and lines 157-162 (lock not had or no session named: nothing dropped, the repair named), LOCK_S at line 42; rust/gate/crates/rustc/src/rustc/cover.rs line 288 (the coverage build's heal, same LOCK_S); 451 T336 (specs/451-time-retro-and-efficiency/archive/tasks-done/005-T301-T344.md), 462 T206 (specs/462-efficiency-backlog/tasks-done.md), 451 T316 for the 82.7 s

## Q5
kind: scenario
question: A crate's test binary is still running at 45 s, and later at 16 minutes, because one test waits on a pipe that never closes. What does the gate do at each point, and is the run ever signalled before the second?
answer: Past 30 s (AFTER), a watch thread writes ONE record of the program and every process under it, read from /proc. It goes into the alive/ directory beside the event logs, and that directory is pruned to its newest 50. Before the ceiling, the run is never signalled, polled or waited on for the record. At 15 minutes (CEILING), a second record is written. The program and every process in its tree, read from /proc at that instant, are SIGKILLed, and the run is read red. Its last stderr line names the ceiling, the test threads still running (cut to 15 characters) and the record, with the fix: find the test by these names and bound what it waits on. Both limits move by L7R_RUST_ALIVE_MS and L7R_RUST_CEILING_MS.
source: rust/gate/crates/rustc/src/rustc/alive.rs lines 118-131 (record once past AFTER, then wait for the ceiling) and lines 133-141 (ceiling record and killed()), SIGKILL at line 191; rust/gate/crates/rustc/src/rustc/run.rs lines 82-84 (a ceiling kill is code 1); 451 T463 (specs/451-time-retro-and-efficiency/archive/tasks-done/008-T434-T466.md), 451 T473 (009-T467-T517.md), 461 T107 (specs/461-landing-lane/archive/tasks-done/002-T60-T152.md)

## Q6
kind: history
question: Two task lines asked for a test run to go in a process group or session of its own, first to find leftover processes and later to kill a hung run's tree. Why did the gate turn that down both times, and what does it use instead?
answer: The test run shares the gate's process group. make land-stop sends TERM to every process group it holds, so a run in a group of its own would escape that stop and leave a stopped landing's test binary running. So 451 T363 marks leftovers by the run's own TMPDIR in their environment instead. A process that clears its environment escapes this, and none does. When 461 T107 asked again for the ceiling to kill "a process group of its own", it was turned down for the same reason. The kill walks the program's process tree from /proc at that instant, and anything already reparented out of the tree is left to the TMPDIR leak pin.
source: 451 T363 (specs/451-time-retro-and-efficiency/archive/tasks-done/006-T345-T393.md: "the run in a process group or session of its own") and rust/gate/crates/rustc/src/rustc/left.rs lines 6-9; 461 T107 (specs/461-landing-lane/archive/tasks-done/002-T60-T152.md) and rust/gate/crates/rustc/src/rustc/alive.rs lines 17-20 ("WHY the tree and not a process group of its own (the task line's words)")

## Q7
kind: history
question: Why does the gate read a test run's output pipes on threads and stop at the program's exit instead of using Command::output? And why must a pipe's holder be found twice before the pipe is cut?
answer: Command::output returns only once every holder of the pipes has closed them. So a process a test left behind with stdout open held the gate's test phase for its whole life. In the measured case the binary exited at about 2 s and the pipe ended at about 5.2 s (451 T340, T364). The "found twice" rule came from 451 T535. A drain test failed once on good work under the coverage run, and the round arbiter ruled that a test failing once on good work is a defect in the test or the drain. The cause was a parallel test's spawn: between fork and exec it briefly holds copies of the pipe's close-on-exec ends. That made it look like a holder, so a late reader's tail was cut, which was forced red 3 of 3. The fix skips the gate's own forking children and counts only a holder seen at both looks, 50 ms apart. A late reader with no real holder is waited for, never cut.
source: 451 T364 (specs/451-time-retro-and-efficiency/archive/tasks-done/006-T345-T393.md), 451 T340 (005-T301-T344.md), 451 T535 (specs/451-time-retro-and-efficiency/archive/tasks-done/010-T518-T539.md, the arbiter's ruling on red-gate@2026-11-27T19:10:08Z); rust/gate/crates/rustc/src/rustc/drain.rs lines 1-11, 26-30, 135-139

## Q8
kind: history
question: The mixed-incremental-session link failure was first suspected to come from the pre-warm cutting a rustc. Which cures did 451 T336 consider, why does the heal drop EVERY incremental directory of a named crate and not only the one holding the named unit, and why only once?
answer: 451 T336's line proposed ending the pre-warm at a compile unit's boundary, or building the pre-warm with its own incremental directory. It also proposed having the gate name the repair where the link fails. The gate took a heal. The cause was shown to be any rustc killed past its front end (the pre-warm, a timeout, an interrupt): 29 of 54 cut builds failed to link, against 0 of 20 left to finish. Dropping every incremental directory of the named crates healed 29 of 29 tries, and the real rust/guard case on 2026-12-01 (472 T02). The narrower drop of one directory had only two tries behind it against thirty, so it was not taken. The heal builds once more and never again, because the crate then compiles from nothing. 462 T206 extended the same one heal to the coverage build. The two shell launchers heal their own builds, because they cannot reach this code.
source: 451 T336 (specs/451-time-retro-and-efficiency/archive/tasks-done/005-T301-T344.md), 462 T206 (specs/462-efficiency-backlog/tasks-done.md); rust/gate/crates/rustc/src/rustc/stale.rs lines 1-26

## Q9
kind: history
question: 451 T463's line asked for libtest's per-test times on a slow run as "--report-time --format json under RUSTC_BOOTSTRAP=1". What was built instead, and why were JSON, --logfile and cargo test all turned down?
answer: T463 did not build the per-test times, and 451 T470 picked it up after measuring first. The watched binary runs with -Z unstable-options --report-time in libtest's pretty format, one "test <name> ... ok <0.367s>" line per test. Those lines are split back out and appended to the record, slowest first. JSON was turned down because the gate's checks (answer, only::judge, a red crate's shown output) read libtest's human stdout. --logfile beside -q was turned down because libtest prints a deprecation warning on every run. The flags apply to a built binary only, never to cargo test: RUSTC_BOOTSTRAP=1 in cargo's environment rebuilt proc-macro2, thiserror and everything above them, and rebuilt them again on the next run without it.
source: 451 T463 (specs/451-time-retro-and-efficiency/archive/tasks-done/008-T434-T466.md), 451 T470 (009-T467-T517.md); rust/gate/crates/rustc/src/rustc/alive.rs lines 291-298

## Q10
kind: history
question: Why does a test run have a ceiling that kills it, when 451 T463's watch only recorded slow runs? Why 15 minutes, and why 30 s for the record?
answer: The ceiling came after batch 461-4's gate was held 4 h 51 min on 2026-11-28, 4 h 33 min of it on the lane crate's coverage test binary. A test thread was blocked in pipe_read, and nothing ended it or woke the lane or the coordinator: the watch recorded it and went on waiting (461 T107). 15 minutes is about 1.2 times the slowest honest crate run in the event logs, 757 s for rust/guard/shared. That ends such a hang 4 h 18 min sooner, and the two 24 to 25 minute runs in the window were hangs ended by hand. 30 s for the record came from 451 T455's measurement. The land crate's green runs took about 2 to 12 s at load, while its unexplained slow runs took over 60 s and could not be reproduced (70 runs reproduced none). So the next slow run was to be caught alive where it ran, without being signalled. Both values are GUESS knobs.
source: 461 T107 (specs/461-landing-lane/archive/tasks-done/002-T60-T152.md), 451 T455 and 451 T463 (specs/451-time-retro-and-efficiency/archive/tasks-done/008-T434-T466.md); rust/gate/crates/rustc/src/rustc/alive.rs lines 1-20, 31-47

## Q11
kind: history
question: Which parts of this decision are open or due to be reopened, and on what evidence?
answer: KEEP (50 records) was sized on the belief that slow runs are rare, so 50 would hold weeks of them. The 2026-12-15 measurement found alive/ holding 50 records spanning only 2.5 h, with 8 to 256 written a day since 2026-11-27. Many come from loaded runs of large crates passing the 30 s AFTER. 485 T85 is to retune KEEP or AFTER on that figure. 485 T86 found that a record can reach about twice CAP, because the per-test times are appended and cut at CAP again (20 of 50 records were 65,537 bytes or more). Either the whole record gets capped or the CAP and KEEP docs get restated. 485 T84 found that the 15 minute ceiling's kill-and-red is cited only by the bare ident with no rule naming it, so it needs a rule of its own or another ident's. 485 T93 found that the pre-warm's rules (never cut a crate in flight, start only on a spare slot) have no ident and live only in an audit file.
source: 485 T85, T86, T84 and T93 (specs/485-task-procedures-by-kind/tasks.md lines 58-66); 451 T473 (specs/451-time-retro-and-efficiency/archive/tasks-done/009-T467-T517.md); rust/gate/crates/rustc/src/rustc/alive.rs lines 40-47 (CEILING cited bare) and 59-68 (CAP, KEEP)
