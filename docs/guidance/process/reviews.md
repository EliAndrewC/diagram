# Invoking a review agent

**Load this file when:** You are about to launch a review check - `glyph-check`, `settlement-review`, `fix-check`, `building-review`, `size-audit` - or a feature asks which one is owed.

The repository's review process; the short always-on version is in the root [`CLAUDE.md`](../../../CLAUDE.md).

## WHICH review is owed: its OCCASION (feature 294, GM 2026-10-01)

A review check is owed only on the occasion its answer can change - never because an engine change moved a manifest. The GM:
*"as the number of settlements that we have in our pool grows ... This will become quickly untenable"*, and of the glyph
review, *"something that would be run only when a new element is added to the map and then not run it other times"* - *"a
category of thing"*. `l7r-gate reviews owed` (`rust/gate/crates/reviews/src/reviews/owed.rs`, feature 449 T89) is the one answer, asked by `make verify`, the pair guard and `review-gate.sh`:

| check | owed when | looks at |
|---|---|---|
| `glyph-check` | an element new to a map or sheet, whatever its mark (detected from `ink_classes` / `data-kind`; a hamlet's `ink_classes` its Rust drawing's, `<name>.driver.json`, read only where the cache serves it as current, 449 T230, and a generated compound's `data-kind`s likewise, 449 T231 - else a problem line names `make map`; a push whose delta touches an engine path first redraws, by `make map`, each live hamlet or generated compound whose drawing the cache does not serve as current - `reviews owed --undrawn` - and refuses where that redraw fails); a glyph redrawn or an element re-placed by substantially different rules (declared: `glyph-redrawn:`, `placement-changed:` - the GM's tannery); a glyph the Rust hamlet driver's or the Mode A compound engine's drawing code redraws (detected from the change: each element its changed code names, on the first map drawing it, else every drawing map's whole legend - `owed/redrawn.rs`, 449 T237). DUE on the feature's hour, all owed units together, or at landing (below) | that element, on one map where it stands |
| `settlement-review` | a map new to the pool (detected: its folder not at the base, whatever its files hold, unless git's rename detection over the delta finds its spec moved with it from a folder the delta removed - 449 T233); a new settlement form or tier (declared: `new-form:`, `new-tier:`); at the port switch's throw back, every pool hamlet the port moved (feature 444 FR-019, deferred by FR-023: no delta detects it for a hamlet already in the pool, so each push at rust-only keeps a row open for each live hamlet in `docs/records/deferred-reviews.jsonl`, 449 T233) | the whole map: does it read as a distinct place, its declared economy, a new tier's fabric |
| `fix-check` | a feature closing a defect the GM reported by eye (declared: `gm-fix: <map> - <the complaint>`) | the GM's complaint, at fit zoom first |
| `building-review` | a sheet new to the pool (detected); a layout revised or a new program (declared: `layout-revised:`, `new-program:`) | the sheet's layout, program and coherence |
| `message-check` | a guard message whose wording is new or changed - a refusal, block or notice a guard suite renders whose content key `docs/records/guard-messages.tsv` holds no verdict for, which `make hooks-test` fails on (`make guard-messages` names them) - feature 451 T170; Sonnet, one dispatch over the bundle's every unit | the message as rendered, its length against its kind's budget and the recorded wordings it may have replaced (`make guard-messages BUNDLE=1`): FIDELITY (the fix command and escape in full, a list's count, first row and the command for the rest) and BREVITY; the verdict recorded by key (`make guard-messages KEY= VERDICT= BY=`) |
| `work-budget` | MODE BUDGET at a stage's first budget (`make budget-set` refuses without its SOUND); MODE AUDIT at a feature-444 phase's landing (its checklist's box 7) - feature 443 | the derivation, blind to today's code and counts; then the landed code against its counters (`make work-budget-bundle`, `docs/guidance/process/work-budget-rubric.md`) |
| `size-audit` | a sized kind new to a sheet (detected); a new program (declared) | that kind's real size, then a band the registry holds |

**A hand-drawn map awaiting conversion owes nothing.** The GM, 2026-10-01: *"All hand-drawn maps should be excempted from
settlement reviews because they will be converted to being scripted later. Hand-drawn diagrams of magistracies and country
shrines and later things which will never be scripted (by design) should still get setlement review."* A Mode B map in
`legacy-hand-authored-pool/` is skipped by every occasion (`Folder::exempt` in `rust/gate/crates/reviews/src/reviews/owed.rs`); a Mode A sheet keeps its review wherever it
lives.

**The declaration.** Every feature that touches drawing or placement code carries an `## Occasions` section in its `tasks.md`,
one `- <occasion>: <argument>` line each, or `- none: <why>` - whether a change is substantial is the feature's call to
DECLARE; a delta that touches drawing or placement code is refused at push (`review-gate.sh`) until a declaration answers THAT
delta: a line naming the task the landing holds (the tree's started task, `make task-start`, not ticked on main - `- none: T238 -
<why>`, `- placement-changed: <element> on <map> - T238: <why>`, or a trailing `(... T238)`: the task the line's OWN, a mere
mention inside another task's line answering nothing; a line already on main naming it counts), or a commit's `Occasion:`
line owing a review someone can run. A section naming only other tasks, or another feature's, answers nothing (449 T238 round 2: before, any section did). The placement code
is the Rust stages too - `rust/phases/src/` outside the driver and `rust/mode_a/src/compound/` beside its marks, a change to any
non-test item - and any change of the engines' drawing code that redraws no element (a stage function in the driver, a roll's line
handing the stages their ground), as the deleted Python's placement code was (449 T238, `owed/redrawn/placed.rs`); a comment, a test,
a type or a file only moved is no change, and a change that redraws an element owes its glyph-check from the change and asks nothing.
A `tasks.md` line that names no element, map, sheet or reason (`- placement-changed: - on kuwabata`), a map or sheet the pool does
not hold (`- glyph-redrawn: well on nowhere`, refused naming the pool's closest names), or no known occasion, is refused with its form,
never turned into a unit nobody can run; so is a glyph line naming an element its map's CURRENT drawing does not hold, refused after
the gate redraws the maps not current (`reviews owed --check-drawn`, naming the map's closest drawn kinds; a map still not current is
left, the element maybe new to it), and there a commit `Occasion:` line naming such an element answers nothing, so placement code
only such lines declared is refused as undeclared; a commit's `Occasion:` line so formed owes nothing, answers nothing and is a problem
line, never refused, since a commit message cannot be rewritten (449 T238). A TWEAK -
a change done directly, with no spec-kit feature - declares in its commit message instead, one `Occasion: <occasion>: <argument>`
line (GM 2026-10-01, the household shrine's torii); and a landed feature's section is not read again once every task is ticked; a feature that lands batch by batch owes only the lines its batch added, a line already on main having been judged at its push (feature 374 batch 4). The research
behind the table is `specs/294-settlement-review-rethink/research.md` R1: every check of the three contracts sorted by what it
needs and when its answer changes, and what a placer or a test now holds instead.

**The shape, enforced** (the pair guard): one owed UNIT per agent (`<check>:<subject>`), each dispatched from the prompt file
`make verify T=<task(s)>` writes (`.git/review-snapshot/<unit>/dispatch.md`, with its `UNIT:` line); dispatched once the gate is GREEN for the
content - the REVIEW TREE's gate (feature 451 T164): the gate and the snapshot build in the review tree `/diagram/.worktrees/review`, set to a temporary
commit of the bundle's own files on HEAD (`scripts/gates/review-tree.sh`), and each unit's gate, verdict key and content key are its
snapshot's (`tree.json`, `reviews/prereq/tree.rs`), so another builder's edit to the tree `make verify` ran in neither blocks nor voids it (a review beside a running gate is refused - a gate going red mid-review cost ~36 NOT-REVIEWABLE runs, research R0); at
most two rounds per unit per feature (one review and one fix-verification; a third waits for the round arbiter's ruling - feature 375, the GM's-words waiver retired by feature 379);
the stop hook holds the turn while an owed unit has no dispatch, run or record. An engine change that moves things under rules
already judged owes nothing and gets no report - the GM looks at the map.

**A nitpick fixed on the sheet owes a round of its edit alone** (451 T199, the GM 2026-11-23: *"make only the smallest possible
changes perhaps with some kind of adversarial subagent review process"*). A building-review verdict whose sheet hashes as reviewed and
whose open findings are only nitpick, outside or confirmation STANDS: `make verify` names it answered. A sheet edit that fixed ONLY
nitpicks moves the hash, so after `make verify` the builder runs `make review-fixed UNIT=<unit> FINDING="<ids>"`: refused if a named
finding is not a nitpick or an error or questionable one is open (not left by `make review-accept`), it writes a change-scoped prompt
(`.git/review-scoped/<unit>/prompt.md`: the edit's lines before and after, as T189's later rounds are handed them, against the sheet the
verdict's review read, kept beside it). One building-review dispatched on it judges adversarially only whether the edit did more than
the named fixes or made anything wrong, and records `make review-verdict ... SCOPE=change`; a clean one (PASS, findings all minor, gate
not red) carries the verdict to the sheet as edited, for `make verify`, the checkpoint and the push's review gate alike
(`reviews/prereq/scoped.rs`). Anything else owes the full round.

**A glyph check runs on the feature's hour** (feature 375 amendment 9, the GM 2026-10-12: *"run periodically rather than every
time a map changes ... every feature which takes longer than 1 hour to implement is 'due' to run it once after every hour and
the address findings all at once"*). Its units are found as above but are DUE only when an hour of the feature's time has passed
- from the feature's first event in its event log (`l7r-events/` under `/diagram/.git`, which every tree shares) or its most recent reopening, whichever is later (375 amendment 10: the
GM did not want a reopened feature's first check due at once), and from each batch it opens - and then every owed glyph unit is due together and
stays due until dispatched (one per agent; 4 or more go as one `check-wave` workflow, which wakes the session once - 383 amendment 7;
`agent_prefix_hooks.rs` refuses a 4th hand launch within ten seconds); fix their findings together, and what a fix re-owes waits for the
next hour. A change with no live feature (none named, or the named one closed) owes its glyph units at landing: the push
(`review-gate.sh`) asks every owed unit, and its refusal marks the work landing so the dispatch it asks for is due. `make verify`
names the glyph units waiting and when they come due; the pair guard refuses an early glyph dispatch (`GLYPH_DUE_OK="<why>"`).
The other checks are owed on their occasion, as the table says.

**The hourly checkpoint** (feature 383, the GM 2026-10-12: *"for longer running features, we will have a set of checks that we
do, which previously was only the glyph check ... but now will be the glyph check and also this sanity check"*). The glyph
clock is the feature's checkpoint. When its hour is up, `make tick` refuses until `make step-back` has opened the checkpoint
and the round arbiter has ruled on its step-back bundle (a loop, packing against an unresearched number, a slow step or a
misfiring guard, something for the GM - `.claude/agents/round-arbiter.md`, "An hour trigger"), and every review unit owed at
that moment has been dispatched (`make verify` writes one prompt per unit). No escape. A review is never asked at a gate's
start or held at a turn's end: since feature 383 it comes due at the checkpoint or at the landing (`review-gate.sh`), the
one place the delta against main is the thing about to land. **Suspended, not removed** (feature 405 T43, the GM 2026-10-21:
*"let's suspend but not remove the hourly step-back"*): while `docs/settings/step-back.json` reads `off` the hour comes due for nothing
and its units come due at the landing; `make step-back-on REASON=` resumes it. The tripwire rulings are unaffected.

**The ledger measures it.** Every pass is a row of the ledger's measured table - the check, each finding's class, whether the
author had missed it, and the run's cost from `make review-cost AGENT=<id>`; `make review-census` totals them per check, so a
check that never finds anything is a number. The row is OWED (feature 371): every return of a check is logged with its cost
cells, a commit is told which passes have no row (`make ledger-owed` prints each row to add, its judgment cells `?`), and the
push refuses until each has one (`LEDGER_ROWS_OK="<reason>"`). A resumed agent's `make review-cost` prints a line per return,
one row each. A recorded plan review's row is the landing's own: `make land`, `make land-tooling` and the push each write it
(`--write-plan-reviews`), so `make ledger-owed WRITE=` refuses it, as a row written first in the coordinator's tree is written twice by a
landing alone (451 T105).

## Invoking a review agent: launch it EARLY, in the background, and never wait on it

Launch an owed check the moment its gate is green - BEFORE your own visual pass, the docs and the commit: everything you do
while it runs is free (measured 2026-08-08: one `settlement-review` was 22% of a task's wall clock, with the session idle for
almost all of it). The GM (2026-08-26): *"iterating in a way that allows me to look at something more quickly will probably
be more productive than having a built in independent reviewer, which runs multiple times on every pass."* So:

- **A review runs in the BACKGROUND, after the map is handed back** - or in parallel with a LONG gate (`make done FULL=1`, a
  CodeBuild run), never alongside `make quick` (launching a multi-minute review "in parallel" with it just serializes). A
  finding becomes a follow-up task; it never holds the result.
- **Never busy-wait on one.** Same rule as the gate: act on the completion notification.
- **Four or more of one type go as ONE workflow** (feature 383 amendment 7): each hand-launched agent wakes the session when it
  finishes, and each wake re-reads the whole context; `check-wave` wakes it once, staggers the launches itself, and is guarded
  unit by unit as hand launches are. A verify step that runs on a unit's reply is declared with the unit:
  `Workflow({name: "check-wave", args: {agentType: "quote-check", units: [{label: "0105", prompt: "Read <bundle>/MANIFEST.md
  ..."}, ...]}})` - each unit comes back as `{label, verdict, text}`; record it from `text` as from a hand launch's reply.
  Two or three stay plain Agent calls in one message.
- **Every FINDING is a row in [`docs/records/review-ledger.md`](../../records/review-ledger.md), written by the SESSION, never by the reviewer**
  (the GM: you may disagree with the reviewer, and the log must say both what was found and whether it was acted on - fixed /
  recorded-only / declined with why / MISSED-BY-REVIEWER), in the same commit that acts on the review.

## WHAT GOES TO THE GM, AND WHAT DOES NOT (GM 2026-09-12)

The reviewers work. What failed on feature 227 was the step AFTER them: three of its findings went to
the GM as judgment calls, and all three came back as corrections. The GM's own diagnosis is the rule:
*"I'm trying to figure out why you keep escalating things to me that when I look at them don't seem
like problems because it might be that I simply do not understand why they are problems. And, thus,
I'm concerned that I will be ignoring something bad."* That last sentence is the real cost - an
escalation that is not a problem teaches the GM to doubt their own reading of the ones that are.

**The rule this broke already existed, in two places.** The agent's own output contract says
QUESTIONABLE means *"it needs a RESEARCH PASS - never 'a GM ruling'"*, and constitution XII says a
reviewer writing "this wants a one-line ruling" has identified a QUESTION, not delegated one. A
QUESTIONABLE item is the session's to settle. Forwarding one is skipping the work.

So before any finding reaches the GM, it passes three tests, in order:

1. **Which norm does it violate, named and located?** A constant, a check, a research heading, a
   ruling in the notes. No norm means no finding: the thing in front of you is how the map is, not
   something wrong with it. Two of 227's three failed here - a board measured against a scoring
   radius no rule uses as a bar, and a house-to-field distance against a maximum that does not exist.
2. **Did you run the research pass, and is the record genuinely silent?** Not "could the GM rule on
   this" - *has the record been asked*. One of 227's three had already been answered by a measurement
   taken an hour earlier on an older layout, and re-running it on the shipped map closed it.
3. **Does the GM's answer change what ships?** A number trending toward a bar it has not reached is a
   line in the map's notes, not a question. "Worth knowing" is not an escalation.

What IS the GM's: a genuine fork where the record supports two forms and the choice is taste or
canon; a cost they alone can price; and the acceptance of a finished thing. Put those up plainly, say
what you recommend, and say what you measured to get there.

**Record the misses in the ledger** (`docs/records/review-ledger.md`), which gained a column for exactly this,
so the escalation rate is a total rather than a feeling.

## A finding OUTSIDE the delta is still yours to fix

Constitution **Principle XIV** (GM 2026-08-17). An independent reviewer pointed at a DELTA reliably
turns up defects that have nothing to do with it - that is the reviewer working, not the reviewer
overreaching - and the answer is to FIX them in the work at hand, not to ledger them for a pass that
never comes. The only exception is a fix that would be an architectural change (a stage reordering, a
new subsystem, a placement engine rewritten); defer that WITH its measurement, its mechanism and an
implementation sketch, which is a deliverable rather than a shrug.

A finding is a defect only where it is a WRONG OUTCOME - a map that reads wrong, a research finding contradicted, a check or tool
that answers wrongly - never a difference from what was expected, from the Python or from a convention's wording (constitution
XIV v2.36.0, feature 449 T196). Before any fix, name what a reader of the map would see differently; a found-and-left item is
filed only with that effect or the finding it breaks.

Do not reach for Principle XIII's "pre-existing failures stay ledgered" here. That clause is about
what BLOCKS a push, not about what you owe a defect you have seen.

Worked example, the paddy size floor (2026-08-17). Three `settlement-review` findings arrived that
had nothing to do with basin size: lane frontage regressed past the 94 ft threshold `homesteads.py`
records as its own diagnosed defect, the three shared byres collapsed onto three farmsteads
(median nearest-byre 373 ft), and a windbreak was clipped with 23 clumps drawn wholly off-canvas.
All three were fixed in that feature - 106/59/65/77 ft lane medians, byre median 107 ft, zero
off-canvas clumps - and the *first* attempt at the lane fix (a relaxation ladder) is recorded at the
point of change as having measurably done nothing, because a fix that fails is worth as much to the
next reader as the one that works.

## No review is held at a turn's end (feature 383)

The pair guard's stop branch - a turn could not end on a green gate with an owed review undispatched - and the gate's
`PAIR_OK` waiver it read are retired: a review comes due at the hourly checkpoint or at the landing. `pair-hooks.sh stop`
stays a no-op for a session whose settings predate the change.

## `impl-drift` is owed by the claims index, not by an occasion (feature 316)

`impl-drift` judges the engine's and the Mode A procedures' research claims against the questions they cite. It is not a map
review: it is owed when `make claims-owed` names a claim (new, its code changed, or its question's findings moved), and the push
(`scripts/gates/claims-gate.sh`) holds it. One bundle per file or per batch (`make claims-bundle MODULE=<file>`), the reply recorded
with `make claims-checked BUNDLE=<dir> REPLY=<file>` (its listed notes kept in the `noted.jsonl` of the feature whose claims the
round checks, 477 T36: `F=` where given, else the one the bundle's MANIFEST names - `make claims-bundle F=`, never the active
feature - a reply listing notes refused where neither names one, 477 T43), a row of the ledger's measured table per pass as for
any check. A DRIFTED line
names its fix, `fix: claim` or `fix: code`, with its effect; `claims-checked` refuses one without it (feature 449 T196).
