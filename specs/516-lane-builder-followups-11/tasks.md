# Tasks - feature 516, 511's successor at its task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
- [ ] T01 [blocking] [kind: speed/tooling] [benefit: 58 min/day, the six tool-build phases inside builder-done of 2026-12-23 11:07Z to 14:13Z (l7r-events), a part of one day] a hand-in builds its own checks program only where the work changes what those checks answer: own_check.rs asks the five delta checks (spec-lint, audit-register, md-size, comment-form, process-idents) of the tree's own build wherever the delta holds a source of the checks crate or of any crate it links by path, and that program links about 23 crates, the lane's, the queue's, the pool's and the event log's among them. On 2026-12-23, 11:07Z to 14:13Z, 6 such builds ran inside builder-done, 124 to 1,524 s each, 58 min in all (511 T26, 501 T45, 501 or 502 T28 twice, 502 T88 twice), each named own build asked. Narrow the test to the sources those five answer from, or use the build the builder's own checks made, keeping 495 T16's case (a changed reader judged by itself, 490 T96)
      research: rendering
