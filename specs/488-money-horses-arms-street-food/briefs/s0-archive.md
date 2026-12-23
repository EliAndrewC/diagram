<!-- page-load: kind=check -->
# Brief - feature 488, session S0: the archive searches pass a left unfinished (T01)

You are a FRESH session for one job: finish two searches of our own archive for the horse questions (diagram#29). You write no question, no registry entry and no reply. Work in this tree (`/diagram/.worktrees/pages2`, the second pages tree: where any rule you were given names `/diagram/.worktrees/pages`, read this tree).

**Why.** Pass a (`specs/488-money-horses-arms-street-food/passes/a-horses-1-farm-horses-japan.md`, `-2-farm-horses-china-and-warhorses.md`, `-3-keep-working-life-and-leads.md`) searched the archive under two keys and stopped early when the search was killed for memory: KEY=488-horses after 3 batches of 20 of 432 sources, KEY=488-horse-keep after 1 batch of 20 of 286.

## The job

1. Read the "What was searched" notes of the three pass files, for the words of the two searches and what they already found.
2. For each key in turn, call `make research-search KEY=<key>` with the pass's own questions and terms: under a KEY the next call prints the next batch, never one shown. Go on until a batch adds no bearing source or none is left. Read what bears as the pass read it: the passage itself, its place and its date.
3. ONE ARCHIVE SEARCH RUNS AT A TIME ON THIS MACHINE (its model takes 1.1 to 1.4 GB; several research sessions run at once today). Run every `make research-search` and `make semantic-find` as `flock /home/agent/.cache/l7r-archive-search.lock make research-search ...`, never two of your own together. Where a guard refuses `flock`, run it without and say so in the file. The first call in this tree may build the search program for some minutes: run it in the background and wait for its notice.
4. If a search is killed for memory, do not start it again at the same size: record how far it came, and go on to step 5.
5. Write `specs/488-money-horses-arms-street-food/passes/a-horses-4-archive-followup.md`: for each key, every batch read with its count, each bearing source with its key or address, its verbatim passage, place, date and which of the issue's questions it bears on, and the leads not tried. These are leads for session S1, not citations. Never edit the three pass files.
6. Tick nothing. Commit in this tree, the message opening `488: `, and end.
