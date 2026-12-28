The ledger is how the project answers whether its subagent checks find enough to be worth their time and tokens. The table existed before
the rule and nothing made its rows get written. A check that finds nothing is the one whose row is easiest to skip and the one the total
most needs. So the pass is logged by the hook that sees the agent return, not by the session that should have written the row.

`return_logged` covers the agents that judge the work and whose findings are acted on. A helper that judges nothing, and `round-arbiter`,
which rules on the process and not the work, are no checks. A general-purpose agent told to read a check's agent file and act as it is
logged as that check, since it judges as the typed one does. Each return of a resumed agent has its own cost, so it is its own pass; a
foreground check is seen by two hook events and logged once. The list is kept by hand: some judging agents newer than it are left out of
it, since adding them would owe more rows while the owed ones go unwritten. The logging refuses nothing, so it has no escape. Two faults
of the code: one line of the log that is no JSON stops all later logging, and a pass whose transcript cannot be read or costed is dropped,
each without a word.

`row_answers_pass` matches on cost because the table copies its cost cells from `make review-cost` and never types them, so they tell
two rounds of one check on one subject on one day apart. The hook logs before the agent's
last call reaches the disk, so the cells are counted again from the finished transcript, and a row carrying either count answers.
Two short passes can share every cell, so rows are counted: each answers one pass. The code falls short of this at a landing or a
lane batch: `staging`'s rows are counted afresh, so a row that already answered one pass in the tree's ledger answers a second of
the same check and cells. A pass from before the log began is in no log and owes nothing.

`row_from_reply` exists because the log knows what a pass cost and the agent's reply says what it found; only what was done about it is
the session's to say, which is `WRITE=`'s text. `make ledger-owed` alone lists each row to add, its judgment cells `?`, for filling by
hand. A plan review records its own verdict, so where it was recorded is always known, its row needs no session, and the tooling is its
one writer. A write naming a feature's specs directory takes only the passes traced to that feature, since the row names that place as
where the finding was acted on. `SUBJECT=` and `AGENT=` already say which passes, so neither the session nor that feature narrows them:
a cycle that stopped is finished by another session, and the first one's passes would have no writer. A write by hand
leaves another open task's pass, whose own hand-in writes it. How a write's rows are committed alone is `docs/process/WHO_MAY_WRITE_WHERE/`'s.

`row_complete` holds at the commit because a row without its cost, class or check cannot be totaled. The author-missed cell is
required because a column left to the session goes unfilled; it says whether the session would have shipped what the
check found, and takes `yes`, `no` or `-`. It reads the measured table alone, not the older rows above it, which were written
without those cells. Refused, fill the cell the message names: `make review-cost AGENT=<the agent id>`
prints wall and tokens, and the class is geometric, judgment, paperwork or nothing. The escape is for a row whose cell can no
longer be known, such as the class of a pass whose transcript is gone and whose reply was not kept. A cell that can still be filled
is no case for it, and an author-missed cell never is, since it takes `-`.

`commit_told` never refuses, since the commit in hand may have nothing to do with the check. It shows the count and
the commands alone: with the first row and the open tasks whose own landings write theirs, it was 489 tokens in the median and acted on
in the next turn after 1.4% of 1,108 notices. It asks the gate binary there is and builds none, so that
a commit never waits on a build; a tree with none is told nothing, and the push or the filing asks for the rows all the same.

`notice_once_unchanged` is there because a count already told asks for nothing new. The filing refuses for an old row all the same, so
silence loses none. An agent's commits carry its session's id, and what one agent was told its session was not.

`slow_listing_told_late` exists because the list refuses nothing and made every commit wait: 21.4 s and 6.4 s in two timings at a load
of about 200, and in one session 114 runs over a second, 15.2 s in the median. One second is a GUESS, enough on an idle
machine; an hour is a GUESS too, short beside the days a row is owed. So a count can be an hour old. A list that never ends leaves its file
empty, and commits are told nothing until the hour is out.

`push_refuses` stands where a missing row would leave the session that can still write it. That was the push while the session pushed; now
every push is the lane's, so it is the session's own filing, `make file-staged MSG=`. Refused at a push, write the rows with
`row_from_reply`'s command, commit and push again. Refused at a filing, run the command it names and file again: that filing commits the
rows. The filing leaves a pass a day because a page session or a tier-cycle still at work writes its own rows at its end, and a row
written before that would stand twice; one day is a GUESS. The command it names takes `BEFORE=`, since a write that names no
passes is otherwise the session's own alone and an old pass's session may be gone. A filing that commits nothing (`COMMITTED=1`), a tick, the pages
queue and a paperwork dispatch's tree are not asked: whoever runs them does not know what was done about the session's passes. The escape is for
passes whose rows another tree is to write, and for one whose row nobody can write, its transcript gone. `make land-tooling` asks before
its other checks, on the ledger as committed, and takes the same escape. Why a landing's first pass and a hand-in take none is
unexplained.

`own_tasks_only` is drawn at the task because a task's landing cannot write a row for work it has not seen: another open task's verdict
is in that task's tree, and refusing on it left no route but the escape. A pass is tied to a task by its own words, its builder,
its page session's brief, or the pool tree it was dispatched from.
A pass no open task owns is the session's, and only the session can write its row, so a lane batch and a hand-in, which other hands
run, leave it. The lane's push leaves it too, though every push is now the lane's: a missing record row is no reason to keep tested work
off main, and `make ledger-owed` goes on naming the pass. Any other landing is refused on it, since no landing is left to write it.
A push that is not the lane's asks for every pass, another open task's too. Refused on another open task's pass, wait for that task's hand-in to write its row, or use
`push_refuses`'s escape.
The lane and a hand-in are known by the pool's registry.
The split says which stop asks for a pass and lets none off: an open task's is asked at its hand-in, any other at the session's filing.

`staging_row_counts` exists because a landing writes no row onto main: its rows ride in the hand-in's commit or are filed onto `staging`,
and reach main with the next batch. A row there is in the record already. The session's filing reads them too, since its tree can stand
behind `staging`. A push naming no landing reads its own tree's ledger alone, since a row the session has not written is what it is being
asked for.

`row_never_a_task_state` is what lets a change taken back keep its rows: the pass ran and cost what it cost, whatever became of the work.
That does no harm only while no reader takes a row to mean that a task is done. The check cannot tell whether one does, so it asks
that a new reader say what it reads the rows for, at the change that adds it. It judges the files a change touches, so that nobody
else's landing is stopped. It covers Rust under `rust/`, tests left out, and finds a reader by the ledger's name in its code.
Why a script or a workflow that reads the ledger is outside it, and why a test is, no source explains.

`state_read_chunk` is a knob of the hooks' speed, recorded here though it touches no ledger row: each Bash call looks for one key in
the check state, a file of 2.6 MB, and reading it whole cost 4.8 of a hook's 7.1 ms. 64 KiB is a GUESS, small enough to stay in the
processor's cache and large enough that the reads are few. A key past the first chunk is still found, since the whole file is searched.
It refuses nothing and has no escape.
