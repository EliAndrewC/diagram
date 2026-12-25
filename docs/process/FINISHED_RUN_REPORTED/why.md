A session told its reader that a gate was "waiting" when it had failed four hours earlier: it had missed the one notification
of the end, and nothing else said so. The watch on stalled agents reads agents' transcripts, never a background command.

- `told_once`: the two moments are where a wrong claim would follow: as a session takes up its next work, and as it closes a
  turn on what it believes. The turn's end cannot wait for the next prompt, since the session that missed a run's end may get
  none for hours. A line printed there reaches no model; a refusal and added context do. Where another guard refuses or holds the
  call, this line is dropped and the run stays unmarked, to be said at the next moment. Once is enough, since the fault was not
  knowing. The age is said because the reported failure was hours old. A session that saw the run end is told all the same: the guard does not know what the session has read.
  - Each run is said, not the newest alone, since an older failure is as easily reported as going. The older of two records is
    called an earlier run, so that it is not taken for the tree's state.
  - `make done` alone records its result. Any other target's run is noted at its launch and has ended when nothing writes its output
    any more. No hook is given its exit code, so the line claims no green: it gives make's error, or says there was none, or that the
    result is unknown where a later command wrote over the log.
  - A make detached inside a foreground call (`NO_POLLING.untracked_runs` refuses it, `DETACH_OK` lets it through) is held by no
    harness, so no notice wakes the session for it. It is noted from the command, and has ended when no make of its target lives in
    the tree or writes its log. A daemon that the make left on the log does not count, or the end would never be said. Where neither
    a log on disk nor a live make shows the run, it is not noted, since its end would be a guess.
- `own_tree_run`: every tree of the repository writes its runs to one store, so the store's newest run is often another tree's.
  Each tree therefore keeps the names of its own last runs, and its own mark of what was told. The mark is
  the tree's because the run it names is the tree's. Why a second session in the same tree is not told as well is unexplained.
  A background run noted at its launch is its session's to report, so that session is told whoever asks first in the tree.
  A subagent's background run wakes the subagent, so telling its session would name runs that are not its to report.
- `report_only`: a session may rightly end a turn after a failed run, by reporting it, so a refusal would punish the wrong
  thing. The added context also keeps the turn going, but once a run and as feedback, not as an error.
