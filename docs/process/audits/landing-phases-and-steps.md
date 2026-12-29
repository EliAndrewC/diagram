---
kind: adopted
title: make land's phases, first-pass refusals and called scripts
for: a landing runs its cheap refusals first and together, then the gate, the claims round, the push and the after-push steps, and stops at the first that fails
measured: unmeasured
first-audit: each phase's Phase-line minutes and each refusal's firings over thirty days of landings
measurement: the landing's phases are timed into its Phase lines; in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed) the lane's batch runs took 158.2 min and the correctness tier 781.9 min on the landings' side, with 11.9 min of it blocking; no phase or refusal is measured apart
command: make land F= T= NOTE= (in the lane's tree); make task-time SINCE=24h (the second tier's table)
falsifier: a refusal that never fires in ninety days, or a phase whose time grows past the gate's own
threshold: zero firings in ninety days for a refusal, or the cheap phase past 10% of a landing's time (GUESS)
cost: the landings' side of make task-time: `landing` 1.8 min, `the lane's batch runs` 158.2 min, in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed)
last-audited: never
cadence-days: 60
covers: landing script scripts/gates/work-range.sh
covers: landing phase cheap
covers: landing phase gate
covers: landing phase claims
covers: landing phase push
covers: landing phase after-push
covers: landing phase carry
covers: landing phase cohort
covers: landing refusal land/cheap.rs #1
covers: landing refusal land/cheap.rs #2
covers: landing refusal land/cheap.rs #3
covers: landing refusal land/cheap.rs #4
covers: landing refusal land/cheap.rs #5
covers: landing refusal land/cheap.rs #6
covers: landing script scripts/gates/karo-gate.sh
covers: landing script scripts/git-askpass-token.sh
covers: landing script scripts/hooks/karo-guard.sh
covers: landing script scripts/hooks/lib/guardlog.sh
covers: landing script scripts/land-tooling.sh
covers: landing script scripts/sync-with-main.sh
covers: landing script scripts/gates/claims-gate.sh
covers: landing script scripts/gates/cohort-gate.sh
covers: landing script scripts/gates/entry-gate.sh
covers: landing script scripts/gates/plan-gate.sh
covers: landing script scripts/gates/review-gate.sh
covers: landing script scripts/hooks/lib/lld-path.sh
covers: landing script scripts/take-tip.sh
covers: landing script scripts/hooks/lib/tool-source.sh
covers: landing script scripts/hooks/lib/tool-refresh.sh
covers: landing script scripts/hooks/lib/tool-command.sh
covers: landing script scripts/hooks/karo-kept.sh
covers: landing script scripts/hooks/lib/build-slot.sh
covers: landing script scripts/hooks/lib/tool-store.sh
covers: landing gate claims-gate.sh
covers: landing gate entry-gate.sh
covers: landing gate plan-gate.sh
covers: landing gate review-gate.sh
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. The refusals are counted by `stops.push(` in rust/gate/crates/land_run/src/cheap.rs (detect.rs's REFUSALS), so #1 to #6 are, in file order: the stale coverage-exempt and the push refusal of the early path, then the first pass's coverage-exempt, writer, ledger and held refusals (#7 to #9 are other entries'). A number moves when a refusal is added above it; the entry follows the count, not the line.

474 T13 (451 T290), 2026-12-02: the eight scripts the push reaches through its `gates=(...)` loop, its own directory (`$(dirname ...)`) or another called script - read by the check since T13 - are covered here with the six above; `make audits` BACKFILL stayed at 6.

S1778, 2026-12-25: every landing run of 2026-11-28 to 12-01 and of 2026-12-18 to 12-22 split by step (`specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1778-landing-runs/results.md`). The cheap phase is past its threshold: 33% of the runs' minutes, tool builds inside it, against 8% a month before. **Adopted**: a mend for each of its two parts and for the lint. The landing building its own tools, the commonest cause of the longer runs, went with 49f94c5abc but for the map engine (S1416); the first pass itself, which grows with the batch, is S1782; the lint, which ends last in most runs and so meets the line that reopens 468 T231, is S1781. **Reopens**: a landing run, once validation is back on, that still builds the gate or the guard for a minute or more.

S1782, 2026-12-25: the first pass timed check by check over a batch of nine features, old and new code by turns (`specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1782-first-pass/results.md`). The ask for carried claims findings ran once for each feature and read every claim each time, 37 and 83 s a pass, though the claims switch at `report` lets none be filed. **Adopted**: the batch's asks end at the first that passes, and a refused one, at `report` or for a feature the findings do not go into, reads no claim; and a landing writes a `pass:<name>` line for each check of its first pass, as a hand-in does. **Not shown**: the whole pass faster, since the review gate varied by more than the gain. **Left**: 45 of the 54 s each feature cost in the landings of 2026-12-18 to 12-22, which nothing timed (S1820), and the review gate's repeated asks (S1819). **Reopens**: a landing whose `pass:records:carries` line is over 1 s while the switch stands at `report`.

S1812, 2026-12-25: why validation's lint took 14.3 s a crate with its waits taken out (`specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1812-lint-seconds/results.md`). It is the machine's load: 528 of 604 green lints compiled their own crate alone, a lint took its crate's quick time, 6.6 s, while the processor was free and nothing stalled, and 76% of the seconds over that fell while memory stalled. **Turned down**: a change to the lint's passes. **Left**: what stalls the machine is S1804's, how far builders yield the processor S1329's. **Reopens**: over validation's first 20 runs once it is back on (a GUESS), lints with the processor free and nothing stalled taking more than 1.5 times their crate's quick time (a GUESS; it was 1.04).

S1819, 2026-12-25: the review gate timed over 58 owed units, old and new code by turns (`specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1819-review-gate/results.md`). It asked for the whole list of owed units again for one fact about one unit, and started up to four programs for each. **Adopted**: one ask, `reviews owed --landing --verdicts`, that gives each unit with what it is judged by: 12 to 25 s where it was 73 to 169 s, the refusals the same. An ask that fails refuses the push: a tool too old to know the flag answered nothing, and every owed review read as none owed. Each other ask of `reviews owed` in the gate refuses on a failure too. The launcher now compares every crate a command's program calls (six commands left one out), so a tree that edits one is not handed a kept build without the edit. **Left**: `arbiter unit-ruled`, asked only of a unit whose verdict does not stand. **Reopens**: a landing that owes units and whose `pass:review-gate.sh` line is over 60 s (a GUESS); looked at on the first landing that adds a compound, or on 2027-03-25.

S2255, 2026-12-28: the four gates of `l7r-gate land` have a `landing gate` line beside their `landing script` one. The check names a gate by
its place in the list `GATES`, which it reads to its end only since 516 T09, so the older lines did not name them.
