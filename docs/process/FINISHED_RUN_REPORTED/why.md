A session told its reader that a gate was "waiting" when it had failed four hours earlier: it had missed the one notification
of the end, and nothing else said so. The watch on stalled agents reads agents' transcripts, never a background command.

- `told_once`: the two moments are where a wrong claim would follow: as a session takes up its next work, and as it closes a
  turn on what it believes. Once is enough, since the fault was not knowing. The age is said because the reported failure was
  hours old. A session that saw the run end is told all the same: the guard does not know what the session has read.
  - The code falls short of the rule in two ways, each a fault filed for the code. At a turn's end its line is plain output,
    which reaches no model, and where the same turn's end is refused over a live run the line is dropped; the run is marked told
    both times, so the next prompt says nothing. And it knows only `make done`, the one target that records its run, and of
    those only the tree's newest, so any other background run, or the older of two that end between two reports, is never said.
- `own_tree_run`: every tree of the repository writes its runs to one store, so the store's newest run is often another tree's.
  Each tree therefore keeps the name of its own last run, and its own mark of what was told. The mark is
  the tree's because the run it names is the tree's. Why a second session in the same tree is not told as well is unexplained.
- `report_only`: a session may rightly end a turn after a failed run, by reporting it, so a refusal would punish the wrong
  thing.
