Drawing settlements by hand was given up for generating them, so an hour spent fitting an old map to a new rule was spent on
something about to be replaced.

- **`never_drawn`: an exhibit shows what was made then.** Drawing it with today's engine would show neither that nor a map made to
  today's rules.
  A rule learned on a map drawn by hand taught the next map nothing, and the engine was free to change once no old map had to stay as it was.
- **`tree_decides`: how a map was made and whether it is kept current are two questions.** A compound is small enough that drawing
  it by hand is a fair way to make one, so hand-drawn sheets are kept live.
- **`folder_moves`: what is ignored and what is walked follow from the tree**, so a move is the whole change.
- **`file_read_only`: the frozen files never change, so a test may rest on them**; one that expects them to pass would tie the
  engine to them again.
