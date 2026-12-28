# S2632: the misread commands asked again, measured 2026-12-28 at about 20:05 UTC

Method: S2621's `replay.rs.txt` (`../s2621-outside-tree-refusals/`) run on two inputs, the guard's code as S2632 hands it in (the old code's answers of `passed.py`'s input: 19:38 UTC). It asks
`builder-confine` alone, with the disk as it stands now, so a file made or gone since may count wrongly.

1. S2621's own input, the refusals logged. Of the 73 of 12-22 to 12-28 that S2621 left, 66 are refused; 13 of 12-28's 15. No command that
   passed before is refused.

| logged | form | now |
|---|---|---|
| 12-23T12:23, 12:29 | a program on its own report in the common git directory | refused as logged: main-tree-hooks had rewritten the `cd` to `coordinator/.git`. As typed it passes (`a_program_in_the_common_directory_is_judged_by_what_it_writes`, `main_tree_hooks/tests.rs`) |
| 12-25T07:01 | `cd -` | passes |
| 12-25T07:51 | `[ a \> b ]` | passes |
| 12-26T18:11 | `subprocess.run(['tail', '-c', n, f])` | passes |
| 12-26T21:08, 12-27T16:00 | a log only read or named | passes |
| 12-28T03:48 | `cd $_` | passes |
| 12-28T11:14 | a heredoc in a heredoc | passes |

   Of the 66, by S2621's reading: 45 needed; 9 on the builder's own tree's build folder or git directory, a reason owed; 10 correct work, a `cd` that
   may fail with the shell in a tree before it, which `|| exit 1` clears; and the pair of 12-23, correct as typed.

2. `passed.py`: commands of 12-22 to 12-28 not refused then, of 152,574 in 2,829 transcripts with a brief: all 991 that hold `cd -`, `$_`, `\>`
   or `\<`, 6,000 others with an escape or a heredoc, 3,000 others at random (seed 1). 91 of the 9,991 come from transcripts where a brief's
   pattern stood and no brief, and are left out below. `compare.py` sets the new answers beside the old.

| of 9,900 | |
|---|---:|
| refused by the old code, asked today | 21 |
| refused by the new code | 20 |
| newly refused | 0 |

   The one that passes now is the command of 12-25T07:51 as typed. The 20 were each read. 19 write where the task may not: 7 a `/tmp` file whose
   name says no task of theirs, 7 the home directory, 5 another tree. One runs `make builder-brief` in another tree. None is misread in one of
   S2632's forms. Of the 20, 11 ran with the shell in the
   coordinator's tree; why each passed then was not looked into. Most `$_` stand in a heredoc's or a quoted program's text.
