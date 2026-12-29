The disk is shared by every build and nothing else empties it: each tree that builds keeps its own cache, each session its own
scratch. A full disk fails every build and coverage run. But a cache taken is a cold build later, and time
is worth more here than disk. So what can never be used again goes first and at once, what may be used goes by age, and a warm build
goes only when space is short.

- **`live_kept`: what is in use is never taken.** In use is read from `/proc`: a path that is a live process's working directory,
  binary or open file, and a session whose process runs, however quiet its transcript. Where `/proc` cannot be read, nothing is
  removed. Two exceptions: a landing takes its own tasks' scratch from its session's scratchpad though the session runs
  (`landed_scratch`), and a running session's task output goes at its 24 h (`scratch_by_age`), since a task still running holds its
  output open. A running build holds the build directory it is in and no other, since no build reads another tree's
  directory: a rule that waited until no build ran anywhere would seldom get its turn. Each entry is asked again just before it
  goes, and stays where a build has come into its directory or written it since it was chosen.
  `github-credentials` is kept, with a directory holding it, because nothing in a tree can make it again.
- **`swept_at_prompt`: the prompt starts it, detached.** The prompt itself only reads a stamp, so a walk of gigabytes delays no one.
  The day between sweeps (`period`) is a GUESS. The stamp is written before the walk, so a sweep that dies is not tried again at
  every prompt. A session's first prompt sweeps whatever the day's stamp says, to clear what a crash left. A second sweep finds the lock held and does nothing.
- **`scratch_by_age`: three ages.** The hourly sweep moves most `/tmp` scratch first, at 6 h (`scratch_moved`); the 24 h and the 3
  days apply to what it leaves, and to all of it where no hourly sweep runs. A builder looks for a moved trial in
  `.git/karo-tmp-kept/top`, within 3 days of the move. The 24 h (`TMP_HOURS`, a GUESS) is for names a tool makes. The 3 days (`SCRATCH_SWEEP_DAYS`, a GUESS) is for
  everything whose use no name tells: a finished session's directory or scratchpad entries, other `/tmp` entries, dead `.gencache`
  stores and hand-made copies of an event log. It stops at the `/tmp` names a later step reads (the list `READ_LATER` in
  `sweep/tmp.rs`), and at a worktree with uncommitted work, a commit no ref holds or a row in the pool's registry, since taking one
  would lose work or a pool tree. It stops at a socket or a pipe too, whatever
  the entry's name: `/proc` names no path for a socket a server listens on, and its time does not move while it is used.
  A landing does not ask, since its task is over (`landed_scratch`). Only this user's `/tmp`
  entries are judged, for a reason not recorded here either.
  The third age is the build cache's: a loose file there, one at the cache's root and outside every build directory (stray
  coverage output), goes at its 12 h (`IDLE_HOURS`, `idle_profiles`). The line is at the root because no build elsewhere reads
  those files (`live_kept`); why they take `idle_profiles`' 12 h and not a scratch age is not recorded here.
- **`snapshots_by_age`: a week, unless a verdict hangs on it.** The 7 days (`SNAPSHOT_DAYS`) is a GUESS, 16 times the oldest read
  measured: 245 reads, none more than 10.6 h after the snapshot. A review tree's snapshot carrying its unit's verdict is read long
  after, so it stays until no tree but the main checkout owes that unit; where a tree cannot say, it stays. The main checkout is
  not asked, because it is never a workspace.
- **`landed_scratch`: the landing knows the work is over.** Age would keep a landed task's scratch another day. It looks in
  `/tmp`, the git directory and the landing session's own scratchpad, and no further: another running session's directory is
  `live_kept`'s, and a finished one's goes by `scratch_by_age`. A scratch name often
  gives a task's number and not its feature, so a number another feature shares is left. In `/tmp` and the git directory that is one
  another feature started within the day (`SAME_NUMBER`, a GUESS); after it the scratch, idle or not, goes with the landing. In the
  scratchpad, which no age rule reaches while its session runs, it is one another feature has an open task of. A name giving the
  feature is taken by that feature's landing. Handoff notes and landing logs stay, because other tools read them.
- **`dead_directory`: on proof, and in the hourly sweep on age where there can be none.** A directory goes when nothing builds into its
  name and every tree its records name is gone. One whose records name no tree, unreadable ones among them, can be proven neither dead nor
  in use, so the sweeps at a prompt keep it. The hourly one takes it once idle 24 h (`OLD_HOURS`, the knob of `old_versions`, a GUESS),
  if no live tree has its name and no process is in it. Why the two sweeps differ here is not recorded.
- **`dead_builds`: the tree's own `Cargo.lock` is the proof.** Splitting a crate leaves its old builds in every tree, and
  age would hold them for days. A unit is dead where its package, or a workspace crate it was built on, has left the
  lock, or where its crate's `Cargo.toml` now asks for a crate it was built without, since cargo gives a crate's every build all of
  its `[dependencies]`. Optional, target-specific and development dependencies prove nothing, nor does a build script's build. A directory whose name two trees share, or none has, is not judged, since no single `Cargo.lock` can be named as the
  proof. An incremental directory tied to no unit is left to `incremental_by_age`. A prompt starts it after a `Cargo.lock` or a `Cargo.toml` moves, at most
  every 10 minutes (`RETRY`, a GUESS), because a profile in use is left for the next start.
- **`incremental_by_age`: only what is written at every compile can be judged by age.** The cache's disk records no reads, so a library
  every build reads looks as old as one nobody uses; a unit is therefore never taken by age alone. An incremental directory is written
  at each compile of its crate, and one wrongly taken costs one compile. In the sweeps at a prompt, the 48 h (`STALE_HOURS`, a GUESS) is
  counted back from the profile's last build, so those sweeps leave a resting tree's set whole, and a crate's newest directory stays
  while the tree still names the crate. The hourly sweep takes these directories at 6 h by the clock (`busy_incremental`).
- **`idle_profiles`: idle trees' profiles first, the least recently built first within each group.** A tree is idle when its `HEAD`
  has not moved for 12 h and no live process works in it; a build directory whose tree is gone, or that the test suites build into,
  counts as an idle tree's. An active tree's idle profiles go only after all of those, however cold, so a tree in use keeps its
  working set longest. The 100 GB (`BUDGET_GB`, a GUESS) is a working set near 80 GB and one cold build
  beside it; the 12 h (`IDLE_HOURS`, a GUESS) is past any builder's run. Removal stops as soon as the shortfall is met. Never
  taken: the main checkout's profiles, since the guard runs its binary, and those `pool_cap_kept_warm` names.
- **`pool_cap_kept_warm`: a free pool tree is idle by its age, and still the next one used.** Taken cold, it costs its next builder or
  repair minutes. A handout takes the first free tree in the registry's order, so the trees kept are the first in that order that are on
  disk. Their number is the pool's own cap: the builder count plus `tree-spare` (3 unless set, `make tiers`; the basis is
  `BUILDER_TREES_FROM_POOL.shed_past_count`'s), the trees that repairs and a
  fix-up take while every builder is at work. The lane's tree, a tree held and one a live process works in are kept beside them, not
  counted; a light builder's tree, which builds nothing, is not counted either. A free tree past the cap is judged as any idle tree. The
  trees kept may pass the 100 GB by themselves, and `variants_last` and the ages still reach inside them.
- **`variants_last`: these may be in use, so they go last.** They stand in profiles built that day, where an idle profile has been left
  for half a day. The 16 (`KEPT`) is above the 13 one landing's gate was seen to touch; coverage directories build one feature set, and
  keeping 4 (`KEPT_COVER`) there cost no build time when measured: the same 27 units compiled after an edit as at 16. A unit goes whole,
  since cargo rebuilds it once any part is gone.
- **`low_disk`: a share of the disk, because the budget cannot see what others write.** The 20% (`FREE_PCT`, a GUESS) was set on a disk of
  461 GB, where it was 92 GB, room for two cold full coverage builds. The cache's disk is now one of 317 GB, where it is 63 GB, and
  the share has not been weighed again. The hour between starts (`EVERY`, a GUESS) keeps a disk with nothing to give up from being
  walked at every prompt. A start runs `scratch_by_age` and `snapshots_by_age` first, then `dead_builds`, `dead_directory` and
  `incremental_by_age`, then `idle_profiles` and `variants_last`; the next prompt says what was freed. It does
  not run `landed_scratch`, which only a landing can, nor remove `scratch_by_age`'s clean worktrees, which the prompt's sweep and a
  landing do, for a reason not recorded here. The rule starts removals and refuses
  nothing: the floor of free space below which a gate refuses to start
  is `GATE_ASKS_FREE_DISK`'s.
- **`swept_hourly`: a busy machine never came to its sweep.** The shares that wait for no build to run wait for days when one always
  does, so this one asks each tree by itself. A runner starts it because one stands and is restarted, where a prompt needs a session at
  work. The hour, the 40 GB, the 10 minutes between two starts on a short disk (`AGAIN_S`), the 15 minutes (`SECS`), the pause between
  trees (`PAUSE_MS`, half a second) and the watchdog's 3 hours (`STALE_S`) are GUESSES: the disk was once seen to lose 14 GB in 40
  minutes (2026-12-24, no source recorded beyond this decision and the code's comment), and 40 GB leaves over an hour of that before a gate
  is refused. A sweep on time can still leave the disk
  short, which its absence would never show, so the watchdog judges the space left too, by the floor: the image under 30 GB
  (`IMAGE_FLOOR_GB`), `/tmp` under 20 (`TMP_LOW_GB`), or a disk whose low point of a day fell so far below the day before's that the same
  fall again reaches the floor within a day, and then it says when. A fall within the day is builds, which give the space back. It
  names the largest folders passed over and why. A sweep whose time ran out with no build folder reached is said first, whatever is free,
  since it gives nothing back. The floors, the 1 GB (`SWEEP_LITTLE_GB`) under which a sweep sizes what it passed over, the 5
  folders named (`LISTED`) and the 2 minutes they are sized in (`SIZING_SECS`) are GUESSES. Only such a sweep sizes them, since the sizes
  cost a walk of every folder.
  It waits for the lock the sweeps share, because the sessions' own sweeps often hold it. The 10 minutes (`LOCK_SECS`) are a GUESS past
  the longest hold measured, 338 s. A start is recorded before the wait, and then the end or why the sweep gave up, so a
  sweep that dies anywhere leaves a trace. With the start goes the most the sweep may take: the wait, its 15 minutes, the sizing and 5 minutes
  more (`SLACK_SECS`, a GUESS) for the removal under way as its time runs out.
  The build directories come first and may begin in two thirds of the time: they hold the most, and on 2026-12-28 the kept scratch, then read
  before them, twice left them none. The kept scratch begins nothing in the last sixth, which is `/tmp`'s; both shares are GUESSES.
- **`busy_incremental`: the shorter age, by the clock.** `incremental_by_age` counts back from the profile's last build and keeps each
  crate's newest, so a tree at rest keeps gigabytes for good. The 6 h (`INCREMENTAL_HOURS`, a GUESS) outlasts a builder's pause; one
  wrongly taken costs one compile of its crate. The code does this with no ruling found: the age recorded before it was `STALE_HOURS`' 48 h
  alone (`history.md`, 2026-12-24).
- **`old_versions`: replaced, not merely old.** An age alone would take the libraries every build reads. A later build of the same
  package, features, target, profile and flags shows this one replaced, but does not prove it: two commands that give a dependency
  different features keep two builds in use. Hence the day (`OLD_HOURS`, a GUESS), and the test that nothing kept was built on it. One
  wrongly taken is built again. The code does this with no ruling found: the rule recorded before it was that no unit goes by age while
  the disk is not short (`history.md`, 2026-12-24).
- **`builder_tools`: a builder's tree runs the shared tools.** What it builds of its own goes to another folder, so its `tool/` holds
  builds from before that. A builder's tree is one of the pool's registry that is held for no tool's role. The coordinator's, the lane's, the
  correctness tier's, the review, page and tooling trees and the main checkout are left out, since only a builder's tree is kept to the
  shared tools; why the coordinator's own old `tool/` stays is not recorded. A `tool/` written within the 6 h
  (`INCREMENTAL_HOURS`, the knob of `busy_incremental`) is left, since something built it. The programs stay, as the launcher may run them.
- **`scratch_moved`: moved first, so that a mistake can be undone.** `/tmp` is on another disk, the smaller one. The 6 h
  (`SCRATCH_HOURS`) is the age the moves by hand used, and the 3 days (`KEPT_DAYS`) are counted from the move; both are GUESSES. A small
  loose file at the top of `/tmp` (under 1 MB, `LOOSE`, a GUESS) stays for `scratch_by_age`, since it may be a lock or a stamp. The
  stops of `scratch_by_age` hold here too: another user's entry, a name in `READ_LATER`, a socket or a pipe, and an entry holding a
  registered worktree, clean or not. One gives way: the folders inside `karo-check` and `karo-pass`, both in `READ_LATER`, are moved one
  by one where `bundles_on_image` could not make its link, because they were half of what filled `/tmp`. Nothing is moved onto a disk it
  would bring below the gate's floor (15 GB, a GUESS, `GATE_ASKS_FREE_DISK.asked_first`'s); it stays in `/tmp`.
- **`bundles_on_image`: a link, so that no name changes.** The check bundles and the search passes were half of what filled `/tmp` on
  2026-12-23. Their two paths are written in the tools, the agents' contracts, the guards' patterns and replies already saved, so the
  place moves and the names stay. A bundle then keeps one path for its 3 days, where the move at 6 h emptied it under whoever came back.
  Two things read an old one: a verdict being recorded, which reads its bundle's `MANIFEST.md`, and a session resumed. A plan
  verdict's hash is kept in the plan and needs no bundle. Age alone takes them, not the landing of their task: few names say the task.
- **`only_under_root`: it deletes with nobody watching.** An empty name in a path built from parts, or a link, could turn one entry's
  removal into its root's or another folder's. The roots are four: the build cache (`~/.cache/l7r-cargo-target`), its
  part on the external drive, `/tmp`, which scratch is
  moved out of, and `.git/karo-tmp-kept`, which it is moved into and later deleted from. A path that fails the test is left where it
  stands and not counted. The sweeps at a prompt run with nobody watching too; why the rule covers the hourly one alone is not recorded.
- **`outside_swept_too`: a link would hide a tree's builds from every sweep.** The sweeps follow no link, and `/proc` names a held file by its
  real path, so the drive's folder is swept as a second cache and not through the link. Its bytes are kept apart because the disk whose
  room is watched is the laptop's. The folder is found by the links, not by the setting, so a test's cache never leads to the real drive.
- **`git_cleaned_nightly`: once a night is enough, and a commit is the wrong moment.** The builders commit all day, so a cleanup started
  by a commit runs beside their builds. Loose objects cost little until then. The hours (`NIGHT`) and the 200,000 are GUESSES: the
  first are the hours when the container has more memory, the second is some days' objects, so git cleans by itself only where the
  runners have been down that long. A cleanup that fails is not said: the next night tries again.
