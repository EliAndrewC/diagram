- `make guard-log GUARD=gm-tree SINCE=<date> [EVENT=blocked|escaped]` - the guard's firings; read each blocked one for whether it
  was a write in the tree, and each escape for whether the GM had asked.
- The bound: the log keeps about a month, so a run counts from its oldest row and not from `SINCE`.
