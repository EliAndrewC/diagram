- A run asks whether a session's README got into the tree and whether the guard refused rightly: the READMEs tracked now, the ones
  added since the last run, and each firing of the guard read in full for what it wrote. The commands are in a run's `commands.txt`,
  what they showed in its `found.txt`.
- The bounds: a README added and removed between two runs shows only in the git log's additions; a README in a copy under `/tmp` that
  never came back is not seen; the guard log lists only the firings it still keeps.
