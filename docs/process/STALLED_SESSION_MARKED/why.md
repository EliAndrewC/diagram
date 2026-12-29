Nothing inside a session can report that the session has stopped, so the watch stands outside all of them.

- **`loop_outside_sessions`: the loop belongs to no session.** The container has no `crontab`, so the prompt hook starts the loop when
  its pid file names no live process, and a lock keeps it to one; it also comes back that way after a restart. Each pass is a
  fresh process, so a changed rule takes effect without restarting the loop. The period, 5 minutes, puts the mark within 5
  minutes of the hour for the cost of one short run; it was reasoned, not measured. To see what a pass would do, run
  `STALL_DRYRUN=1 scripts/hooks/karo-guard.sh --stall-watchdog once`: it prints its judgment and touches nothing.
- **`stall_shape`: silent, not waiting, and with work left.** Each part keeps a healthy session out.
  - Silence is read from the newest write to the session's transcript or to that of any agent it started, a workflow's among them.
    A session whose agents write is at work. The hour is the figure the GM's request named.
  - Waiting on the GM is the registry's `waiting` status or an `AskUserQuestion` with no answer yet. A session that ended on a
    question in prose cannot be told from a stalled one, so it may be nudged; the nudge's words tell it what to answer.
  - A session with nothing unfinished has ended, not stalled. The tree is the one the session claimed, else the one it stands in.
    The main checkout never counts, since no session works there. Whether `main` holds the HEAD is asked of the main checkout,
    because a tree's own copy of `main` is only as fresh as its last fetch.
  - The code departs from the rule here: it asks whether `staging` holds the HEAD, `develop` where there is no `staging`,
    and `main` only in a repository with neither. So a tree whose commits are on
    `staging` but not on `main` does not read as unfinished by its HEAD. Asked of `main`, as the rule says, a tree on `develop`
    would read as unfinished between promotions by its HEAD alone; whether the rule should change is open.
- **`retry_wait_exempt`: the queue resumes its sessions by itself.** The exemption holds only while the queue's runner lives and
  the last line of its log is a retry line no older than the wait it states plus 5 minutes (`RETRY_SLACK`, a GUESS, for the
  runner's delay in resuming). A dead queue leaves its last retry line behind, so a live runner is asked for too.
  Another queue's session in the same tree is judged as any other.
- **`own_lane_wait_exempt`: the coordinating session ends its turn on that wait by design.** A nudge would wake it for nothing, at
  540,000 to 966,000 tokens a wake (measured 2026-11-27). It stops at the session that started the wait, told by the process's
  parents, since only that session is known to be waiting. It ends with the wait or the runner. It covers
  `make watchdog`, the session's one wake-up, which takes the lane wait's own steps and wakes the session when something is owed, and
  `make lane-wait`. `make wait-for` is left out: it waits on one condition that may never
  come and wakes the session for nothing else owed, and a coordinating session that uses it has its watchdog beside it.
- **`tab_marked`: the tab is where the GM looks.** The title is written again at each pass because the idle time moves. The bell
  rings once, since a repeated bell says nothing new. A session's next event restores its own title. A stall is known by the time of the
  last write, so activity followed by another silent hour is a new stall, with its own bell and nudge.
- **`nudged_in_own_pane`: typing may only reach the session that stalled.** The GM allowed the nudge in that pane, on an empty input line, so
  that it never lands in the middle of what he is typing. The line is empty when the pane shows the bare prompt mark between its last
  two rules; any other screen counts as not empty.
- **`host_tab_marked`: a stall with no pane must still be seen.** The host is the session that dispatched it, else the one that parked
  it, else an interactive session of the same tree. Nothing is typed there, because the host has not stalled. A headless session's
  record names the pane it was started from, which is someone else's: it counts neither as its own pane nor as a host's.
- **`long_make_told`: a session that answers is not silent, so a stuck check beside it is no stall.**
  The bound, 30 minutes, is a convention: of 1,052 recorded gate runs, 1,051 ended within 1,300 s
  (`measurements.jsonl`). A builder's four makes have 2 hours: they wait their turn on a machine many builders share, and the
  longest of 15,827 recorded runs took 67 minutes (measured 2026-12-28). It is told by the tab, the bell and one nudge in the session's own pane; where that pane's input line
  holds text, all of it waits for a later pass, and a session with no pane is marked as `host_tab_marked` says. It only tells;
  it never ends the make. `make lane-wait`, `make watchdog` and `make wait-for`
  are passed over: each runs until it has something to say. Any other long make beside them is told.
  The code falls short here: it reads only the oldest long make of a tree, so a second one goes untold until the first ends.
  A long run whose own program is not `make`, a bare `cargo` or a script, is not told. Why the line is drawn at `make` is
  unexplained.
- **`leak_named`: a process left behind makes a finished agent look busy.**
  - Six hours is past the 2 hours at which the harness ends a background run and past every gate run but one, and well under the
    ages of the two leaks that `history.md` records.
  - It looks under the shells a session started, not at the session's other children, which live as long as the session. The
    scratch directory is `/karo-tmp/`.
  - Only the coordinating session's `make watchdog` and the hook entries that run it and its guard are passed over, with what
    runs under them and the shell above them, since they run by design until they have something to tell. Every other wait is
    named: naming a healthy one costs one log line. No source says who acts on the line.
- **`lane_watchdog_watched`: this loop is where that rule can run, since it outlives every session.** Both figures, 10 minutes
  down and the hourly repeat, are conventions, taken from the line of the task that added the rule. A session's turn after a wake
  runs with the watchdog down by design, and 16 of 725 such gaps ran past 10 minutes (measured 2026-12-22), so a long turn is told
  about twice a day at most. A runner is validation's or promotion's. The condition that one lives comes from the same task line
  ("down over 10 min while the lane runs"); why a watchdog down with no runner alive goes unsaid is unexplained. A stop
  that stands is said because one forgotten while the lane runs is as silent as an outage. The stand-in has no session to wake: it
  writes what it finds as the lane's owed lines, read at the next prompt or by the session's own watchdog, which takes its lock
  over. Its limit: an idle session is not woken by one. What the watchdog itself watches is `COORDINATOR_KEPT_AWAKE`'s.
