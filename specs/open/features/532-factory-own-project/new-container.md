# The new container tried (F532.T44; plan D15, FR-022, FR-033, SC-015)

Host remade the container on 2026-12-28; its first process started at 23:20:01 ET (`ps -o lstart= -p 1`). Everything below but the last row was read in it
between 23:29 and 23:36 ET that day, by the command named beside it.

| asked | found | by |
|---|---|---|
| `/diagram` at its path | yes, writable; one directory with `/host-l7r-repo/diagram` | `stat -c %d:%i`, `test -w` |
| `/karo` at its path | yes, a mount of the laptop's `l7r/karo`, writable, empty as D15 wants until T40; one directory with `/host-l7r-repo/karo` | `/proc/self/mountinfo`, `stat`, `ls` |
| files as they were left | see below | `git status`, file times |
| the caches there | `l7r-tools` and `l7r-cargo-target` are mounts of `/diagram`'s own disk, with the builds made before the remake; `l7r-sccache/cache` holds 21 GB | mountinfo, `ls`, the log of the restart job |
| the external drive | `/ext/builds`, writable, 907 GB free; the build folders of trees b1 and b2 are links to it, and b1 builds there | `df`, `ls -l` |
| a task of the factory's built and landed | yes, both: 532 T70, begun 23:27 and handed in 23:45:58 ET, `89090826dd`; on `develop` at 23:56:37 ET by check-4756 | `git merge-base --is-ancestor`, the `moved` line in `lane.jsonl` |

**Files.** The three trees stopped for the remake kept their uncommitted work: b1 (T25), b4 (T64) and b6 (T38). Of their changed files 18, 44 and 27
have times from before the remake, and T38's and T64's notes name those trees as holding the work. No list of every file was made before the
remake, so this shows that work in hand came through, not that each file did. `git fsck --connectivity-only` in `/diagram` named no missing object.

**Work goes on in it.** The lane's runner started builders again from 23:27 (T38, T25, T64, T60, T70), and b1 has a Rust build made since.

**The landing.** T70 is the task read: one of the factory's (a suite of the hooks), its builder started at 23:28 in b3 from a clean tree, so all its
work was done in the new container; work begun before the remake and landed after it would show the landing alone. Its commit `89090826dd` is not in
`27af83a493`, where check-4755 left `develop`, and is in `3808b68782`, where check-4756 moved it at 23:56:37 ET (`2026-12-29T04:56:37Z` in the lane log).

**Found.** `~/.claude.json` is mounted from a file the laptop has since replaced (`mountinfo` says `//deleted`, link count 0). The container reads and
writes the old one, so what is changed there on one side does not reach the other, and what the container writes goes when it is next remade.
`~/.claude/` is a folder's mount and is not touched by this. Whether the old container had it too was not seen.
