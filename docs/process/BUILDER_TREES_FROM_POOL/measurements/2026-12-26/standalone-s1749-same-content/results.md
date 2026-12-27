# Crates compiled again at the same content, by cause (S1749)

2026-12-26. **Answer**: 286 of the day's 6,079 build minutes (4.7%) went on crates of ours whose text, and that of all below them, the same tree had
built already. The largest cause that stood at the day's end was a fault, mended here: the launchers did not know the files whose
old times the gate had given back, so they made each one new and it compiled again.

The day: 2026-12-25T23:01Z, when S1590's lines reached `develop`, to 2026-12-26T23:01Z. 4,284 build lines, all trees; lines of tool builds
from 2026-12-26T01:40Z (S1750). Two holidays, on a loaded machine; minutes hold the waits for a compiler place.

| cause | minutes | where it stands |
|---|---|---|
| a second copy of a shared crate: its features, or those of a crate below it, were others | 100 | ended by S1867: 86 min to 13Z, 5 min from 14Z on in builders' trees |
| a source's time was newer, its text the same | 65 | **mended here**, for the most part |
| a tool built in a builder's tree, cargo naming a crate that no line shows built since | 39 | no repeats for 36 of them: the script's fault, mended by S2068 (`../standalone-s2068-tool-repeats/results.md`) |
| promotion back at a text it had built before, another built between | 36 | S2067 |
| the same in builders' trees; edits made and taken back | 7 | the work's own |
| all others, 10 of them in builders' trees as the tools' cause | 39 | left; 4 of the 10 no repeats (S2068) |

## The mended fault

- S1880 had the launchers make new any file that stands at an old time, but for those the gate names in the tree's `given-times`, by both times to the nanosecond.
  The launchers read a file's times by `stat -c %.9Y`, which in this container (uutils 0.10.0) rounds to 100 ns. So no line fitted its file.
- **Shown on the trees as they stood, 23:35Z** (`live.sh`, the old reader and the new on the same lists): 1,879 of 1,880 files rightly listed, in 15 trees, were
  taken for files put back by hand; by the new reader none.
- **Seen happen**: in b1 at 23:05:56Z 52 files its builder had not touched were made new within 1 ms, as its hand-in started a launcher.
- **By the hour**, builders' minutes under this cause: 1.2 in the 7 hours to 06Z; 6.8 in 06Z, mostly edits; then 45 from 09Z to 23Z, S1880 having landed at 08:17Z.
- **What it cost**: about 35 of the 53 builder minutes whose first cause could be followed to a file. The rest are edits made while the build ran (its text
  is read as it ends), `Cargo.lock` and `FRESH=1`. The count is of the same content alone: a file whose comments had changed lost its
  old time too, so S1507's gain was lost with it from 08:17Z, and those minutes are not counted here.
- **Why no test saw it**: the suite wrote the list by the same `stat`. It now writes it as the gate does.

## How it was got

These figures and `output.txt` are of `again.py` as it was before S2068, which kept a tree's tool builds and its checks apart.

`python3 again.py /diagram/.git <checkout> 2026-12-25T23:01:00Z 2026-12-26T23:01:00Z <out.json>`, whose print is `output.txt`. A build's minutes are shared over its
crates by each one's own seconds, an apportionment; crates the shared cache served are left out. A crate counts where its text and those of
the crates below it, by today's manifests, are the ones of an earlier build line of the tree; cargo's reason `dep` is followed to the crate that began it.

**Not sure**: a build line does not name its target directory, so a suite's build in a scratch one reads as a repeat; a red build's text is not on its line.
