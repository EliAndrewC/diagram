## A lock on the tree's commits (2026-12-08, 477 T211)

- **Weighed**: a lock the commands that commit in a tree wait on; or every filing run aside, in a scratch tree of its own.
- **Rejected**: every filing aside: it would end the race too, but adding a scratch tree of this repository took 5.1 s, paid on every
  filing (the message of commit db20bde162, under its Decisions).
- **Taken**: `one_committer_at_a_time` for the filing and the two commands that then moved HEAD beside it, the ledger's rows and the
  tier review's task lines; `lock_per_tree`; `wait_bounded`, its 300 s a GUESS; and `hand_commit_unheld`.
- **Reopens**: a commit of one of these commands found on no ref.

## Kept when filings went by ref (2026-12-12, 477 T355)

- **Weighed**: with every filing now merging in a scratch tree, whether the tree is still moved at its end, and what then guards its
  HEAD.
- **Rejected**: the lock as the guard of an agent's hand commits: it holds the tools alone, never a spec-cycle's own commits (477
  T355's plan section).
- **Rejected**: a filing that waits while a spec-cycle runs: the GM's design has nothing wait (477 `request.md`).
- **Taken**: the tree not moved at all, and the lock kept for the tools as it was.
- **Reopens**: a filing that moves the tree again, as the next entry's does.

## The tree moved again at a filing's end (2026-12-15, 477 T591)

- **Weighed**: the tree left behind `staging` after a filing, or moved onto the tip it filed.
- **Rejected**: leaving it: each hand merge that caught it up became a new merge base, and 7 filings stopped on that in one day.
- **Taken**: the move, by a plain checkout, only where HEAD still stands where the filing read it (`hand_commit_unheld`). It makes the
  lock's hold on the whole filing matter again; the task's line does not speak of the lock.
- **Reopens**: a hand commit left on no ref by that checkout.

## Two more commands take the lock (2026-12-13, 486 T03; 2026-12-24, the lane's repair r711)

- **Weighed**: for a tick, and for an arbiter's ruling, a commit of its own in the coordinator's tree. Neither source records a choice
  about the lock itself.
- **Taken**: both under `one_committer_at_a_time`, the tick to the end of its filing, the ruling for its one commit.
- **Reopens**: another command that commits in that tree.

## An ident of its own (2026-12-25, 528 T11)

- **Weighed**: which decision owns the lock, cited until now as a GUESS: `WHO_MAY_WRITE_WHERE`, `UNCOMMITTED_WORK_NOT_DISCARDED`,
  `SYNC_IN_LOCK_BOUNDED`, `COORDINATOR_ONLY_ORCHESTRATES`, or an ident of its own.
- **Rejected**: `WHO_MAY_WRITE_WHERE`: it says who may write in a tree, and these commands all may; this one says when.
- **Rejected**: `UNCOMMITTED_WORK_NOT_DISCARDED`: it refuses a git command that loses work not committed; what is lost here was
  committed.
- **Rejected**: `SYNC_IN_LOCK_BOUNDED`: its lock is the main checkout's, for a sync, and its bound could change with this one untouched.
- **Rejected**: `COORDINATOR_ONLY_ORCHESTRATES`: it says what the session leaves to others, whatever else commits beside it.
- **Taken**: this ident, each rule as the code has it; no behavior changed. The bundle's commit made with no lock is filed as the
  standalone task S4.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T05-32-12Z/` - one command refused past the 300 s, behind a filing, on 2026-12-23, and 2
    commits made by hand under a filing, each left standing.
- **Reopens**: two refusals past the 300 s among the last 200 landed tasks, a GUESS set here. Each refusal is taken as a task of its
  own, so the share is a bound from above.

## A tool's commit kept until it is filed (2026-12-25, 526 T37)

- **Weighed**: a refused filing's commit left on HEAD and only said; a guard refusing the checkout; a merge of the commit into the next
  filing; or a ref a later filing files alone.
- **Rejected**: said only: two rulings of 2026-12-24 (281c92fe84 and 21427cb051) were lost so, the second on no branch five hours later.
- **Rejected**: a guard on the checkout: the tree often holds commits `staging` has under another id, and leaving those is right.
- **Rejected**: merged into the next filing: the commit that stopped the first filing would come back with it.
- **Taken**: `tool_commit_kept`.
- **Reopens**: a tool's commit found on no ref and not on `staging`.

## A commit a checkout leaves is kept and named (2026-12-28, S1981)

- **Weighed**: a further attempt after 526 T37, not enough because the rule was too loose: it kept a tool's commit and left a hand's to
  the session's choice, which `-q` makes unseen. On 2026-12-26 the session's own filing script checked the tree out at `staging` twice
  over another agent's commits, a reviewed plan's among them. What was weighed: a refusal of the checkout, the commits filed by the
  next filing, or a ref and a name.
- **Rejected**: a guard: it reads the command typed, and this one ran inside a script. A refusal by git itself would stop the 194 of 478
  checkouts that leave a commit `staging` holds under another id.
- **Rejected**: filed as a tool's is: a hand may have left it on purpose, a first draft say, and a filing would bring it back.
- **Taken**: `left_commit_kept`, by git's `post-checkout` hook.
- **Measurements**: `measurements/2026-12-28/standalone-s1981-left-commits/` - 7 checkouts by hand in two days left a commit `staging`
  lacked, and the hook keeps for each.
- **Reopens**: a commit by hand found on no ref and not on `staging`, or more than 5 left commits standing a day unanswered (a GUESS).
