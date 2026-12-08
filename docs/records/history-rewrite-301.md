# Feature 301: the history rewrite of 2026-10-01 - every commit's old and new id

The GM, 2026-10-01: *"I think I do want to do the git history scrub to free up the 17 megabytes"*. Main's history was
rewritten to drop the record's BUILT pages (`research/<page>.html`, the collections' pages, the citations pages,
`research/assets/glossary.js`) from every commit from feature 258's `0fef1e6f3` on - the pages were assembled from the
fragments since then, and feature 301 stopped committing them. Commits before `0fef1e6f3` keep those paths: there they
were the hand-written source. Every rewritten commit's tree is its original's less those paths; every other commit's
tree is unchanged; the tip's tree is byte-identical (verified over all 6972 commits, 0 problems). Measured on the
rewritten repository after `git gc --aggressive --prune=now`: 89 MB, against 236 MB unrepacked and about 102 MB
repacked without the rewrite (`specs/301-record-site/research.md` R6).

An id in a spec, a ledger, the run log or a memory note that names a commit from before the rewrite is found in
`docs/records/history-rewrite-301/`: `grep -r <old id prefix> docs/records/history-rewrite-301/`.

---

## Parts

The 6,972 rows (old commit, new commit) are split by the old id's first two hex digits into 36 parts, each within the
20,000-byte bar and sorted by old id (484 T38); a part is named by the prefixes it holds:

- [00-06.md](history-rewrite-301/00-06.md): 186 rows
- [07-0d.md](history-rewrite-301/07-0d.md): 206 rows
- [0e-14.md](history-rewrite-301/0e-14.md): 184 rows
- [15-1a.md](history-rewrite-301/15-1a.md): 185 rows
- [1b-22.md](history-rewrite-301/1b-22.md): 205 rows
- [23-29.md](history-rewrite-301/23-29.md): 183 rows
- [2a-30.md](history-rewrite-301/2a-30.md): 201 rows
- [31-37.md](history-rewrite-301/31-37.md): 187 rows
- [38-3e.md](history-rewrite-301/38-3e.md): 194 rows
- [3f-44.md](history-rewrite-301/3f-44.md): 182 rows
- [45-4b.md](history-rewrite-301/45-4b.md): 191 rows
- [4c-52.md](history-rewrite-301/4c-52.md): 202 rows
- [53-5a.md](history-rewrite-301/53-5a.md): 191 rows
- [5b-61.md](history-rewrite-301/5b-61.md): 186 rows
- [62-68.md](history-rewrite-301/62-68.md): 190 rows
- [69-6f.md](history-rewrite-301/69-6f.md): 186 rows
- [70-77.md](history-rewrite-301/70-77.md): 195 rows
- [78-7e.md](history-rewrite-301/78-7e.md): 195 rows
- [7f-85.md](history-rewrite-301/7f-85.md): 190 rows
- [86-8c.md](history-rewrite-301/86-8c.md): 179 rows
- [8d-93.md](history-rewrite-301/8d-93.md): 195 rows
- [94-9a.md](history-rewrite-301/94-9a.md): 197 rows
- [9b-a2.md](history-rewrite-301/9b-a2.md): 201 rows
- [a3-a9.md](history-rewrite-301/a3-a9.md): 209 rows
- [aa-b0.md](history-rewrite-301/aa-b0.md): 203 rows
- [b1-b7.md](history-rewrite-301/b1-b7.md): 190 rows
- [b8-be.md](history-rewrite-301/b8-be.md): 204 rows
- [bf-c5.md](history-rewrite-301/bf-c5.md): 183 rows
- [c6-cc.md](history-rewrite-301/c6-cc.md): 198 rows
- [cd-d3.md](history-rewrite-301/cd-d3.md): 203 rows
- [d4-da.md](history-rewrite-301/d4-da.md): 199 rows
- [db-e2.md](history-rewrite-301/db-e2.md): 192 rows
- [e3-e9.md](history-rewrite-301/e3-e9.md): 199 rows
- [ea-f1.md](history-rewrite-301/ea-f1.md): 204 rows
- [f2-f8.md](history-rewrite-301/f2-f8.md): 200 rows
- [f9-ff.md](history-rewrite-301/f9-ff.md): 177 rows
