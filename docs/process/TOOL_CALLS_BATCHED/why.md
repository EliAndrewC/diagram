Each turn is a round trip of the whole context, and that wait, not the tools' own work, is where a session's time went: 104 calls of
under 2 s did 29 s of work at a cost of about 23 minutes.

`lookups_together` stops where the next lookup depends on the last result: past a real decision point a batch would skip a result
that could change the plan. In a reviewer's instructions the same line cut a later review round's turns by a third and missed no
recorded finding.

`regions_together` is the same cost met in looking at a map, one crop a turn, when about 78% of wall time was the model's turns. No
guard holds it: `bare_read_counted` leaves images out. There is no crop tool; a crop is the sheet's viewBox arithmetic.

`run_refused` counts over a window so that a batched or slow turn among many single ones ages the count and does not erase it.
The bar of 3 and the window of 6 are GUESSES. It has no escape because what it
asks for is the remedy, and because the cleared window means a chain of dependent lookups can never lock. It decides on a turn's first
call, before it can know whether a second is coming, so a batch that opens at the bar is stopped once and passes when sent again.
Padding with empty turns to age the window is what the refusal's text forbids; nothing detects it.

`bare_read_counted` leaves out what is no lookup that could have been merged. A folded command has already batched, and a run of them is
usually a dependent chain; a heredoc, a test run or a commit is work, and refusing one only sends it again unchanged.
An image is looking at a result. A background launch returns in milliseconds, so by its time
alone it would read as the quickest lookup of all. The 2 s is a GUESS: past it a call is taken for real work, a slow grep included.
The 3 s is a GUESS that falls between calls of one message, milliseconds apart, and separate turns, a round trip apart. The Bash
shapes are a list of words looked for; why a pipe is not among them no source explains, so a piped command is a bare read.
The guard takes the calls of Read, Grep, Glob and Bash alone, so a `WebFetch`, or any other tool's call, is never counted or refused,
and `lookups_together` holds for such a fetch by the written rule alone. Why the guard stops at those four tools no source explains.

The guard falls short of `bare_read_counted` in two ways, faults of the code. It looks for those words in the whole hook event and not in
the command, so a Bash lookup whose output has two lines or more, or whose description holds a `;`, is taken for a fold and not
counted. A run of such greps is never refused. And a call of any tool but those four never reaches it, so a turn of one `Edit` or one
`WebFetch` neither ages the window nor lowers the bar as `bar_rearmed` asks: after three bare reads with such turns between them the
next bare read is refused, however many such turns there were. A read sent in one message with such a call still counts as bare.

`notice_first` exists because a refusal spends the round trip it is there to save and a notice on an allowed call spends none. It speaks on
any shape and on every single-call turn from there up, since a session that folded on hearing it stayed at the bar, heard nothing more
and was refused later without warning. The guard falls short of `notice_first` here: it speaks on a
turn's first call, before it can know whether a second is coming, so a batch's first call carries the notice too, a fault of the code.

`bar_rearmed` keeps the refusal a reminder: a session in a long chain of dependent reads was stopped once every 14 turns. The bar stops at 6
because above the window's length it could never be reached. That it doubles going up and falls by 1 a call is a GUESS.

`window_per_session` keeps one reader's reads from refusing another's. An agent's calls carry its session's id, so by that id alone a
session and its agents filled one window: an agent was refused on its first call for reads it never made, and the calls of two agents
within 3 s passed for one batch. An agent chooses its own turns and can batch no other's reads.

`wake_count_logged` is there so that a rise or a fall in turns a wake can be seen without reading a transcript. Turns cost most there:
notifications from builders and the lane caused 75 to 87% of the coordinating session's model calls, at 8.6 to 10.1 calls each, and
every call read 430,000 to 590,000 tokens of context again. `run_refused` does not reach them: a wake's calls may be folded, slow or
dispatches, none of them a bare read, and still be one message's work. It stops at the coordinating session because the calls counted
were that session's.

The count is not told to the session. A notice past 4 turns was, until 2026-12-28: the turn after it sent several calls 18.6% of
the time, against 35.7% after any other notice, so it cost its words and changed nothing that could be shown.
