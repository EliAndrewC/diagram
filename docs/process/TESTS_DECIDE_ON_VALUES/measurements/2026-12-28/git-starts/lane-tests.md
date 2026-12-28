# Where the processor time of `lane`'s tests goes (S2333, measured 2026-12-28)

`lane`'s test program, 189 tests, one at a time (`RUST_TEST_THREADS=1`), with timers put into the code for the count and taken out again: each
test's thread and each step of the line's drawing read their own processor clock, and `getrusage` told the program's time and its
children's after each test. The host's load was 88 before the change and 44 to 47 after, and the same work took over twice as long at the
higher, so the shares below compare and the seconds do not.

## The whole program, before the change: 8.1 processor s at load 88

| | own s | in child programs s | share |
|---|---|---|---|
| `segment` | 4.8 | 0.7 | 68% |
| every other module | 0.7 | 1.9 | 32% |

- **The 1.5 s nothing accounted for are child programs.** S2301 put 0.8 of the crate's 4.9 s to them. They take 32% of the whole, 1.6 of those
  4.9 s, and three quarters of what the other modules take, themselves a third of the whole.
- Two tests make half of the children's time: `quiet_job`'s of a filing that failed in a script (0.73 s: seven shell scripts with `make` in
  each) and the `e2e` one of `make builders-set` (0.62 s). S2347 holds them.

## What a drawn line costs, in `segment`'s own time

109 tests draw 244 lines, 2.2 each.

| step | share of the steps' time, before (one run) | after (two runs) |
|---|---|---|
| the built-in template read by `minijinja`, once for each line | 34% (355 readings in a run) | 7% (120 a run, of tests that give a text of their own) |
| filling it, 1,607 times, 85% of them for the drafts checked, some 150 lines each | 21% | 25% |
| the logs, the told clone, the pool's record and the settings | 45%, no step above 9% | 68%, none above 12% |

- `make test-times`, each test alone: 21 tests of `segment` took over 0.1 s before the change, at a load near 50, and 4 after it, at a load near 100.
- `minijinja` is built unoptimized (502 T02), as a refresh of the status line reads one template. A test program read it for each line.
- Small files are the smaller part: a line reads some 15 (30 `read` calls above the timers' own), which is under 1 ms.
