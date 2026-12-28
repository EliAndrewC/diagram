# What a small change still compiles (S2213)

2026-12-27. **Answer**: mostly the test program of the crate it changed, which has to be compiled. Beside it cargo compiled that crate's library as
well, for doctests of which there are none: 597 libraries, 84 of builders' 1,407 compile minutes (6.0%) in 27.75 hours, in 152 tasks. That is taken out.

Minutes of single crates' compiles overlap, so they are more than a builder waited.

The two scripts named below, `split.py` and `needless.py`, stand in git at 7c4b4e52b6. `make pace` counts both now (S2227): `small-own-tests-s` and the parts
beside it, for finished tasks of 1 to 10 lines added and taken out together, in all code files. The scripts took the larger of the two, in Rust alone.

## Where the minutes go

`split.py`, tasks with 1 to 10 code lines on `staging` or `develop`; the shares are of the crates' own minutes.

| compiled | 12-26 22:00Z to 12-28 01:45Z, 25 changes, 70 builds | 12-27 08:00Z to 12-28 01:45Z, 3 changes, 15 builds |
|---|---|---|
| the changed crates' test programs | 33.4% | 21.4% |
| the changed crates' libraries | 11.7% | 9.7% |
| other libraries, compiled here | 40.4% | 57.4% |
| other libraries, served by the cache | 14.5% | 11.5% |
| the builds' wall time, a change | 3.2 min | 1.3 min |

- "Other" is both what stands on the changed crate and what was moved by the base; the script does not part them. The later window is three
  changes, of which one (S2172, three crates changed) holds nearly all of that row, so its shares say little.
- What the cache could still serve is small: `make pace` over 12-27 14:00Z to 12-28 01:45Z has `moved-s` 3.6 and `others-new-text-s` 9.9 a task.

## The library nobody asked for

A test run is `cargo test --tests`, but the build before it was `cargo test --no-run` with no `--tests`. Cargo then also builds what doctests would link.
`units.sh`, a function added to the crate, twice each way, two crates (`units.txt`): 2 compiled without the word, 1 with it, every time.

`needless.py`: an asked crate's library, where the crate has no program or `tests/` and no other asked crate stands on it.

| | needless libraries | minutes | of all |
|---|---|---|---|
| builders, 12-26 22:00Z to 12-28 01:45Z | 597 | 84.4 | 6.0% |
| builders, 12-27 14:00Z to 12-28 01:45Z | 253 | 15.0 | 4.0% |
| promotion, the first window | 175 | 22.0 | 2.8% |

The library compiles beside the test program, so a builder's wait falls by less than these minutes; by how much was not measured. Promotion saves nothing: its
fill compiles for the cache each library its tests did not.

## Flags tried for the test program, none taken

`trial.sh`, `l7r_gate_lane_dispatch`, processor seconds (user), load 20 to 35, one run each and two of today's flags (`trial.txt`, and a first run not in it):

| | from nothing | after a body edit |
|---|---|---|
| as today | 20.3, 22.1 | 2.9, 4.5 |
| no debug assertions or overflow checks | 22.4 | 4.3 |
| 16 codegen units | 31.9 | 4.2 |
| `-Zthreads=4`, unstable | had not ended when it was stopped by hand | - |

One run each shows no large gain and no more than that. In the first run's passes code
generation took 4.9 of 13.9 s, borrow checking 3.1 and type checking 2.8.
