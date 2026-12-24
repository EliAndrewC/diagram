- The guard log (`make guard-log GUARD=guard-file SINCE=<YYYY-MM-DD>`), one row a firing: `count.sh <since> <until, left out>` counts
  the rows whose rule is `recipe-comment-substitution`, and prints the first firing it read, since the log may begin after `<since>`.
- The comments are read from the tracked Makefiles by a pattern of the script's own, not the guard's detector, so it also counts a
  string that closes on a later line, which the detector does not see.
- No refusal in a window does not say no hazard was written: an edit whose new text holds no `: "` line is not judged.
