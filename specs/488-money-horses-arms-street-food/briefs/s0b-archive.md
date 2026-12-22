<!-- page-load: kind=check -->
# Brief - feature 488, session S0B: the archive searches pass b left unfinished (T04)

You are a FRESH session for one job: finish two searches of our own archive for the sword and armor questions (diagram#30). You write no question, no registry entry and no reply. Work in this tree (`/diagram/.worktrees/pages`, the pages tree). Other queues of this feature run beside you in trees of their own: edit nothing outside this one.

**Why.** Pass b (`specs/488-money-horses-arms-street-food/passes/b-arms-1-swords.md`, `-2-sword-work-and-armor.md`, `-3-second-hand-and-leads.md`) searched the archive under three keys and stopped early when the search was killed for memory. KEY=488-arms was finished (its third batch added nothing: leave it). KEY=488-arms-work was stopped after 2 batches, the second still adding a bearing source; KEY=488-arms-words after 1.

## The job

1. Read the pass files, for what the searches already found and which sources the pass opened. The searches' own words, from the pass's session log, are below: use them as they stand.
2. For each key in turn, in the order below, run the command. Under a KEY a call never prints a source it has already shown, but a key's list lapses after a day, so the pass's own batches will print again: leave out what the pass files already read. Ask for the rest in one large batch, `LIMIT=500 RECORD_LIMIT=200`, as queue 1's session did (one load of the model a key, and it was not killed); then call the key once more, and go on until a call prints no new source. Send each output to a file in your scratchpad and read it there.
3. ONE ARCHIVE SEARCH RUNS AT A TIME ON THIS MACHINE (its model takes 1.1 to 1.4 GB; several research sessions run at once today). Run every `make research-search` and `make semantic-find` under `flock /home/agent/.cache/l7r-archive-search.lock`, as the commands below do, never two of your own together. Another queue's search may hold the lock for some minutes: that is a wait, not a fault. Where a guard refuses `flock`, run it without and say so in the file. Run each search in the background and wait for its notice (the first in a tree may also build the search program), never under a timeout.
4. If a search is killed for memory, do not start it again at the same size: record how far it came, and go on.
5. Read what bears as the pass read it: the passage itself, its place and its date. Scan each printed source's full text (`/diagram/.tooling/source-archive/<hash>/`) for the words beside a price, a wage or a count, and read the passages found. Say in the file how the sources were read; a scan is not a reading end to end. A garbled text layer is read on its page image.
6. Write `specs/488-money-horses-arms-street-food/passes/b-arms-4-archive-followup.md`: for each key, every batch read with its count and what is left, each bearing source with its key or address and archive hash, its verbatim passage (with a translation marked as one), place, date, its limits, and which of the issue's questions it bears on; what stays SILENT; and the leads not tried. Mark every sum of your own "(arithmetic)". These are leads for session S2, not citations. Never edit the pass files. Keep it under 20,000 bytes, or cut it into two parts at a heading.
7. Tick nothing. Commit in this tree, the message opening `488: `, and end. Do not push. Your last message is one paragraph.

## The searches

**KEY=488-arms-work** (Q2 and Q4: the work in a sword, pawned and second-hand arms; 194 sources unprinted, 2026-12-14):

```
flock /home/agent/.cache/l7r-archive-search.lock make research-search LIMIT=500 RECORD_LIMIT=200 KEY=488-arms-work Q="How many days did a swordsmith take to forge a blade, what did tamahagane steel, polishing, scabbard and hilt work cost, and what did a pawned or second-hand sword or armor fetch?" Q_JA="刀鍛冶が一振りを鍛えるのに何日かかったか、玉鋼・研ぎ・鞘・柄巻の代金、質入れした刀や古道具の具足の値段" Q_ZH="打造一把腰刀需幾工，刀匠工價，典當刀劍盔甲的價錢" TERMS="研賃;鞘師;柄巻;質|刀;古道具|刀;刀|質入;玉鋼|値;刀|日数;本阿弥|折紙;折紙|代金;当世具足|両;御貸具足;腰刀|工;質|腰刀"
```

**KEY=488-arms-words** (Q1 and Q3: prices under the words the first search left out; 157 unprinted):

```
flock /home/agent/.cache/l7r-archive-search.lock make research-search LIMIT=500 RECORD_LIMIT=200 KEY=488-arms-words Q="the price of a tachi, uchigatana, helmet or armor bought or ordered by a samurai or a domain" Q_JA="太刀・打刀・鎧・兜・拵・鍔の代金、武器講" Q_ZH="鐵甲、鐵盔、刀劍的價銀，造甲工料" TERMS="太刀|代;打刀|文;鎧|両;兜|両;拵|代;鍔|代;武器講;鐵甲|銀;盔|兩;甲|工料"
```

**What the pass left SILENT, so what to look for hardest:** an origami's value against a price paid; smith-days a blade; tamahagane a blade; the guard maker (鍔); munitions armor (okegawa-do, 御貸具足) and what a domain spent on it; a used or pawned sword's or armor's price against new; how often ronin and poor samurai pawned or sold their swords; a sword sold in a Qing market.
