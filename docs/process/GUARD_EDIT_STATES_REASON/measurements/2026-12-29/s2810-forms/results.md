# The forms a program spells a command in (S2810, 2026-12-29)

`replay.py` asks `develop`'s kept guard (ee04829230, release build) and the guard built from this change (debug build) about each distinct
Python command of seven days' transcripts that calls a runner of commands, the `exec`, `spawn` and `asyncio` ones now among them:
`make-only-hooks` (a guard file written), and `gate-write-hooks` with a `make done` seen running in `/diagram`, every builder's tree named
in the command read as that one. Those a change reaches most are judged first.

Judged: 482 of the 3,300 commands, the 1,633 a change reaches most standing first; the run was stopped there, the machine at its
memory cap and memguard killing processes. The rest are not judged.

| guard | passes both | refused by both | newly refused | newly over 20 s | over 20 s with both or the old |
|---|---|---|---|---|---|
| guard-file | 477 | 4 | 0 | 0 | 1 (old passed, new gave none) |
| gate-write | 365 | 57 | 5 | 5 | 50 |

(The guard-file row's 1 is counted in the last column.) The 5 newly refused by gate-write were read: 4 run `make record-checked` from
a program, which writes a tracked record, and 1 runs `git rm` on the gated tree. A shell running the same is held, so each is right.

Seconds, both builds at loads of 31 to 96, so no measure of the change's own cost: guard-file median 0.22 old and 0.36 new, 99th
2.29 and 5.36, slowest 14.79 and over 20; gate-write median 0.55 and 0.81, 99th 20 and 20. The gate-write times are the gate's tree
check, asked with a 20 s limit, which the old guard meets too. The replay ran a build that asked that check once for each line a
program runs; it is now asked once a tree a call, and the replay was not run again after that change.

A call of one program line with two loops of 20 words each (64 lines judged): 0.084 s by the old guard, 0.158 s by the new one, at a load of 31.

The forms themselves are rows of `the_forms_a_program_spells_a_command_in_are_read` and, under a running gate, of
`a_command_a_python_program_runs_is_held_as_the_shell_s_is`, which failed on the old code.

Of the 482 judged, 2 call an `exec`, `spawn` or `asyncio` runner. What the 5 gate-write commands newly over 20 s would have been
told is unknown. The replay also left `l7r-gate preflight` processes running after the guard that asked had been killed at its limit
(S2821): run it again only with each case in a process group of its own, ended with the case.
