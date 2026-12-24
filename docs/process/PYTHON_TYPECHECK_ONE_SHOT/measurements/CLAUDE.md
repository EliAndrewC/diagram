- A run asks how often the check failed a `make done` in its life and what it took, and whether the decision is still rightly retired.
  `commands.txt` holds the commands, `counts.tsv` the figures.
- Its limits: the run log records no `make quick`, so a type error caught there is not counted; and a phase's time is kept in whole
  seconds, and for some runs alone.
