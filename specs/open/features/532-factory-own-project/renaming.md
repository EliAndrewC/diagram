# The factory's renaming: what the program does, and what is left to a person

Written by T38 for T39's trial and for the pause of stage 4 (FR-030, FR-031). `karo` is the factory's name (`request.md`, "its name").

## The commands, in order

1. Everything that writes has stopped: the lane, the watchdog, every session and builder. A program built before the renaming writes the old folders
   again. A run of this trial left a `~/.cache/karo-build-slots`, and `LIVE=` then refused that folder's name as taken.
2. In a tree of this repository from before the renaming, the look and then the change, one folder at a time:
   `make split-rename LIVE=/diagram/.git`, then the same with `WRITE=1`; and so for `~/.cache` and `~/.claude/projects`.
   It names what it would do, and renames nothing where a new name is taken.
3. `make split-rename INTO=<a clean tree>`, then commit what it staged there. `git reset --hard` undoes it until then. It renames, updates the lock file, formats,
   and puts the files that a merge keeps by key back in order.
4. "By hand", below.
5. In the renamed tree: `scripts/container/setup-dev-env.sh`, then `make rust-test`, `make static` and `make hooks-test`. The last two have not been
   run on a renamed copy yet: F532.T74 does, before T39 closes.

## The trial, 2026-12-28

On a copy of `8d012301f3` with this change in it, both sides in one tree:

- 47,623 names renamed in 4,821 files, and 28 files renamed (`make split-rename`, the third trial).
- `LIVE=/diagram/.git`, looked at only: 74 files and folders and 415 refs. With `WRITE=1` on a scratch `.git` with the same names and refs: 74 and 414
  renamed, none left, each ref at its commit.
- `LIVE=` on `~/.cache`: 10. On `~/.claude/projects`: 99, the transcripts by the folder a session ran in.
- What is left there, by the count behind `make split-count TIES=names`: 35,267 lines of the factory's files, 31,680 of them records by their folder. Of the 3,587 others, each is a
  log or a name of the next section, told apart by the lists of `renaming.json`; none in the factory's code is unexplained.
- `make rust-test`, every crate, in the copy: it builds, and one test fails, `a_process_change_no_review_reads_is_held_until_its_rule_is_judged` of `task_tick`. It fails under the old names too, and `develop` mended it since (184b9e26da).

The first two trials found what is now mended: the state backup's repository and `~/.config/l7r` renamed, which are the GM's; test files in code folders called `history`
taken for records; the key prefix `l7r-` of the GM's notes and a pattern for their `l7r.md` changed in the project's own code; and tests that held only under the old name's length, its order or this machine's folders.

## What keeps an old name, and why

- Records: `specs/`, histories, audits, saved measurements, logs. Lines of a document that begin with `> `.
- `/host-l7r-repo`, `EliAndrewC/l7r`, `l7r.md` and the notes' keys (`l7r-notes` and the rest): the GM's.
- `~/.config/l7r`, `~/.cache/l7r-cargo-target` and `~/.cache/l7r-tools`: folders mounted from the host, by the `container-mounts` line of the root `CLAUDE.md`.
- `diagram-tooling-state`: the repository that the state backup pushes to. `l7r-claude-account` and `l7r-key-spend`: programs outside the repository.
- `l7r.diagram`, `l7r/diagram`, `skills/diagram`: old paths of the engine, looked up in commits made under them.
- The map project's packages and programs: whatever its `Cargo.toml` files name.
- A bare `L7R`: the game's name.

The list is `.settings/split/renaming.json`; a name found wrong in T39's trial is added there, with no build.

## By hand

In the tree, after the program:

- `an karo` becomes `a karo` (15 lines, since "an l7r" was right): `git grep -lE '\b[Aa]n karo' -- ':!specs' | xargs sed -i -E 's/\b([Aa])n karo/\1 karo/g'`.
  It changes messages and the tests that read them alike.
- Four places where "diagram" meant the drawing or the map project, not the repository, and now read wrongly: `docs/instructions/append-system-prompt.md` ("the author of a karo"),
  `docs/process/worktrees/part-2.md` and `part-3.md` ("no karo engine code"), `docs/process/container.md` ("the karo renderer").
- "The karo project" in `.claude/agents/builder.md`, `measure-reader.md` and `append-system-prompt.md`: right for the factory's repository; in the map project's copy it is to say the project's name.

Outside the tree, in the pause:

- `git worktree repair` for every tree, and the paths in `builder-pool.json`, if the checkout moves from `/diagram` to `/karo`. `LIVE=` changes names and never what a file says.
- `.git/config`: `origin`. The merge drivers `plan` and `keyed` are written anew by `setup-dev-env.sh`; `merge.plan-review` is written by nothing now and is dropped.
- `l7r-agent-edits.json`, `l7r-owed.jsonl` and `l7r-lane/check-running.json` name old paths and are read by programs: empty when nothing runs, or edited. The `.jsonl` logs keep
  what they said.
- The container: `/usr/local/sbin/l7r-keep-commands` and `/etc/dpkg/dpkg.cfg.d/l7r-keep-commands` are removed, since `setup-dev-env.sh` installs the new ones beside them.
- The GM's own files, outside every repository: `~/.claude/hooks/usage_cap.py` reads `l7r-lane/segment.txt`, and `tab-title.sh` knows `l7r-gate lane wait`. Both are changed with the
  GM's word. So are the `container-mounts` line and a rename of `diagram-tooling-state`, if they want either.

T39 decides which live folders go to which repository; the program renames whatever it is pointed at.
