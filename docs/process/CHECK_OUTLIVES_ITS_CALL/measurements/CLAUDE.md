- The held calls of a day, how many were cut with their run going on, and what the next ask of each found, by the commands in a run's
  commands.txt.
- The bounds: only runs whose cut line shows a process id can be matched. A next ask that found another run is not shown to be a fault: the
  code may have moved between the two.
- `2026-12-23/502-t47-cut-waits/` - the checks cut while they waited for a compile place, and whether the next call joined the same run;
  its `calls.py` and `cuts.py` are what a run uses.
