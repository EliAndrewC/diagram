An item sent to the GM that turns out to be nothing costs more than his minute: it teaches him to doubt his reading of the ones
that matter, so the turn's end holds the rule. The filter is an agent apart because it looks up each norm the draft cites, which the session that did the
work cannot do honestly about its own draft.

`review_filtered` reads the dispatch, which a hook can see, and not the prose, so a review with nothing to relay costs one cheap
filter pass, the accepted price. The three agents are a stated roster, so that a new reviewer is added on purpose; `source-reader`
and `quote-check` arm nothing, their output not being relayed. It is asked of the coordinating session alone: a builder's review is
the builder's to dispose of, and a session the lane's runner started shares the state but never talks to the GM. A Stop while the
review is out passes, since its return wakes the session. The refusal comes once, never a loop. Its escape is for a review whose
findings will not be relayed, a confirmation run say. The code falls short of the card here twice: it takes the bare token with no reason,
and so a prompt that only mentions it; and it holds one armed review at a time, so a second dispatch replaces the first, which is
then never held for.

`question_filtered`, `offer_significant`, `one_off_owed` and `standing_change_ruled` hold the coordinating session's Stop alone too.
A session the lane's runner started, or another session's child, passes every rule the Stop holds, because it never talks to the GM.
Such a child is a session of its own that another session's shell started, as a builder dispatched by `claude -p --agent builder`
is; its hooks carry no `agent_id` and no runner's marker. The guard knows it by `CLAUDE_CODE_CHILD_SESSION` in the environment of
its own `claude` process.
A builder run as a subagent is not held by these four: its end is a `SubagentStop`, at which its message is not read for them. Why
its own promises go unread is unexplained.

`disposed_review_passes` exists because a finding fixed, verified, accepted or filed is not going to the GM. The rows read are
the review's own since its dispatch; none written, or one left open, still owes the filter. The date is where the ledger began to
ask for the words, older rows having been written before.

`question_filtered` is needed beside the review's rule because questions reached the GM with no review behind them. It reads the final
message's own lines, outside code, quotations and `>` lines, for an ask's words or a `?` line that names him or the session. On an
independently labeled sample it caught 9 of 11 asks with no false alarm in 89 messages (`history.md`, "A question with no review
behind it"): a missed one costs what it did before, a false
one a filter pass. A statement is no ask: that nothing waits on him, a count of the minutes spent waiting, an item of a listed
content, as in a table's row, a checklist's own questions, a report of an ask, or a request that he finish a message that cut off.
That a kept question must then be named to him is `docs/process/GM_REVIEW_AFTER_LANDING/`'s; named in the turn of its filter, it meets
both. Where the refused line puts nothing to him, the session goes on and says nothing of it to him. The code falls short of the card
here: while a review is armed, out or already refused for, no question or offer is read.

`question_filtered` and `offer_significant` ask a filter again for a question or an offer kept before his last message. The code goes past
the card here: a line that names the id of a kept question (`Q7`) passes with no new filter, a question's or an offer's, and the
refusals say so. No ruling was found that allows that pass, so it is no rule of the card until one does. The id of an `urgent` question passes
before it is judged, because the GM asked that such a one reach him while it matters
(`docs/process/GM_REVIEW_AFTER_LANDING/`, `question_judged`).

`offer_significant` is refused in words of its own because the filter judges it otherwise: a question by its five tests, an offer
by whether it changes what ships or what he will see and he could want it the other way. An offer of every decision made is
overwhelming; there is no cap on their count, and a line that both asks and offers is a question. The code falls short of the card
here: its refusal says only to dispatch the filter and names no significance test.

`required_fix_cut` covers a round arbiter's `process-fault` or `continue` ruling and a red the lane needs fixed. The fix's cost, and an
earlier general instruction of the GM's, shape how it is done, never whether. It stops at the fix: a choice of taste or
canon that the record cannot settle stays his, and so does a cost only he can price, money or a tier's scope, though never a
required fix's own cost.

`answered_question_cut` exists because a question already answered costs the GM a decision he has in effect made, and stalls the work until he
makes it twice. It covers what the project has written down: its documents, the code's own comments, its past decisions. What the
research record answers is `MAPS_FOLLOW_RESEARCH_UNASKED.question_cut`'s. It stops at a specific reason to depart, since a document can be stale,
wrong, or older than a constraint, and he can only judge that where he is told it.

`one_off_owed` reads the whole turn, since a promise is as often said in the middle and not repeated at the end. It reads a short list
of bookkeeping verbs with a trigger beside them, the one-offs a session defers and drops: file, tag, add, record, write, note, update,
document, amend, fix, log, raise, rename, remove, delete, and `bring` only as `bring <it> in line`. The list is a GUESS, fitted to one
day's messages and read against two more. `write` is not read of ledger rows, a task list or a plan, each the next step of the work in
hand, but is read of a plan's section or a note. The verbs of the work in hand (restart, land, brief, carry, run) are never read,
since the lane's rule at the Stop and the watchdog's wakes cover that step; nor is what waits on the GM's word, since his reply opens
the turn that does it. Each line put off owes an item of its own, unless an open item already holds it: named by its id, or sharing 3
significant words (a GUESS; one promise and its item shared five). `I'll file X` followed in that turn by its filing owes nothing; the
other verbs have no command that shows them done, so `make stop-pass` is their answer, for the lines the hold named and no others. Its
reason is under 100 characters, a GUESS: the reasons once given on those lines were about half of all the session wrote on
2026-12-24, where two words answer the check. A
message with a line that starts `OWED_OK:` or `UNFILED_OK:`, which once answered these holds, is refused once a session: leave the
line out, and answer a hold that still stands by the command it names. A job, agent or hand session that runs passes the hold, because
its end opens a turn; a shell that only watches (`make watchdog`) does not. Only a due item is named, since nothing can be done yet
about the others; a due one that cannot be done yet is left open, and the next Stop passes until the hour is up; where an item's
machine date and the day stated in it disagree, the stated day is honored. An event in words is not seen by the hook, so `make owed`
alone lists it. The hour is a GUESS, about a landing's gate, the wait most items are owed across. An item whose work a running agent
holds passes. When an item may wait on a condition is `COORDINATOR_KEPT_AWAKE.wait_for_conditions`.

`standing_change_ruled` asks a check, because a promise nothing enforces is forgotten, and the check rules which promises deserve
enforcement: the ruling is that a guard already holds it, that a named one is extended, that a task is filed (and ranked `[bugfix]`,
so that it does not wait for days), or that nothing should. It stays open across turns until ruled. The hold reads a ruling by its
time and matches no wording, so it cannot tell which promise a ruling was for. A Stop passes while the check is out, for 10 minutes (a
GUESS, about five times its longest run found, 110 s among 76 runs on 2026-11-28, `docs/process/audits/owed-hold-interval.md`), and is then
held until it is sent again. A ruling recorded with no check dispatched counts for nothing, only the check's own being a judgment. The
escape is for a line that promises no change, as one describing a rule that stands.

`lapse_mended` reads with a model because a fault is admitted in any words. It speaks after the turn because a read takes some seconds
and the GM has the message by then: what it buys is that the fix follows at once, unasked. On the session's own lapses
7 of 11 holds were right over one week's 488 messages, and 4 of 5 over the 255 before (measured 2026-12-24). Every problem the first read
finds unanswered is asked about, since a message may tell of two lapses: 9 of 11 holds beyond the first were right (measured 2026-12-25). A fault of a tool or a
process is asked of a large model with a prompt of its own, since the small one's 3 holds on them were all wrong; the large one's 7
were all right, 4 of them on messages the prompt was not written on (measured 2026-12-25). The models are told to pass a message
where they doubt, and how many faults they pass was not measured. A read that fails holds nothing and leaves a
`failed-open` row in the guard log. A message written again after a refused Stop is not read: the GM's words are looked for only back
to the final message before it. Why it stops there is unexplained. It has no escape because it holds nothing back.

`correction_names_question` exists because a correction was mended for the work in hand and never carried to the lists: on the evening of
2026-12-25 the GM put questions no list had, each after a plan of ours had gone wrong, and asked that the lists be made to ask them. His
words are read by a model because he corrects in any words, and by the large one, twice, because the small one held plain wishes. It asks
for the question by a command, since he reads the messages. The naming is one helper's daily work and not the
session's, because it needs the lists and his words and nothing waits on it: asked of the session, it would have woken it some 29 times a
day. What the helper leaves files itself, so that nobody has to remember it. He may say one thing twice, and a second row for it would send a question back after one failure: so a new
correction is first held against the last day's.

`unasked_turn_quiet` hides nothing, because hiding cured the sight of the trouble and not the trouble: each wake was still a turn paid for, and the
GM lost what they had asked for along with the chatter. On 2026-12-28 a whole breakdown was held back from them. What they see is now the
measure of the wakes, so that a needless one is met and mended. The line that asks for news alone stays, though asking failed four times to
bring silence: it costs one line and hides nothing. The harness asks the prompt hook on every wake, so the
transcript tells who started the turn: its last turn's end, a timer's mark, or the prompt's own record. A turn that a held Stop sends on asks
no prompt hook and keeps the owner it had.

`wake_said` has two halves because each knows one thing. The program holds the wake's text and cannot forget to show it; only the session
knows whether the text had to come. Asked for at every wake, the verdicts are also the list of wakes to mend.

`complaint_proved` exists because the session's chattiness was called done ten times on 2026-12-24 and 25 and was not done once: the GM asked why
they had to keep asking. Each time nobody had looked at what they see. The bar of the last fix counted words, 15 a turn; it stood nearly
met, at 19, while they complained four more times, since each wake still drew its lines. They asked how the wrong number would have been
avoided, and the steps a number is tried by are the answer. It is run at the moments they complained because words a turn calls the hours before
the last ones good. It is tried for a cheat by another than its author because blanking the words was that cheat, and its author had built it. A
reader looks at the end beside it, since a number sees only what it counts. The runner carries it because all of this once rested on the session's
memory. The refusal of the word comes once a message, since repeating it would be more of what they complained of.
