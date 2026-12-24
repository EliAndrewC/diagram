- The guard log (`make guard-log GUARD=wakeup SINCE=<YYYY-MM-DD>`), one row a firing: `count.sh <since> <until, left out>` counts the
  rows by event and rule, and prints the first firing it read, since the log may begin after `<since>`.
- A firing that names no session is no recorded tool call; it is counted apart.
- The log holds refusals alone, so it does not say how many wakeups were set, nor that none was tried.
