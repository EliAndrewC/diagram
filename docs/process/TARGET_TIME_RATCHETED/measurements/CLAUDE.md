- A run asks whether the check still judges anything: `commands.txt` holds the commands, `found.txt` what they printed. Run them
  from the checkout, `SINCE` set to the time of the last verdict the run before found.
- Its limits: the times are raw, with no slowdown taken out, so a `make quick` run counted at or over 15 s might have passed net of
  load. A `make quick` with no phase line in the event log is not counted.
