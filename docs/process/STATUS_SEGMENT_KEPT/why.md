The GM watches the status line to see what the builders are doing. The program that draws it gives the job line half a second, and on a
busy machine making the line took longer, so it vanished just when most was going on.

- **`kept_line_shown`: reading one file is quick under any load.** The cost is a line up to one redraw old, about 15 s.
- **`refresh_beside`: the work still has to be done, but nobody waits for it.** `FRESH` sits below the 15 s between redraws, so each
  one asks for one refresh.
- **`stale_not_shown`: an old line that looks current misleads**, so a refresh that keeps failing shows as a gap. `STALE` is eight
  redraws.
- **`waits_when_empty`: only then is there nothing to lose by waiting.** `WAIT` leaves room inside the half second for the program to
  start.
- **`blank_logged`: the refresh runs detached and its errors go nowhere**, so without this a gap has no cause anyone can read.
- **`asking_not_empty`: a question and its answer are ordinary work, and the line should name a tree only where something is wrong.** The question is read in the builder's report, and a later brief of the tree is its answer. An unanswered one
  does hold a tree, so it is named after the bound, as what it is.
- **`empty_says_why`: the reader wants to know which task stands, and whether something is wrong.** A tree's name says neither.
