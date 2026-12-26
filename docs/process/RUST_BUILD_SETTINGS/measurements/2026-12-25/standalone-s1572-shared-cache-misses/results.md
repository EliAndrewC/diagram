# Why does the shared compiler cache serve almost nothing? (S1572)

2026-12-25. **Answer**: each tree's own libraries hold that tree's path, so the same source gives different bytes in each tree. sccache's key
for a crate holds the bytes of the libraries it is built on. A crate built on any library its tree compiled for itself is therefore missed.
With both paths taken out, two trees' libraries are the same and all 9 compiles tried were served. The cache is kept.

## The share served

13 of 1,146 compiles, 1.1%, in 57 first builds from 2026-12-25T21:29Z to 2026-12-26T01:32Z, against the 19% needed. No build was served
more than one. S1527's own two test builds (0 of 32, then 32 of 32) are left out.

## The cause

The library metadata files (`.rmeta`) that two or more of ten builders' trees hold under one name:

| crates | names | same bytes in every tree | differ | of those, every copy holds its own tree's path |
|---|---|---|---|---|
| ours | 150 | 0 | 150 | 149 |
| outside | 175 | 151 | 24 | 0 |

A name carries the crate, profile and features, not the source, so some of the 150 differ in source too. `l7r_base` shows the path alone at
work: five trees held it at one size, 644,475 bytes, with five contents. Two of them differ in 660 bytes; the words that differ are source
paths, `/diagram/.worktrees/b1/rust/...` against `b2`. `SCCACHE_BASEDIRS` takes the path out of the key's words, not out of the libraries.

**Why the trials hit.** In S158 the second tree's libraries had themselves been served from the first's (`w-prime-b` in its `q5.sh`), so the
bytes were the same. S1527's test was two cold builds of one tree. A real tree comes with libraries it compiled itself.

## What a mend could bring

At most 113 of 303 library compiles in first builds repeated another tree's (S1572's task file), 37%. At S158's costs a build served so
takes about 14% less CPU (61% of 37, less 14% of 63). That is an upper bound.

## The mend, built and tried

Every compile of a tree a task holds goes through a small wrapper (`one-path.sh`, written by `rust/gate/crates/rustc/src/rustc/shared.rs`) that
has the compiler write `.` for the tree and `./target` for its target directory. Two exports of one commit at two paths, each built by itself
(`two-trees.sh remap`, `l7r_gate_plan` and all below it, 37 compiles), then one shared crate edited alike in both:

| paths replaced | libraries that differ between the two | served in the second tree after the edit |
|---|---|---|
| the tree's | 32 of 72 | 0 of 9 |
| the tree's and the target directory's | 0 of 72 | 0 of 9 |
| both, and both left out of the key (`SCCACHE_BASEDIRS`) | 0 of 72 | 9 of 9 |

- The first still differed because serde includes a file its build script writes in the target directory, and every crate above holds its hash.
- `OUT_DIR` joins the variables that keep a crate its tree's own, as `CARGO_MANIFEST_DIR` does: the target directory is out of the key now.
- The built program itself, in pool tree b9: `l7r_base` and all below it built twice, its fingerprints taken out before each, 0 of 26
  compiles served, then 26 of 26 (the `shared-build` lines of 02:46Z and 02:56Z). No library it made holds a tree's path.
- Cargo does not count the wrapper as a change: taken away, nothing compiled again. So old libraries would have stayed as they were. Their
  fingerprints are taken out once in each tree, and all 37 compiled again in place, no file more in the target directory (112 before and after).
- That is one cold build in each builders' tree, spread over what its tasks compile.
- Coverage builds do not go through the wrapper. Panic and compiler messages from another crate's file name it `./rust/...`, from the tree's root.

## The share it would have served

The mend is not landed yet, so the share is a replay (`replay.js`) of the first builds whose lines name each compile (from 2026-12-25T23:15Z
to 2026-12-26T02:12Z). A library compile counts as served where an earlier first build had compiled the same crate, profile, features and content
over dependencies of the same content.

| first builds | library compiles | served, strict to upper bound | of their seconds |
|---|---|---|---|
| all 43 | 848 | 149 to 196, 17.6% to 23.1% | 11.5% to 16.0% |
| the earlier 21 | 442 | 14 to 59, 3.2% to 13.3% | 2.3% to 9.3% |
| the later 22 | 406 | 135 to 137, 33.3% to 33.7% | 26.9% to 27.1% |

The earlier half begins with nothing to be served from, since no line before it names its compiles; the later half is nearer what a day would
show. It is over 19%, so the cache is kept. One build, S1782, is 39 of its hits; without it, 26.4% to 27.0%. At S158's costs a third served is
about 11% less CPU for a first build by count, 6% by seconds. The lines give a dependency's content only once a build has compiled it; the
strict figure takes one known on one side alone as different.

The real share is read once more after the landing (S1811), and at 19% or less the cache is taken out.

## Method

The share: `hits` and `misses` summed over the `Phase` lines with step `shared-build` in `.git/l7r-events/*.jsonl`, task S1527 left out.
The table: `same-libs.sh b1 b2 b3 b4 b5 b6 b7 b9 b10 b11`, at 2026-12-26T01:31Z; the trees go on building, so a later run will differ.
That sccache hashes the libraries a crate is built on is its documented way; the trial of the mend above shows it.
The trial: `two-trees-setup.sh`, then `two-trees.sh remap`, on commit 432ea0a100. The replay: `node replay.js <cargo metadata of rust/>
2026-12-26T02:12:48Z .git/l7r-events/*.jsonl`, one row a first build, which may be several cargo calls; its dependencies are those of that commit.
