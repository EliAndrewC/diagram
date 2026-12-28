## A hand-in's checks read its own work (2026-11-27, 461 T34, 461 T38)

- **Weighed**: a hand-in's checks reading from main, or from the commit the work is handed in onto; or the wider reading accepted
  while the lane was new (461 T34's line).
- **Rejected**: main: a hand-in could be refused for the owed record or claim of another task staged before it (the same line).
- **Rejected**: the wider reading accepted for a while: no reason is recorded.
- **Taken**: `handed_in_from_staging` for a hand-in: the base named to the checks it starts (461 T34) and to those it runs in its
  own process (461 T38).
- **Reopens**: a hand-in refused for work that is not its own.

## A builder's tree starts at `develop` (2026-11-28, 461 D18, 461 T134)

- **Weighed**: a tree started at main, at `develop`'s tip or at `staging`'s; and, for what main alone held, `develop` itself taking
  main at a handout, a handout waiting for promotion to carry it, the coordinator filing onto `develop`, or a merge of main kept
  in the tree's own base.
- **Rejected**: `staging`'s tip: fresher, but a red there would sit under every tree handed out after it
  (`docs/process/audits/start-base.md`; 461 D18 does not price it).
- **Rejected**: `develop` taking main at a handout: a second writer of `develop`, which promotion's move could then not fast-forward.
- **Rejected**: the handout's wait: every newly filed task would wait a promotion, and a red `staging` would stop every handout.
- **Rejected**: the coordinator filing onto `develop` in place of main: it moves the coordinator's workspace, another feature's
  subject (463).
- **Taken**: `starts_at_develop`, main merged into the tree's own base (given up on 2026-12-19, below), `origin` kept as a value, and the
  refusal of the two knobs that clash. Answers RN-027 with `starts_at_develop`. Answers RN-164 with `starts_at_develop`.
  Answers RN-173 with `starts_at_develop`.
- **Reopens**: hand-ins onto `staging` that conflict with work `develop` did not yet hold: one among the last 100 landed tasks, both
  GUESSES, kept in `docs/process/audits/start-base.md`.

## What only `staging` holds (2026-12-02 to 2026-12-23, 468 T49, 470 T34, 477 T17, 500 T19, 511 T22)

- **Weighed**: for a task that needs work `develop` lacks, holding it until the promotion, or starting its tree on `staging`.
- **Rejected**: every such task at `develop`: four builders of feature 467 moved their trees to `staging` by hand (468 T49's line), and one
  of feature 476 carried a copy of its sibling's helper (477 T17's line).
- **Rejected**: the wait: units of one step in one crate would each wait on the last one's promotion (477 T17's commit, `0a77324c12`).
- **Taken**: `staging_start`, its cases added one by one: a `[blocking]` line or a commit named (468 T49), a task named (470 T34), a
  sibling's crate (477 T17), a close-out's fix round (500 T19), the first of the priority (511 T22).
- **Reopens**: a builder that lays `staging`'s work into its tree by hand for a need the card's cases do not say.

## Nothing asked of main at a handout (2026-12-19, 494 T83)

- **Weighed**: main still merged into the tree's own base at a handout, or the tree at `develop`'s tip alone.
- **Rejected**: the merge: whenever main did not merge, every handout was refused until that was repaired (494 T83's line; the
  day's account is in `docs/process/POOL_TREES_KEPT_BUSY/history.md`).
- **Taken**: `starts_at_develop` as it stands.
- **Reopens**: work a builder had to redo because only main held a commit it needed.

## A filing's checks read what `staging` lacks (2026-12-23, 511 T09, 511 T27)

- **Weighed**: a filing's and a close-out's checks reading all that main lacked, or what `staging` lacks alone.
- **Rejected**: main: one filing cost 435 CPU-seconds and 505 s of clock (511 T09's commit, `c1de61d224`).
- **Taken**: `handed_in_from_staging`: with that task's other savings, a filing at 30 CPU-seconds and 28 s.
- **Reopens**: a fault that a filing let onto `staging` and only a landing's checks found.

## Everything else compared with `develop` (2026-12-24, RN-259)

- **Weighed**: each guard and check keeping the branch it named, or all asking one helper; and an unset base read as main or as
  `develop`.
- **Rejected**: each its own: the GM found work still compared with main after the rule had been agreed (his words as RN-259 names them).
- **Rejected**: an unset base read as main: a check run with none named judged everyone's work.
- **Taken**: `base_from_helper`, `landing_from_main` and `main_name_refused` (commits `5ece46810b`, `bca488f238`, `a31dc5d825`), the
  scan the session's own addition. Answers RN-259 with `main_name_refused`.
- **Reopens**: a place found comparing work with main that the scan passes.

## An ident of its own (2026-12-25, 528 T05)

- **Weighed**: which decision owns the base: `POOL_TREES_KEPT_BUSY`, `BUILDER_TREES_FROM_POOL`, `BUILDER_SCHEDULING_POLICY`,
  `LANDING_TAKES_FINISHED_WORK`, or one of its own; and one ident for where a tree starts beside another for what work is compared with.
- **Rejected**: `POOL_TREES_KEPT_BUSY`: it says that a free tree is filled, not what the tree stands on.
- **Rejected**: `BUILDER_TREES_FROM_POOL`: its reason is a warm build cache, which any base serves.
- **Rejected**: `BUILDER_SCHEDULING_POLICY`: it says which task is next; it states one case of `staging_start`, the prioritized task.
- **Rejected**: `LANDING_TAKES_FINISHED_WORK`: it says what a push may hold, and reads the base this decision gives.
- **Rejected**: two idents: both rest on main moving only at a validation, and to change the branch in one is to weigh the other again.
- **Taken**: this ident, each rule as the code has it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T05-29-19Z/` - 51 source files ask the helper; the scan refuses no source and one row of its 52, out of
    date; 30 handouts were refused over main on 2026-12-19, the day the merge went, and 1,308 were made from then to 2026-12-25.
- **Reopens**: a rule on the base of work found in the code that this card does not hold.

## A light task waits for the build of its command (2026-12-25, S1630)

- **Weighed**: holding every wait until `develop` has it; a form by which a filing says that its work runs the command; giving a light tree a
  build; and holding light work alone, read from the waits it states already.
- **Taken**: `light_waits_for_build`, the last. S1566 was started on 2026-12-25 right after the hand-in of the command it waited for, S1522's,
  never got it, and left its 57 moves to a second task.
- **Rejected**: every wait held: a Rust builder's tree builds the command from `staging`, so its task would lose the time for nothing.
- **Rejected**: a form in the filing: `waits-on:` and a kind that compiles nothing say it already.
- **Rejected**: a build for the light tree: one build of the tools serves everyone (`scripts/hooks/lib/tool-source.sh`).
- **Taken**: the build asked and not the branch: S1629 was refused the command at 21:16Z, `develop` holding it since 21:13Z, and ran it at 21:21Z.
- **Reopens**: a light task held for long by a wait that needs no command.

## A task's own build half (2026-12-26, S1881)

- **Weighed**: a closing half whose build half `staging` alone holds, S1717 having put a build half's commit there at its hand-in.
- **Taken**: one more case of `staging_start`, read from the subject of the task's own hand-in. 529 T01's closing half was started at `develop`
  at 2:07 AM ET, four minutes after its build half's hand-in, with none of its code, and fetched it by `ONTO_STAGING=1`.
- **Rejected**: the closing half held until the promotion: it is ranked first so that a half-built task ends soon.
- **Rejected**: the task's branch read too: a tree released with no hand-in may leave it at the commit it started from.
- **Reopens**: a closing half that lacks its build half's code, or a repair of it, in its tree.

## No crate read from a queue entry (2026-12-26, S1872)

- **Weighed**: a tree started at `staging`'s tip where a task's queue entry named a crate its feature's unpromoted work had changed
  (477 T17), against the task's own line and its brief alone.
- **Rejected**: the entry's crates: no task has had an entry since S1534, so the case never arose.
- **Taken**: `staging_start` without it. A task that builds on such work names its task or its commit.
- **Reopens**: a hand-in in conflict with its own feature's work on `staging` in the same crate, on more than 2 of the last 50 landed
  tasks (a GUESS).

## A place on the priority alone starts nothing at `staging` (2026-12-26, S2048)

- **Weighed**: a further attempt after S2034, S2045, 511 T22, not enough because the rule was too loose: S2034 stopped one of the ways a tree is moved
  onto `staging`'s newer text before it compiles, and left this one; S2045 keeps
  `develop`'s libraries in the cache, not `staging`'s; 511 T22 let a first name start at `staging` wherever its line stood.
- **Rejected**: the case dropped whole: a filing that `develop` cannot take at once would again hold a prioritized task until the promotion.
- **Rejected**: the case kept for a line that names a make target `staging` alone holds: such a line can name the task that built it, or its
  brief say `WAITS=`, and either starts it there.
- **Taken**: `staging_start` asks of a first name that `develop` lack its line. Filings under `specs/` alone reach `develop` at once
  (`FILING_STRAIGHT_TO_DEVELOP`), so from 17:00Z to 21:35Z 9 of 10 such starts had their line there, 6 of them with no other need of `staging`;
  S1419 compiled 23 libraries, 456 s, for it.
- **Measurements**: `measurements/2026-12-26/standalone-s2048-prioritized-starts/results.md`.
- **Reopens**: a prioritized task held for a promotion, or one whose builder laid `staging`'s work into its tree by hand.

## The way back to main as a tree's start goes (2026-12-27, S1774)

- **Weighed**: a further attempt after 461 T134, 464 T05 and 503 T104, not enough because the first two kept `origin` and a way back with
  no time set for them to go, and the third ran in a tree that compiles nothing: the setting `start-base` kept, or taken out with the way
  not chosen.
- **Rejected**: kept: it had stood at `develop` since 2026-11-29 with no return, and every handout asked it.
- **Taken**: `starts_at_develop` with no setting; `make tiers-staged` and `make tiers-origin`, which set it with `hand-in-base`, go too.
  The setting's own reason, author and date stand in `docs/process/audits/start-base.md`.
- **Reopens**: as the start itself does (2026-11-28, above); the way back is then built again.

## No setting for where a hand-in goes (2026-12-27, S1776)

- **Weighed**: a further attempt after 461 T134, 464 T05, 503 T104 and S1774, not enough because the first two kept `origin` as a value with no
  time set for it to go, the third ran in a tree that compiles nothing, and S1774 took out the start's setting alone and left the refusal
  of this one's `origin` in its place.
- **Rejected**: the setting kept beside its refusal: a choice whose other values are refused or unused is no choice, and the code asked it at every
  hand-in, handout, filing and Stop.
- **Taken**: `starts_at_develop` with the hand-in onto `staging` a fact of the code. The setting's row stays in
  `switches.json`, read by the shell launchers alone, and in `knobs.json` with `staged` its one value, until S2147 takes both.
- **Reopens**: as the start itself does (2026-11-28, above).

## The scripts ask no setting for where a hand-in goes (2026-12-27, S2147)

- **Weighed**: a further attempt after S1774, 503 T104 and S1776, not enough because S1774 took out the twin setting alone, 503 T104 ran in a
  tree that compiles nothing, and S1776 took the Rust code and left the shell launchers' reading here.
- **Rejected**: the row deleted with its last readers: a held pool tree's older scripts still read it in the coordinator's file, and with no
  row take the shared tools' mark away, so each would build its own.
- **Taken**: `starts_at_develop`, its words unchanged: `make builder-done` always runs the coordinator's launcher, and the tools come from
  `develop` wherever one stands. S2158 deletes the row once no held tree began before this landed.
- **Reopens**: as the start itself does (2026-11-28, above).

## The setting's row itself goes (2026-12-27, S2158)

- **Weighed**: a further attempt after S1774, 503 T104, S1776 and S2147, not enough because each left the row for a stated reason, the last that
  held trees still ran scripts that read it.
- **Rejected**: a wait until every tree of the pool holds S2147: a free tree is moved to a new start before anything runs in it, and the lane's
  tree is put on its batch's base before its landing runs.
- **Taken**: `starts_at_develop`, its words unchanged: the row goes from `switches.json` and `knobs.json`, and with it the test that kept it there.
- **Reopens**: as the start itself does (2026-11-28, above).

## The live pages stop naming the setting (2026-12-27, S2148)

- **Weighed**: a further attempt after S1774, 503 T104, S1776, S2147 and S2158, not enough because each left the pages to this task, which waited until
  the row was gone. Each page saying what the hand-in does, against a note on each that the setting is finished.
- **Rejected**: the notes: a reader would still meet a choice nobody can make. The names in histories, audits, measurements and dated figures stay.
- **Taken**: `starts_at_develop`, its words unchanged. Where a page told the way not chosen, it says when that way is still met: a push to main the GM
  asked for, or a repository with no `develop`.
- **Reopens**: as the start itself does (2026-11-28, above).

## Why a tree starts at `staging` is kept (2026-12-27, S2215)

- **Weighed**: a further attempt after S2034 and S2048, not enough because each closed one case and the others were never counted: from S2048's landing to
  2026-12-27T17:43Z, 66 of 183 trees started at `staging`, 54 minutes of compiling. The brief a runner sends leaves out the line that says why.
- **Rejected**: the case of a line that names a task narrowed now: 7 of its 17 starts changed a file of the hand-in named and 10 did not, and 37 of 61 starts
  show no case at all, so the one that costs most is not known.
- **Taken**: `staging_start` stands as it is; the pool's log keeps each start's reason, `staging-start` with `why`. S2226 narrows the rule by a day of it.
- **Measurements**: `docs/process/RUST_BUILD_SETTINGS/measurements/2026-12-27/standalone-s2215-fill-short/results.md`.
- **Reopens**: a day of those lines, by S2226.

## The code's comments stop naming the setting (2026-12-27, S2258)

- **Weighed**: a further attempt after S1776 and S2148, not enough because S1776 took the setting's readers and left the comments beside them, and
  S2148 mended the pages alone. Each comment saying the condition its code tests, against the words deleted everywhere.
- **Rejected**: deleted everywhere: code that asks `l7r_os::work_base::tiered` still does one thing with a `staging` and another without, and a
  reader needs to know which.
- **Taken**: `starts_at_develop`, its words unchanged. A comment says "where the repository has `staging`" where the code tests it, and nothing where it
  does not. "The hand-in's base", the commit a hand-in is laid on, stays, and so do the words for a base that an old log line names.
- **Reopens**: as the start itself does (2026-11-28, above).

## A task briefed again in the tree it holds (2026-12-28, S1987)

- **Weighed**: a brief refused because `develop` lacks the task's line, asked of every brief, or not of a task whose own tree holds that line.
  S1946 and S1948 were started at `staging` on 2026-12-26 as first names of the priority, had left the first by the time their builders stopped
  at the context cap (16:10Z, 16:12Z), and were refused in the trees that held their work until the desk named a commit in their lines.
- **Rejected**: the first names kept as they stood at the start: only one of the rule's cases can end so, and a `[blocking]` mark taken off or a
  `WAITS=` left out of the second brief ends another.
- **Rejected**: every held tree passed: one that lacks the line sends its builder to work it cannot read there.
- **Rejected**: the wait on the tools' build (`light_waits_for_build`) passed too: a light tree runs the shared build wherever it started.
- **Taken**: `staging_start`, with the held tree said. The refusal for a make target that `staging` alone holds is passed by the same tree.
- **Reopens**: a stopped builder's task refused in its own tree for where a new tree would start.

## The list of files that read main put right a third time (2026-12-28, S2642)

- **Weighed**: a further attempt after 527 T65 and S162, not enough because each mended the rows of its day: a row stands apart from the
  file it speaks of, and only `make static` says it is stale.
- **Taken**: `main_name_refused` as it stands: two files that read main beside `staging` and `develop` take a row, and the row of
  `based.rs` goes, which S1776 left reading `staging` alone. The reason as a mark in the file itself, which takes the cause away, is
  S2658's.
- **Rejected**: the scan asked of each builder: S162's task ruled it out, and a stale row stops no other work.
- **Reopens**: a row found stale after S2658 has landed.

## The reasons stand as marks at the code (2026-12-28, S2658)

- **Weighed**: a further attempt after 527 T65, S162 and S2642, not enough because: other, each mended the rows of its day. The cause: a
  reason stood in a list apart from the code it speaks of. The counts are in `docs/process/GUARD_ESCAPE_STATES_REASON/history.md`.
- **Taken**: `main_name_refused` with the reason as a mark at the code, `NAMES MAIN: <why>`: above the statement or item, or in the
  comment that opens a file, or a crate's `src/lib.rs`, for all of it. The list is gone.
- **Rejected**: a mark for each file of the five crates that land on main or validate: naming main is their work, and each new function
  there would be a red for nothing.
- **Reopens**: a mark found stale by the scan after code moved whole with its comments, once.
