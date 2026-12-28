# `l7r_guard_run_state` cut in two for its test program: weighed again and left whole (S2264)

2026-12-28. **Answer**: no. The cut spares 0.52% of the builders' compile minutes over the hours S2237 read, but 0.27% over the hours since the
guard's crates are compiled unoptimized in test builds (S1906, 2026-12-26 12:37:30Z), which is how they are compiled now. The least cut ever
built saved 0.45%.

Minutes are of single compiles in builders' trees, modeled by lines as in S2237; nothing was compiled for the replay.

| hours (UTC) | test program | spared | of all builders' minutes | in changes of 1-10 code lines |
|---|---|---|---|---|
| 12-25 22:00 to 12-28 04:00, S2237's | 87.7 min, 90 compiles | 35.5 | 0.52% of 6,865 | 1.3 |
| 12-26 12:37 to 12-28 05:30, since S1906 | 29.2 min, 59 compiles | 10.7 | 0.27% of 3,938 | 0.0 |

- The cut priced: `pair`, `engine_freeze`, `phase_source`, `new_file`, `blocked_fetch` and `agent_stall` (8.4k lines), which `l7r_guard` alone
  uses, out of the rest (10.5k), of which `builders`, `questions` and `command_rules` use parts. By its users it is a fair cut; three others
  priced beside it do no better (`replay.txt`).
- For the crates above it saves almost nothing: of 18 commits to its library since S1906, 10 edit the upper piece alone, and they would spare
  3 builds, since most edit something else under those crates as well.
- The saving is spread: 6.9 of the 10.7 minutes are left without the two largest tasks (`spread.txt`).
- The cut was built in a tree and its tests were green (257 before, 149 and 108 after); it was then taken out. It asks a new crate's name of nine
  lists in code and scripts and of some 40 documents and decision files.
- S2263 found the same of `l7r_guard_command_rules`, whose tests S1594 made cheaper: `../standalone-s2263-command-rules/results.md`. S2237's `cuts.py` over the later hours, for
  14 crates, is in `cuts-after-s1906.txt`.

## Limits

- The later window is 41 hours. No build was timed; S2237's trial gave about three quarters of what its model did, so the true saving is
  likelier under 0.27% than over it.
- `replay.py` and `spread.py` take a tree with the crate whole.
