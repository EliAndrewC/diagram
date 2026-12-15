## Q1
answer: make under-load refuses a MAX_MINUTES past MAX_MINUTES_CAP (60), so MAX_MINUTES=90 is refused with its usage and starts nothing. It also refuses copies and burners past PER_CORE (3) a core, which is 66 on 22 cores. COPIES=50 BURNERS=30 totals 80, so it is refused too if the limit counts the two together. The files do not say whether the limit is on the sum or on each. Instead the builder asks fewer copies or a shorter bound, at most 60 minutes. A red that needs more than an hour to show is a reopen trigger for this rule. A load made by hand without make under-load is neither refused nor bounded.
from: ident/CLAUDE.md (load_bounded), ident/why.md (load_bounded), ident/history.md

## Q2
answer: The test program exits, so the run ends at the exit and does not wait on the sleeper, which holds no pipe. leaks_named finds the process by the run's TMPDIR in its environment, still alive after GRACE (1 s). The crate then fails red by name with the fix (kill and wait what a test starts), and the process is killed. This happens even though every test passed.
from: ident/CLAUDE.md, ident/why.md (leaks_named)

## Q3
answer: Once the program exits, the pipe readers get DRAIN (250 ms) to reach the end. If the pipe is still open after that and another process holds it, found twice AGAIN (50 ms) apart, the gate cuts it. It keeps what was read and names the holders on a `rust-checks: HELD` line. A child this process has just spawned, between its fork and its exec, is skipped and not counted as a holder. If no process holds the pipe, it is a late reader on a loaded machine, and the gate keeps waiting and reads it to its end.
from: ident/CLAUDE.md, ident/why.md (pipes_drained)

## Q4
answer: The heal waits at most LOCK_S (120 s) for cargo's lock of the build directory. If the lock is not had in that time, it drops nothing and returns the failed link with the repair by hand. The session must then remove the crate's `<target>/debug/incremental/<crate>-*` directories itself and run again. Dropping them under another cargo's build would break that build. The coverage build's heal waits the same.
from: ident/CLAUDE.md (heal_lock_bounded), ident/why.md (heal_lock_bounded)

## Q5
answer: At 45 s the program is past AFTER (30 s), so the gate writes one record of its process tree to alive/. The record includes the per-test times if it is a built test binary. That is written once, and it never signals, polls or waits on the run. At 16 minutes the run is past the test run's ceiling, which kills it. That ceiling is 461 T107, in the same code and named by no rule (filed as 485 T84). The files do not give its length, but the 15 minutes in Q10 implies it. So the run is not signalled before the second point.
from: ident/CLAUDE.md (slow_runs_recorded), ident/why.md (slow_runs_recorded), ident/history.md (485 T67 entry, the ceiling)

## Q6
answer: A test run in a process group of its own would escape `land`'s stop, which sends TERM to the groups it holds. That reason is recorded for 451 T363 (commit f2c03eff6f, `left.rs`). The files give no separate reason for the second task line, the one about killing a hung run's tree. Instead the gate finds a process by the run's TMPDIR in its environment, which every process a test starts inherits wherever it is reparented. It fails the crate by name and kills the process after GRACE (1 s).
from: ident/history.md (A process a test left), ident/why.md (leaks_named)

## Q7
answer: Command::output returns only once every holder of the pipes has closed them. A process a test left holding a pipe kept the gate's test phase waiting. The binary exited at about 2.0 s and its pipe ended at about 5.2 s, a leak cost of about 3.1 s. Reading on threads and stopping at the exit, with a 250 ms drain, cuts that to about a tenth. A holder must be found twice, 50 ms apart, because a child between its fork and its exec briefly holds copied descriptors. The kernel drops them a moment after naming the new program, far less than 50 ms. Without the double look, a real late reader's tail was cut (red 3 of 3 with the window forced).
from: ident/why.md (pipes_drained), ident/history.md

## Q8
answer: 451 T336's line offered two cures for a build the pre-warm cut. One was ending the pre-warm at a compile unit's boundary. The other was giving the pre-warm its own incremental directory. Against these were weighed a heal in the test build itself, then a heal dropping directories without cargo's lock, a heal waiting on the lock without a bound, and a bounded wait. The pre-warm's own incremental directory was rejected: CARGO_INCREMENTAL=0 was priced at 36.2 s to build, and the real build after it still compiled 12.2 s against 0.08 s. The first cure was taken in the pre-warm, beside a bounded-wait heal for builds killed any other way. The files say a rustc killed mid-write leaves a crate's incremental session mixed. They do not say why every directory of the named crate is dropped and not only the one holding the named unit. The heal builds once more and never a third time. The files give no further reason for "only once".
from: ident/history.md (A link heal's lock), ident/why.md (heal_lock_bounded)

## Q9
answer: What was built was `-Z unstable-options --report-time` on the built test binary alone (commit f2c03eff6f). Its per-test times go on the end of the slow run's record, slowest first, cut at CAP once more. A crate's `cargo test` is given no times. JSON was turned down because the checks' summary line, `only::judge` and a red crate's shown output read libtest's human output, which JSON replaces. --logfile beside -q was turned down because libtest writes a deprecation line to stderr on every run. Cargo test, with RUSTC_BOOTSTRAP=1 in cargo's environment, was turned down because on a scratch crate it rebuilt five crates, and the next plain run two again.
from: ident/history.md (A slow run's record)

## Q10
answer: cannot tell why the ceiling kills or why it is 15 minutes. The files only say the ceiling is 461 T107, in the same code, named by no rule and filed as 485 T84. For the 30 s, AFTER sits past the 12.3 s of the unreproduced runs and short of the slow runs (61 to 102 s). It is a GUESS.
from: ident/history.md, ident/why.md

## Q11
answer: The reopening trigger on the alive/ records is already passed. There were 154 records on 2026-12-15 alone, past the limit of 50 in the span back to 2026-12-13, and 485 T85 is its reopening. KEEP (50) was sized on slow runs being rare, which this measurement contradicts: alive/ held 50 records spanning 2.5 hours. 20 of them were past 64 KiB (485 T86). Under-load shows no trigger: none of the 45 runs fell in the last 50 landed tasks (0 of 50). Also open are the test run's ceiling (461 T107), named by no rule (485 T84), and the pre-warm's rule, which no ident owns yet (485 T93). Every limit is a GUESS. Several whys are said to have no source: why every crate's tests are recorded, why the coverage wait reuses LOCK_S, and why the rule stops at the helper.
from: ident/history.md (485 T67 entry), ident/why.md, ident/ident.json
