# When promotion built its own tools, and what building fewer is worth (494 T34)

2026-12-25. Question, asked on 2026-12-17: when does the correctness tier (promotion) build `l7r-gate`, `l7r-guard` and `l7r-rust` in the
optimized `tool` profile, and what would each of three ways to build less be worth? Nothing was changed.

**Answer.** It built them whenever a snapshot changed a crate they are made from, and the run stood still meanwhile: 236 of 1,285 minutes in
the day and a half before the task was filed. The third way, running develop's kept build, has since been made (`a209f79190`, 2026-12-24,
finished by `2995c0a386`). In the 79 runs since, promotion built no tool. None of the three has anything left to save, and nothing is filed.

## Before the task was filed: 2026-12-16T00:00Z to 2026-12-17T14:35Z

226 runs, 1,285 minutes. 126 of them built at least one of the three tools, for 238 minutes in all. A building run stood 0.8 minutes at the
median, 5.9 at the 90th percentile, 12.0 at most.

| program | runs whose snapshot changed a crate of it | of them, runs that built it | their minutes | runs that changed none | of them, runs that built it | their minutes |
|---|---|---|---|---|---|---|
| `l7r-gate` | 134 | 110 | 109.6 | 92 | 7 | 1.1 |
| `l7r-guard` | 80 | 72 | 90.1 | 146 | 7 | 0.5 |
| `l7r-rust` | 68 | 58 | 36.1 | 158 | 17 | 0.2 |

All of it is blocking for the run: 236 of the 238 minutes had no test and no test build beside them. Whether anyone waited for the promotion
itself was not measured. Waits for a compiler token are not in these figures.

The task's two examples hold. check-3020 built for 1.4 minutes (gate 0.73, rust 0.64, guard 0.05) and check-3021 for 2.8 (gate 1.49, rust 1.17,
guard 0.10).

## The three ways, priced on that window

| way | minutes it could save, of 238 | what it costs | now |
|---|---|---|---|
| 1. No build where the snapshot changed no crate of the tool | 2 | nothing | nothing left to save |
| 1b. The same, a change in a crate the tool only builds on let pass too | 143 | such a change is first run by the tool after the promotion | nothing left to save |
| 2. A cheaper profile for the tier's own build | under 238; the share not measured | slower checks; the program still compiles and links | nothing left to save |
| 3. Develop's kept build in every case | 238 | a changed tool first judges the batch after its own | **made 2026-12-24** |

In 1b, `l7r-gate`'s own code was by then mostly in crates of its own (land, lane, task), which count here as crates it builds on. 109 of its
minutes are of that kind, so 1b would have passed over most edits of the tool itself.

Way 2 was not timed: this tree compiles nothing, and no record compares the two profiles on the same edit. It no longer needs timing here.

## Since then

| window | runs | runs that built a tool | minutes building | of them with nothing beside | runs' minutes |
|---|---|---|---|---|---|
| 2026-12-23T17:00Z to 2026-12-24T18:22Z, before the change | 192 | 35 | 97 | 96 | 1,124 |
| 2026-12-24T18:22Z to 2026-12-25T13:30Z, after it | 79 | 0 | 0 | 0 | 833 |

The change had work to do in the second window: 67 of its 79 snapshots changed a crate of `l7r-gate`, 63 one of `l7r-guard`, 57 one of
`l7r-rust`. No attempt log has a check left out because the kept tool did not know its command (`not run in promotion`).

What stands before the first test now, over the 77 of those 79 runs that ran one: 392 minutes, of which compiling test programs is 292 (75%),
waiting for a compiler token to build them 40 (10%), asking what to build 6 (2%) and the rest 53 (13%). All of it is blocking for the run. Waiting
for tools and building them is 0. 516 T55 (`14c6045137`) already acts on the test programs' part.

## Method and limits

    D=docs/process/TOOL_BUILD_SHARED_BY_CONTENT/measurements/2026-12-25/494-t34-tier-tool-builds
    python3 -I $D/tier_tools.py /diagram/.git 2026-12-16T00:00:00Z 2026-12-17T14:35:00Z $D/before-filing.tsv   # before-filing.txt
    python3 -I $D/tier_tools.py /diagram/.git 2026-12-23T17:00:00Z 2026-12-24T18:22:00Z /tmp/q.tsv              # before-change.txt
    python3 -I $D/tier_tools.py /diagram/.git 2026-12-24T18:22:00Z 2026-12-25T13:30:00Z /tmp/r.tsv              # after-change.txt
    python3 -I docs/process/TOOL_BUILD_SHARED_BY_CONTENT/measurements/2026-12-23/516-t51-promotion-tools/first_test.py /diagram/.git 2026-12-24T18:22:00Z 2026-12-25T13:30:00Z /tmp/c.tsv

- Every promotion run that ended in a window is read, none sampled. A run is one attempt.
- A build is a `tool-build` phase of the check tree in `l7r-events/`, inside the run's span in the lane's log. The engines' builds (`l7r-mode-a`,
  `l7r-embed`, `l7r-browser`) are left out: they are not the tools the task names.
- What a snapshot changed is its diff against the develop it was cut from, test files left out. A program's crates come from the snapshot's own
  manifests. A build after a failed snapshot can follow from that one's changes, which may explain the 31 small builds where nothing changed.
- "Before the change" starts where 516 T51's window ends. The change reached the running tier at its commit, 18:21Z, or soon after: no build
  is seen past it.
- 19 hours after the change is a short window, on a loaded machine.
