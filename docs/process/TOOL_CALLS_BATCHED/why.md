Each turn is a round trip of the whole context, and that wait, not the tools' own work, is where a session's time went: 104 calls of
under 2 s did 29 s of work at a cost of about 23 minutes. The advice to batch had been written down for five days and followed in
none of 139 calls, so it is held by a guard.

`lookups_together` stops where the next lookup depends on the last result: past a real decision point a batch would skip a result
that could change the plan. In a reviewer's instructions the same line cut a later review round's turns by a third and missed no
recorded finding.

`regions_together` is the same cost met in looking at a map, one crop a turn, when about 78% of wall time was the model's turns. No
guard holds it: `bare_read_counted` leaves images out. There is no crop tool; a crop is the sheet's viewBox arithmetic.

`run_refused` counts a window and not a streak because any batched or slow turn used to wipe a streak: in a session where 147 of
162 round trips made one call, the guard spoke twice. The bar of 3 and the window of 6 are GUESSES. It has no escape because what it
asks for is the remedy, and because the cleared window means a chain of dependent lookups can never lock. It decides on a turn's first
call, before it can know whether a second is coming, so a batch that opens at the bar is stopped once and passes when sent again.
Padding with empty turns to age the window is what the refusal's text forbids; nothing detects it.

`bare_read_counted` leaves out what is no lookup that could have been merged. A folded command has already batched, and a run of them is
usually a dependent chain; a heredoc, a test run or a commit is work, and refusing one only sends it again unchanged: 49 of 52
refusals had once landed on such calls. An image is looking at a result. A background launch returns in milliseconds, so by its time
alone it would read as the quickest lookup of all. The 2 s is a GUESS: past it a call is taken for real work, a slow grep included.
The 3 s is a GUESS that falls between calls of one message, milliseconds apart, and separate turns, a round trip apart. The Bash
shapes are a list of words looked for; why a pipe is not among them no source explains, so a piped command is a bare read.

The guard falls short of `bare_read_counted` in one way, a fault of the code: it looks for those words in the whole hook event and not in
the command, so a Bash lookup whose output has two lines or more, or whose description holds a `;`, is taken for a fold and not
counted. A run of such greps is never refused.

`notice_first` exists because a refusal spends the round trip it is there to save and a notice on an allowed call spends none. It speaks on
any shape and on every turn from there up, since a session that folded on hearing it stayed at the bar, heard nothing more and was
refused later without warning.

`bar_rearmed` keeps the refusal a reminder: a session in a long chain of dependent reads was stopped once every 14 turns. The bar stops at 6
because above the window's length it could never be reached. That it doubles going up and falls by 1 is a GUESS.

`window_per_session` keeps one session's reads from refusing another's. It goes by the session id alone; what that means for the
agents a session runs, whose calls carry the session's id, no source weighs.
