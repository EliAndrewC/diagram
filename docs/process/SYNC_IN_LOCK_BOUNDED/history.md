## 2026-08-30: a stray commit in the main checkout stops the refresh (feature 169 FR-005; feature 130 FR-030)

- **Weighed**: feature 130 had the refresh stop where it could not fast-forward. A checkout merely ahead of GitHub's main passes a
  fast-forward, so twice that day a sync reported success while every clean tree was refused as stale (169's `research.md`, R5). To
  report the commit, or to repair the checkout.
- **Taken**: `diverged_checkout_stops`: the refresh asks that the checkout's commit be on `origin/main`, and reports.
- **Rejected**: a repair: the checkout's working tree may be the only copy of the work, and another session cannot know whose it is.
- **Reopens**: unexplained: 169's FR-005 and its R5 name nothing.

## 2026-10-02: the prompt hook's sync bounded (commit 8da94f7ad4, no feature or task recorded)

- **Weighed**: the prompt hook's sync, bounded at 60 s by its hook, drew main's renders in the foreground under the shared lock,
  17 to 28 s a run with nothing changed, so sessions queued behind it past the timeout and were killed.
- **Taken**: `render_detached` and `lock_wait_bounded`, for the prompt hook's sync alone. `SYNC_LOCK_WAIT` is 30 s, a GUESS: the
  commit gives its value and no reason for it.
- **Reopens**: the 30 s, where syncs give up on the lock often: past 2 of the last 50 landed tasks (4%, a GUESS), each `sync-in`
  whose mirror step reached the bound taken as a task of its own, so an upper bound.

## 2026-10-20: a landing returns before its render (feature 405 T35, plan D7)

- **Weighed**: a landing's `done` drew main's renders in the foreground; one push took 2.5 min, most of it four maps other sessions
  had changed (405's `landing-analysis.md`). The GM browses main's renders, so a landing must still start one (T35's plan section).
- **Taken**: `render_detached` for `done` too, by the runner the prompt hook had. `render-sync` by hand stays in the foreground.
- **Reopens**: unexplained: 405 T35 and its plan's D7 name nothing.

## 2026-10-27: a sync by hand bounded as the hook's was (feature 442 T01, FR-002)

- **Weighed**: a `sync-in` by hand still took the lock with no bound and drew in the foreground, and waited about 3 min behind a
  landing's own render though the main checkout already stood at main (trial 441's report).
- **Taken**: `no_lock_at_tip`, and `lock_wait_bounded` and `render_detached` for a run by hand as for the hook's.
- **Rejected**: a flag for a foreground render on `sync-in`, cut in the spec's first review: `render-sync` by hand is that already.
- **Reopens**: the 30 s, as the entry of 2026-10-02 says; for the rest unexplained: 442's FR-002 and its plan's D2 name nothing.

## 2026-11-30: a skipped refresh said, and every push the tools make refreshing the checkout (feature 464 T106; feature 461 T232)

- **Weighed**: the main checkout stood at one commit for about 8 hours while main moved three times by direct pushes, which
  refreshed nothing, and the prompt's sync did not refresh it either and said nothing; agents and hooks read a stale tree.
- **Taken**: `push_refreshes_checkout`, the direct route of 461 T232 through `sync-with-main.sh mirror`; and the NOTE of
  `lock_wait_bounded`. 464 T106 asked for every push to main, a plain `git push` among them, which had caused the incident; that push
  was left out, and no source gives the reason.
- **Reopens**: unexplained: 464 T106 and 461 T232 name nothing.

## 2026-12-18: no hook waits on GitHub in full (feature 494 T45)

- **Weighed**: two prompts stood in a fetch with no bound past their hook's 60 s, one for 59.2 s and one never ended; of 290 hook
  fetches the median was 0.26 s and no other passed 10 s. The task line kept a bounded fetch at the prompt of a tree that takes
  main; the plan's first review found no reason for a prompt to fetch in any tree.
- **Taken**: `hook_fetch_bounded`, with the bounded fetch on the edit hook alone and `SYNC_FETCH_SECS` 10 s, a GUESS from the task
  line. What the prompt's fetch had fed moved to the push: `mirror` now starts the render as `done` did
  (`push_refreshes_checkout`).
- **Rejected**: stopping the edit hook's sync where the fetch fails at once: it is the same GitHub not answering, and a stop would
  hold the tree on a stale base for it.
- **Reopens**: the 10 s, where hook fetches are cut often: past 2 of the last 50 landed tasks (4%, a GUESS), each fetch cut taken
  as a task of its own, so an upper bound.

## 2026-12-19: the prompt's sync removed (feature 494 T93)

- **Weighed**: one prompt took 9.4 s in its hooks, 6.3 of them in the sync, with no fetch among them. The task line first
  asked for a prompt's run made cheaper; the GM asked, in 494 T93's words, that it go. Each thing that leaned on it was given a home
  or shown to need none (494's plan section T93), but for one: the main checkout's refresh after a plain `git push` to main lost
  the prompt's sync, and no source weighs that loss.
- **Taken**: `prompt_syncs_nothing`; and `settings_not_checked`, the GM's question in the same request.
- **Rejected**: a report of missing settings at every run: it is the check the GM asked to end, so a run that stops asks alone.
- **Reopens**: `prompt_syncs_nothing`, where edits are refused on a stale base often: past 2 of the last 50 landed tasks (4%, a
  GUESS), each refusal taken as a task of its own, so an upper bound; for `settings_not_checked` unexplained: 494 T93 names nothing.

## 2026-12-22: both bounds kept, the decision labeled a GUESS (feature 500 T50)

- **Weighed**: the label, CONVENTION since the decision was made an ident, against its two numbers, neither derived from a
  measurement; and the 30 s against the edit hook's 25 s, which since `prompt_syncs_nothing` bounds the one hook left.
- **Taken**: GUESS, and both numbers left as they stand: one lock step of 1,183 reached 30 s; the edit hook has not run since the
  prompt's sync went, so its 25 s against the 30 is untested. The two bounds' order is a fault of the code against `lock_wait_bounded`, filed as 500 T70;
  the 25 s and two other behaviors of the sync no decision holds are filed as 500 T74.
- **Reopens**: the two numbers, as the entries of 2026-10-02 (the 30 s) and 2026-12-18 (the 10 s) say.
- **Measurements**:
  - `measurements/results/2026-12-22T05-24-01Z/`: the step log of every `sync-in` since 2026-12-08T14:12Z. Lock step: 1,117 hook
    runs, median 0.037 s, longest 30.102 s; 66 by hand, longest 0.379 s. Fetch: 704 hook runs that ended, median 0.276 s, longest
    59.235 s, before the bound; 66 by hand, longest 37.931 s. Since the prompt's last sync, 2026-12-20T04:08Z: no hook run, 4 by hand.

## 2026-12-22: the row's two other rules left to their owners (feature 500 T50)

- **Weighed**: the guard-table row this decision was made from also held one reading of a spec's verdict and the search for a success
  criterion left behind. 481 T10 had put the whole row in three decisions' directories.
- **Taken**: the sync's rules alone. The verdict's is `SPEC_VERDICT_READ_ONCE.one_reader` (524 T59); the criterion's is
  `STALE_TERMS_SEARCHED.criterion_left_behind`, its escape `STALE_TERMS_SEARCHED.reason_passes` (526 T48). 500 T50 left both out without
  saying so, and no source of that day gives its reason.
- **Reopens**: either owner's directory found without its rule.

## Where the code and the text disagreed at the close-out (500 T50, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `The stop-work procedure and render-sync` in `part-2.md` (500 T91): line 13 says without qualification that the edit hook's fetch "is cut at SYNC_FETCH_SECS (10 s)", dropping the rule's first half in CLAUDE.md, "asks GitHub nothing in the coordinator's tree under the staged tiers". `settings_missing() {` in `sync-with-main.sh` (500 T92): the comment says "the origin address" is set by `make git-settings`, and line 111 says "set it: make -C $MAIN git-settings" for remote.origin.url too.
- **Taken**: the text stands and the code is to follow, filed as 500 T91, 500 T92.
- **Rejected**: the text brought to the code: it would accept what the faults do: none on a run, a reader of the doc expects a GitHub fetch the coordinator's edit never makes; a session whose stopped run names a missing origin is told a command sets it that by the decision's account only reports it.
- **Reopens**: `make git-settings` made to set a missing origin (500 T92), or the staged coordinator's tree made to ask GitHub at an edit (500 T91).

## Where the code and the text disagreed at the close-out (500 T50, drift run 2)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `behind` in `clone_sync_hooks.rs` (500 T70): the edit hook's bound against the lock wait, the fault `why.md` states under `lock_wait_bounded`.
- **Taken**: the text stands and the code is to follow, filed as 500 T70.
- **Rejected**: the text brought to the code: it would accept what the faults do: a good edit is refused as on a stale base while a push or render holds the lock, until sync-in is run by hand.
- **Reopens**: the GM finds 30 s too long for an edit to wait on the lock, so that the hook's shorter bound becomes the rule.

## 2026-12-23: the edit hook's own lock wait, inside its bound (feature 500 T70)

- **Weighed**: the edit hook gave its whole sync 25 s while the lock wait inside it alone was 30 s, after a fetch of up to 10 s, so a
  lock held long ended the sync and refused a good edit, against `lock_wait_bounded`.
- **Taken**: `lock_wait_bounded` with `SYNC_HOOK_LOCK_WAIT`, 5 s, a GUESS, for the edit hook's sync; a run by hand keeps the 30 s. 
- **Rejected**: the hook's bound raised past the waits' sum: an edit would wait up to 30 s for a refresh its tree does not need.
- **Reopens**: the 5 s, where the hook's syncs give up on the lock often: past 2 of the last 50 landed tasks (4%, a GUESS), each hook
  run whose mirror step reached it taken as a task of its own, so an upper bound.
- **Measurements**:
  - `measurements/results/2026-12-24T00-28-01Z/`: the step log of every `sync-in` since 2026-12-08. Of 1,117 hook lock steps 2 passed
    5 s, at 13.3 s and 30.1 s; a hook run's other steps summed took 0.954 s at the median and passed 10 s in 25 of 1,118 runs.

## 2026-12-23: three standing behaviors of the sync given rules here (feature 500 T74)

- **Weighed**: an owner for three behaviors the sync's code explained in comments alone. The edit's sync dates from 2026-07-21 (commit
  69c91d5b68, a refusal alone) and from feature 212 (commit 1571a196ca, the sync run by the hook within 25 s). The staged tree's base
  dates from 463 T100, which asked which base the tree takes and whose commit a3b60b741f chose `develop` after main, and 477 T452,
  which ended its taking main after such a merge stopped every filing. The hook's gate queries were kept from building by 477 T184,
  T188 and T189, because a stale gate could be rebuilt behind a held build slot, past the hook's bound.
- **Taken**: `stale_base_synced_first`, `staged_tree_takes_develop` and `hook_builds_no_gate`, as the code has them; `SYNC_BOUND_S`, 25 s,
  joins the values unchanged.
- **Rejected**: an ident of their own: two of them bound or avoid a wait of the same sync, and `hook_fetch_bounded` cannot be read
  without the third.
- **Reopens**: the 25 s, where edits are refused at it often: past 2 of the last 50 landed tasks (4%, a GUESS), each hook run ended
  there taken as a task of its own, so an upper bound. `staged_tree_takes_develop`, where the coordinator's tree files onto a branch
  other than `staging`; `hook_builds_no_gate`, where an old binary answers one of the hook's queries wrongly.

## 2026-12-25: the main checkout follows develop (S1497)

- **Weighed**: the main checkout stood at main's commit of 2026-12-21 while `develop` had moved on for four days, so the files, the maps
  and the CLAUDE.md read there were that old. The GM, 2026-12-25: "I thought our main checkout would be on develop by now, not main".
- **Taken**: `checkout_follows_develop` and `checkout_moved_clean`; `no_lock_at_tip`, `diverged_checkout_stops` and
  `push_refreshes_checkout` reworded for the staged tiers.
- **Rejected**: the checkout standing on the branch `develop`: each swap of the branch would leave it reading as changed.
- **Rejected**: the promotion moving the checkout itself: it would wait on the lock for as long as a render draws.
- **Reopens**: `.render-sync.status` reading `HELD` across two promotions running, or a session's guard broken by a script `develop` took.

## 2026-12-26: a sync that ignores its end is killed (S1233)

- **Weighed**: a further attempt after commit 8da94f7ad4, 477 T184, 477 T188, 477 T189 and 494 T45, not enough because a plain
  bug: each dealt with one step of the sync, the lock, the gate's build or the fetch, while the 25 s around the whole sent TERM and
  then waited with no bound, so a sync that ignored TERM would have held the edit for as long as it ran. Found by reading (505 T58)
  and shown by a test; no such run is known.
- **Taken**: `stale_base_synced_first`, its words and its 25 s unchanged; what still runs 500 ms after the TERM (a GUESS, `GRACE`) is
  sent KILL.
- **Rejected**: KILL at once: git takes its lock files away on TERM, and a lock file left behind stops the next sync.
- **Reopens**: a lock file of git's found left in the coordinator's tree by a sync ended at its bound.

## 2026-12-27: what the tree and the main checkout take is read from the branches (S2147)

- **Weighed**: a further attempt after S1774, 503 T104 and S1776 at taking out a finished setting, not enough because S1774 took out its twin
  alone, 503 T104 ran in a tree that compiles nothing, and S1776 kept to the Rust code: the sync still asked the row `hand-in-base`.
- **Rejected**: the row's deletion in the same landing: a pool tree that began before it runs the older scripts, which read the row in the
  coordinator's file and turn the shared tools off where it is gone.
- **Taken**: `staged_tree_takes_develop` and `checkout_follows_develop` ask whether a `develop` stands, by `tools_develop`. The case of a
  coordinator's tree that takes main and then `develop` goes with the setting's other values. S2158 deletes the row.
- **Reopens**: a repository with a `develop` whose coordinator's tree must take GitHub's main.
