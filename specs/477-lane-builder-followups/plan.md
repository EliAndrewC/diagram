# Implementation Plan: the lane and builder follow-ups - what features 468 and 470 leave open, and the findings on their changes

**Branch**: none (main, in a session clone) | **Date**: 2026-12-06 | **Spec**: `spec.md`

**Input**: `request.md`; features 468's and 470's `plan.md`, whose task sections the moved tasks carry.

## Summary

A follow-ups feature (`spec.md`): the open tasks features 468 and 470 leave as they close, each moved with its plan section whole and its headings renumbered to this feature's id, nothing else changed; the review findings on their changes filed from then on; and one task of its own, T02, with its own section below (T03 withdrawn). A bare `T<n>` in a moved section means the task of that number in the feature it moved from.

## Task sections


<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t31.md`
- `plan/02-t122-to-t151.md`
- `plan/04-t312-to-t319.md`
- `plan/10-t338.md`
- `plan/11-t340-to-t339.md`
- `plan/13-t344-to-t348.md`
- `plan/14-t349.md`
- `plan/18-t350-to-t355.md`
- `plan/21-t364-to-t369.md`
- `plan/24-t374-to-t378.md`
- `plan/26-t380-to-t383.md`
- `plan/27-t384.md`
- `plan/28-t386-to-t388.md`
- `plan/30-t392.md`
- `plan/31-t396.md`
- `plan/34-t403-to-t406.md`
- `plan/41-t421-to-t425.md`
- `plan/46-t434.md`
- `plan/48-t438-to-t443.md`
- `plan/49-t445-to-t447.md`
- `plan/50-t450-to-t453.md`
- `plan/53-t456-to-t459.md`
- `plan/54-t460-to-t461.md`
- `plan/55-t462.md`
- `plan/55-t464-to-t465.md`
- `plan/56-t468-to-t470.md`
- `plan/58-t477.md`
- `plan/59-t479-to-t475.md`
- `plan/60-t459.md`
- `plan/61-t461-to-t440.md`
- `plan/62-t464-to-t480.md`
- `plan/63-t453-to-t482.md`
- `plan/64-t484-to-t486.md`
- `plan/65-t487-to-t491.md`
- `plan/66-t483.md`
- `plan/67-t485-to-t492.md`
- `plan/68-t493.md`
- `plan/69-t496-to-t499.md`
- `plan/70-t500-to-t476.md`
- `plan/71-t495-to-t501.md`
- `plan/72-t503-to-t502.md`
- `plan/73-t494.md`
- `plan/74-t504-to-t507.md`
- `plan/75-t506-to-t508.md`
- `plan/76-t509-to-t510.md`
- `plan/77-t511.md`
- `plan/78-t512.md`
- `plan/79-t513.md`
- `plan/80-t488-repair-r514.md`
- `plan/81-t514-to-t515.md`
- `plan/82-t518.md`
- `plan/83-t521-to-t523.md`
- `plan/84-t522.md`
- `plan/85-t525-to-t527.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T527 to T527 moved to plan-done.md, 2026-12-14 (feature 375 FR-044) -->

### T531 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T531 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: T533 to T534 moved to plan-done.md, 2026-12-14 (feature 375 FR-044) -->
### T536 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T536 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T534 (a page-session queue's record units closed by the round arbiter's rulings are never recorded as answered at the queue's end, so the lane's RECORD GATE refuses the next batch on them: 487's queue 1, 4 units, and queue 2, 22 units, each recorded by hand from the rulings, 2026-12-14)

- **Approach**: a new answer mode of the gate's `record record-owed`, `--ruled-since <epoch>` (`rust/gate/crates/owed/src/record/owed/ruled.rs`), and the page-session runner's queue end runs it in the tree before its filing (`rust/gate/crates/pages/src/runner/work.rs`'s `ruled`, a `ruled rc=<code>` line of the run log before `filed`). It reads each ruling the common directory's `arbiter-ruled.jsonl` notes at or after the queue's start, from its feature's `arbiter.jsonl` in the tree and the coordinator's tree (`l7r_shared::checks::arbiter::rulings_at`, where a ruling is recorded whatever tree asked). An ACCEPT closes: a round's ruling, its `<check>|q:<NNNN>` round; an ask's, each `round:<check>|q:<NNNN>@<n>` its asked words name in full. A unit of that check and question is answered as `make record-checked REASON=` answers one (`answers::answer` with the subjects as `KIND=`, the reason written to the bypass log, its result `closed by the round arbiter's <trigger> (accept)`) only where all three hold: it is still owed; the ruled round read it - the latest batch of dispatches of that check on that question between the queue's start and the ruling, from the common directory's dispatch log `checks-open.json` (each dispatch's `owed` units and time), a batch being dispatches each within 600 s of the next (`ROUND_GAP_S`, a GUESS); and its fingerprint now is the one it held at the last commit at or before the ruling (`owed.rs`'s `fingerprints_at`: the record family's units and the translation pairs read at that commit), so a later edit of its own block owes its checks again while an edit of another block does not. Any other unit of the ruled check and question is said on the `ruled` line with why and left owed. Measured: red-first, 3 of 3 new owed tests failed on the old code (`unrecognized arguments: --ruled-since`), 2026-12-14, `make rust-test ONLY=record::owed::tests::ruled`; after, `make builder-checks` over owed and pages clean.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| ruled.rs + the runner's call | n/a: tooling, no map | n/a | none | n/a |

### T534 Approach (checklist part A)

1. **The goal, in the world.** A page-session queue ends with every unit its own round-arbiter ACCEPTs closed recorded as answered, so the lane's RECORD GATE does not refuse the next batch on them and nobody records them by hand; a unit no ruling closed stays owed.
2. **The constraints.** The task line (record every unit an ACCEPT or continue closed, as `make record-checked REASON=ask:...` does); the rulings' own conditions: "A later edit to either block owes its checks again" (ask:487-source-reader-0360-cap) and "The ball-1848-tea-cultivation sentence that round 2 left unchecked is not in this unit. It is owed its own source-reader dispatch" (round:source-reader|q:0361@3).
3. **Where each comes from.** G/O: the task line, 487's `arbiter.jsonl` rows, the dispatch log, the bypass log's hand records of 2026-12-14.
4. **Do they describe the world here?** Replayed against 487's two queues, measured 2026-12-14 (a script over specs/487-money-bows-servants-trades/arbiter.jsonl's ACCEPTs, /diagram/.git/checks-open.json's dispatches and the 26 record-checked entries of the bypass log that day; queue 1 taken as 2026-12-13T12:00Z to 2026-12-14T03:00Z, queue 2 after it): the ruled rounds read all 4 of queue 1's hand-recorded units and 19 of queue 2's 22. The 3 left are quote-check 0363#doolittle-1865-social-life-1 and -1-2 and source-reader 0363#doolittle-1865-social-life-1-2, which the hand records closed under ask:487-c2-fuzhou-decades, an ask whose words name no round trigger of q:0363, so this leaves them owed and says so, measured 2026-12-14 (the replay above). The 7 of queue 2 beyond the 15 that ask:487-c2-round3-pages-tree lists are those 3 and quote-check 0362#unfootnoted, 0364#doolittle-1865-social-life-1 and 0364#perk-arithmetic and source-reader 0364#doolittle-1865-social-life-1, each in its ruled round's latest batch, measured 2026-12-14 (the replay above). source-reader:0361#ball-1848-tea-cultivation, read only in round 1 (12:53:53Z) and again after the ruling (16:16:14Z), is not in round 2's batch (15:16:57Z-15:17:26Z), so it stays owed as the ruling says, measured 2026-12-14 (the replay above). Whether each unit's text was unchanged since its ruling cannot be replayed, the trees having moved on; the edit test is per unit by fingerprint, as the rulings word it.
5. **The order.** Before the queue's filing (the filing moves the tree to `staging`'s tip; the fingerprints read the tree as the sessions left it), after its last session.
6. **The exits.** Green: the three owed tests and the runner's tests pass, `make builder-checks` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `tests/ruled.rs`: a round ACCEPT and an ask ACCEPT naming a round trigger answer the units their latest round read; a unit read only in an earlier round, a continue, a ruling before the queue and units no round read leave theirs owed and say so; a unit edited after its ruling stays owed, as does one ruled before any commit; none ruled says so; the runner's end calls `record record-owed --root <tree> --ruled-since <start>` before `land --file-pages`, under the queue's running mark.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The lane's RECORD GATE refused the next batch on units the arbiter had closed (487's queues 1 and 2), each closed by hand.

- **Decision - a continue closes nothing.** The task line says "an arbiter ACCEPT or continue closed"; a continue on a round lets that round run (`continues_of`), so the unit is answered by that round's own `record-checked`, not by the ruling. 487's queue-1 continue (`round:source-reader|q:0360@6`) closed its units only through the later ask's ACCEPT, which this reads.
- **Decision - an ask closes only the round triggers it names in full.** An ask's words are free prose; `round:<check>|q:<NNNN>@<n>` is the one form that names a round without guessing. Units an ask closes only in prose stay owed and are said (queue 2's 3 units of q:0363 above).
- **Decision - the ruled round is the latest batch of dispatches before the ruling.** The capped round re-reads what the round before it read; a unit read only in an earlier round (ball-1848) was not in it. The batch gap, 600 s, is a GUESS knob: 487's rounds were 3.5 min and 0.5 min long and 2.4 h apart.
- **Decision - the edit test is per unit, by fingerprint.** A unit is closed only where its fingerprint now equals its fingerprint at the last commit at or before the ruling; an uncommitted edit made before the ruling and committed after it reads as edited, which leaves the unit owed - the safe direction, said on the `ruled` line.

**Found and left?**
- `make file-pages` (a stopped queue's end run again by hand) does not run the rulings' answer; the same is `l7r-gate record record-owed --root <pages tree> --ruled-since <the queue's start>` by hand. Not fixed here: no queue has needed it, and the filing's door is in the land crate. Filed as T536; lands before no other task: it waits on none and none waits on it.

**Performance work?** no.

**Decided by a measurement?** yes - the round's bounds (the latest batch, not every dispatch of the queue) were decided by the 2026-12-14 replay in item 4, recorded in this section; no results file was saved.


### T534 repair r522 (the correctness tier's snapshot check-2670 ejected T534, 36d0bb24ec: its new `ruled.rs` scans a regex's `find_iter` with `.filter_map(Result::ok)`, which `regex_scans.rs`'s check refuses)

- **Approach**: `rust/gate/crates/owed/src/record/owed/ruled.rs`'s `closings` ends the `ROUND` scan of an ask's words on its first error, `.map_while(Result::ok)` in place of `.filter_map(Result::ok)` (the crate's `Result` is the standard one here), as `rust/gate/crates/checks/src/checks/documents/regex_scans.rs`'s `every_regex_is_built_unlimited_and_every_scan_ends_on_its_error` asks: an error at the regex engine's limit repeats without advancing, so the old scan could spin forever. Measured: red-first, `make rust-test CRATE=rust/gate/crates/checks ONLY=checks::documents::regex_scans` failed 1 of 2 on the old code naming `ruled.rs:78`, 2026-12-14; after, 2 of 2 passed and `make builder-checks CRATE="rust/gate/crates/checks rust/gate/crates/owed"` clean. The other `.filter_map(Result::ok)` of the owed and pages crates are over directory reads, not regex scans, and the check passes them.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| ruled.rs's scan | n/a: tooling, no map | n/a | none | n/a |

- **Decision - none.** The check prints the one fix and the repair applies it; T534's behavior is unchanged for every input the regex engine scans without error.

**Found and left?** none.

**Performance work?** no.

**Decided by a measurement?** no.

### T535 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T535 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

