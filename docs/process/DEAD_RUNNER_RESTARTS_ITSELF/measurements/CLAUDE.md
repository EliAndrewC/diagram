- Each restart of a runner and each `gave-up` line: which runner, who restarted it, whether it was killed or stopped on an error, and the
  seconds from an error's `stop` line to the line that answers it. The script is in a run's `commands.txt`; it reads the lane's log, which
  is not versioned.
- The bound: a kill leaves no line, so its seconds are blank, and a runner that died and was never restarted is not seen.
