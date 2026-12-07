# 477 T120: why lane's test binary key did not stand when only its CLAUDE.md moved

Measured 2026-12-07 in the pool tree `/diagram/.worktrees/b1`, at `908472b864` (477 T117's fix landed in it as `0d424d9e31`), one
cargo job at a time. Asked by 477 T117's record (`dev/measurements/2026-12-07/477-t117-claude-md-keys/record.md`, run 3): one
appended line of `rust/gate/crates/lane/CLAUDE.md` ran all of lane's tests again, 60.0 s against 0.8 s standing, though
`rust/gate/CLAUDE.md` says a moved key's build runs nothing when that binary already passed.

## Answer: the key's inputs, not the binary's bytes

The binary key (`rustc/kept.rs`'s `binary_key`, through `run_key`) hashes the compiler, each test binary's bytes, AND every input
of the crate's tests that is not a `.rs` file, plus everything under a declared read:

```rust
for (path, id) in inputs(root, manifest, Reads::Tests, &kept.all, &kept.ids) {
    if !crate::checks::has_ext(path, "rs") || declared.iter().any(|d| under(path, d)) {
        hash.extend(format!("{path} {id}\n").into_bytes());
    }
}
```

At T117's base (`git show 15eaacc672:rust/gate/crates/rustc/src/rustc/kept.rs`, lines 537-549 and 689) `inputs` took every file
the crate's directory holds most nearly, `CLAUDE.md` with them. So the CLAUDE.md's content id moved the binary key as surely as
the first key: the binaries were the same and the key was not, so `binary` kept no line for it and the tests ran.

Three pieces of evidence that the bytes did not move:

| what | method | figure |
|---|---|---|
| T117's run 3 compiled nothing | `.git/l7r-events/*.jsonl`, the `Phase` rows of clone `/diagram/.worktrees/b2`, crate `rust/gate/crates/lane`, 2026-12-07 (UTC) | run 1: `build` 16:25:01-16:27:03 `compiled` 6, `test` 68 s; run 3: `build` 16:28:20, 0.0 s, `compiled` **0**, then `test` 16:28:20-16:29:19, **59 s** |
| cargo cannot see a CLAUDE.md | `deps/l7r_gate_lane-1aefbd9efb9b44ee.d` in `/home/agent/.cache/l7r-cargo-target/b1/debug` (the dep-info cargo fingerprints the test unit on) | 237 lines, every one a `.rs` source; no `CLAUDE.md`, no `.toml` |
| the binary is the same after the edit | `sha256sum` of that test binary after run 1, then after run 3 below | `c53275176b86...0b99` both times (37,791,896 bytes) |

A `compiled` of 0 means cargo's JSON named no artifact not `fresh` (`phase::compiled`), so no unit was rebuilt or relinked: the
binary file the key hashed was the very one that had passed.

## After 477 T117 (this tree)

`make rust-test CRATE=rust/gate/crates/lane`, `/usr/bin/time` around each:

| run | what moved | outcome | wall |
|---|---|---|---|
| 1 | (first run in the tree) | 959 tests, 30.98 s of tests | 120.12 s |
| 2 | nothing | `test unchanged ... its last green result stands` | 0.85 s |
| 3 | one empty line appended to `rust/gate/crates/lane/CLAUDE.md` (restored after) | `test unchanged ... its last green result stands` | 0.41 s |

T117's `changed::notes` filter sits in `inputs`, which both keys read, so a CLAUDE.md now moves neither: run 3 stands at the first
key and never asks the binary key. T120's question is answered by T117's fix; nothing is left to fix for CLAUDE.md.

## What else moves the binary key when the bytes do not (priced)

Method: every `Phase` row of `.git/l7r-events/*.jsonl` (read as text, `grep -a`; 46,173 single-crate `build`/`test` rows,
2026-11-20 to 2026-12-07), sorted by clone, crate and start, and each green `build` paired with the `test` row that follows it
for the same clone and crate (22,120 pairs). A pair whose build has `compiled` 0 is a test run whose binaries were byte for byte
the last build's: whatever ran it was the key's other inputs, a red or unkept last result, or a fresh run.

| build's `compiled` | test runs | test seconds | green |
|---|---|---|---|
| 1 or more | 12,898 | 141,495 | 10,643 |
| none named | 5,734 | 25,520 | 4,351 |
| **0** | **3,488** | **32,844** | 3,335 |

The 3,488 compiled-nothing runs (2026-11-27 on, when `compiled` began) by crate, the largest:

| crate | its declared reads | runs | test s | of which `check-tier` |
|---|---|---|---|---|
| `rust/gate/crates/checks` | `.` | 1,155 | 9,072 | 1,111 runs, 8,732 s |
| `rust/gate/crates/task` | `specs/`, `Makefile` | 773 | 8,414 | 616 runs, 7,217 s |
| `rust/gate/crates/lane` | `Makefile`, `.claude/agents/tier-cycle.md` | 316 | 4,217 | 13 runs, 784 s |
| `rust/guard/shared` | `tests/hooks/`, `Makefile`, `scripts/`, ... | 345 | 4,147 | |
| `rust/guard` | `tests/hooks/`, `Makefile`, `scripts/` | 277 | 2,646 | |
| `rust/gate/crates/rustc` | `tests/fixtures/rust/fixture/`, `.cargo/` | 211 | 1,865 | |

- THE NON-`.rs` OWNED FILES AND THE WORKSPACE MANIFESTS (the class T117's CLAUDE.md belonged to): the twelve crates that declare no
  read (`arbiter`, `archive`, `bundle`, `diffrun`, `downloads`, `measure`, `owed`, `record`, `research`, `semantic`, `trials`,
  `uncited`, and `rust/phases`) can rerun on compiled-nothing builds only for these, a red or unkept last result, or a fresh run:
  72 runs, 164 s of 2,800 runs and 8,623 s. 33 commits moved a workspace manifest since 2026-11-20 (`git log --no-merges
  --since=2026-11-20 -- rust/Cargo.lock rust/Cargo.toml clippy.toml .cargo/config.toml`: 24 the lockfile alone, 6 both, 3 the
  manifest). Ceiling of leaving them out of the binary key: 164 s in 11 days. NOT FILED: below a task's own cost.
- THE DECLARED READS: the rest is crates whose declared reads moved, which the key must hash - a test reads them at run time. The
  lever there is their breadth. `task` declares `specs/` for ONE test (`research_boxes.rs`'s live-tree test, line 94: every
  `specs/*/tasks.md`), so every tick or `make task-add` anywhere reruns all of `task`'s tests; 616 of its reruns, 7,217 s, fell in
  the correctness tier, the stage the GM asked to be fast. FILED: 477 T121.
- `checks` reads `.` for its tree-wide document checks: legitimately whole-tree, and its 8,732 s at `check-tier` are the cost of
  those checks. A key per test (only the tests whose reads moved rerun) is the general lever; FILED with these figures: 477 T122.

## Commands

```
make rust-test CRATE=rust/gate/crates/lane                       # runs 1-3, /usr/bin/time -f "WALL %e s"
sha256sum /home/agent/.cache/l7r-cargo-target/b1/debug/deps/l7r_gate_lane-1aefbd9efb9b44ee
grep -o '[^ ]*CLAUDE[^ ]*\|[^ ]*\.toml' <that>.d                  # none
cat .git/l7r-events/*.jsonl | grep -a '"ev":"Phase"' | grep -a '"step":"\(build\|test\)"' \
  | jq -R -r 'try (fromjson | select(.src=="rust" and (.crates|length)==1)
      | [.clone, .crates[0], .t0, .step, (.code|tostring), (.compiled|tostring), <t1 - t0 s>, .make] | @tsv) catch empty'
# then: sort by clone, crate, t0; pair a code-0 build with the next test of the same clone and crate; sum by compiled, crate, make
```

A plain `cat *.jsonl | grep` stops at the first log grep takes for binary ("Binary file matches") and yielded 1,146 rows of two
days; `grep -a` reads all 46,173.
