# What the words of the guards' messages cost, and what S140's rewording takes off (2026-12-28)

Load this file when: you are cutting a guard message, or judging what S140 saved.

- **Window**: the four days 2026-12-24 to 12-27, every transcript under `~/.claude/projects`, read by 494 T15's `extract.py` and `rank.py`
  (`specs/closed/features/494-lane-builder-followups-5/measurements/2026-12-25/494-t15-hook-output-cost/`), their dates moved. Its units hold
  here: a token is 2.18 characters, weighted 1.25 once and 0.1 for each later turn that carries it. The forced turns are left out.
- **All messages**: 739 wordings, 5,101k weighted tokens a day in words alone. 123 pass 1,920 a day, a review's break-even over 30 days, and carry 95%.
  T15 counted 67 beside its fifteen, over ten quieter days.
- **The costliest**: builder-confine's 8,000-byte read, 1,098 a day and 1,259k. The first 58 lines: `words.txt`.
- **Of the 123**: S137 and S139 had reworded or quieted most of the next costliest by this day; some are the laptop's own hooks; the owed list and the lane's news
  carry another record's words. None of those was touched here, nor finished-run's notice: that a run is NOT still running is what it is for.
- **Reworded here**: messages read 2,797 times a day at 2,122k. The changed format strings went from 10,634 characters to 8,476 (20%). At each
  message's own count that is about 299k weighted tokens a day (`save.py`), an estimate: `delta.txt` holds the characters taken from each, by hand.
- **Sent again unchanged**: of the reworded refusals, archive-first's apart since its second fetch passes by design, 6 of 5,379 (0.1%).

To run again: extract to `ev0.jsonl` and on in one folder, `rank.py` beside them reading that name, then `words.py` and `save.py`, dates moved.
