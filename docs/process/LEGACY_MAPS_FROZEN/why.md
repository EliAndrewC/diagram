Drawing settlements by hand was given up for generating them, so an hour spent fitting an old map to a new rule was spent on
something about to be replaced.

- **`never_drawn`: an exhibit shows what was made then.** Drawing it with today's engine would show neither that nor a map made to
  today's rules.
- **`converted_not_mended`: conversion pays the whole debt once.** Mending pays for each rule, on each map, and every engine
  change has then to leave the old maps as they were.
- **`tree_decides`: how a map was made and whether it is kept current are two questions.** A compound is small enough that drawing
  it by hand is a fair way to make one, so hand-drawn sheets are kept live.
- **`folder_moves`: what is ignored and what is walked follow from the tree**, so a move is the whole change.
- **`file_read_only`: the frozen files never change, so a test may rest on them**; one that expects them to pass would tie the
  engine to them again.

The border: where a new rule is built, and what is written of the maps it leaves behind, is `NEW_RULE_LANDS_IN_GENERATOR`'s.
