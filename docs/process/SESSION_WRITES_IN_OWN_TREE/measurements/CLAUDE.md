- The guard log (`make guard-log GUARD=main-tree SINCE=<YYYY-MM-DD>`), one row a firing: `count.sh <since> <until, left out>` counts the
  rows by event and rule, sorts the `named_refused` ones by what the first write named, and prints the first firing it read, since the
  log may begin after `<since>`.
- A named target under a records directory is work the guard should let through; one in the mirror's checkout is the write it is for.
- A write that passed is in no log, so a count says nothing of what the walk missed.
