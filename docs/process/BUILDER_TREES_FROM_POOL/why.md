A builder's first closing checks took 14 to 30 minutes in a fresh worktree and about one in a reused one (measured 2026-11-26),
because cargo rebuilds everything a tree's build cache does not hold. The reuse had been written down as a rule and the
coordinating session still made each builder a worktree by hand, and deleted it with its cache after the landing. So the pool's
commands make, hand out and remove the trees, and a guard refuses the hand forms.

- **`made_by_pool`: a tree made by hand is cold, and the pool does not know it.** The handout takes a free tree, whose cache is
  warm, before it makes one; a tree it must make it calls cold and builds the guard's binary in before handing it out. How many
  trees there may be is `MEASURED_MAX_BUILDERS`'s. The rule covers a path under the two directories the tooling makes trees in:
  `.worktrees/`, read where the registry names the coordinator's tree, and the directory trees stood in before it. A worktree
  anywhere else passes, and the refusal sends a measurement's scratch tree there; no source gives a reason for that line beyond
  the pool's trees being made in those two. The tools make trees there too - the landing's, the tooling landing's, the map
  review's - and theirs pass because git runs inside a program, where a hook reads only the command that started it. A hand
  `git worktree add` of one of them, the lane's included, is refused.
- **`removed_by_pool`: the tree and its cache are kept for the next builder.** A move is refused beside a removal because it
  chills the cache as a removal does: cargo's fingerprints hold the tree's absolute path, and after a tree and its cache were
  moved together the tool build took 66.5 s against 0.11 s (measured 2026-11-26). The registry says which trees are the
  pool's, never a name's shape, since the first three joined under the names they had. It is read whole: the lane's tree, the
  correctness tier's and the coordinator's are never handed to a builder, and are protected as a builder's is. Another tree's
  removal passes, as nothing warm is lost to a builder. `make builder-tree-drop` takes the tree, its cache and its registry
  line together and writes the reason to the pool's log; it refuses a tree a task holds, until the task's release; the lane's
  while the lane's runner lives or is restarting under its supervisor, or a batch of its log is open; and the correctness
  tier's while that tier's runner lives or is restarting. The coordinator's it always refuses, as held, and the release that
  refusal names is refused too, the coordinator's word being reserved; no source gives a reason for the drop having no way to
  take it.
- **`shed_past_count`: a free tree past the pool's cap goes by the tool.** The cap is the builder count plus the knob `tree-spare` (default
  3, the GM's figure of 2026-12-21: two repairs and one fix-up beside every builder). Past it a cache serves no builder, and it fills the
  disk every gate needs: on 2026-12-19 a landing batch stopped at the disk floor, 14.0 GB free, while three free trees, two of them past the
  count, held 55 GB of cache. The floor (`KARO_DISK_FLOOR_GB`) is 15 GB, a GUESS: three warm gate runs side by side, one measured at 4.56 GB
  of new files on 2026-11-22. So each time a tree comes free, and before a runner of the lane or the correctness tier stops at that floor,
  the pool drops every builder's tree past its cap, never a tool's reserved one, a light tree, which holds no build cache, or one a
  close-out holds (the count set by `make builders-set`, its basis `MEASURED_MAX_BUILDERS`'s; trees taken in the registry's order) that is
  free, has no uncommitted path, stands at a commit `staging` or `develop` holds, and has no process or launched builder in it, the longest
  idle first; no source gives a reason for these limits. The reason is written to the pool's log, and the runner asks the floor again, and
  stops only if it still fails. The price is a cold tree for the next builder that needs one past the cap, 14 to 30 minutes of its first
  checks.
- **`working_tree_not_released`: a builder whose tree is freed under it cannot hand in**, since a hand-in needs a held tree, and the
  next handout may take the tree in use. A builder is at work by the watchdog's own test: a process whose directory is in the tree, or
  a brief naming it. It passes where the asker itself stands in the tree, since the asker is then the tree's builder and frees its own.
  Only the asking session's agents are read, from its own transcript, so another session's builder is seen by its process alone; no
  source gives a reason for stopping there. A hand-in's
  and a landing's own release are not asked, as the work is over by then.
- **`freed_work_held_again`: a builder still running needs no new place.** The gates ask whether one more builder fits, and a plain
  handout would move the tree under the work. The pool's log must name these tasks in its last line on who held the tree, a release by
  hand; a tree clean and empty takes the ordinary handout. The hand-in refuses while a commit of the task's own waits and the hold is not
  logged as building on it, so a tree held again must answer for each. Nothing is applied over a builder's work: the commit is named
  in the tree's list of changes left to apply, and the hand-in is refused while a file of it is unchanged there.
- **`ended_builders_tree_freed`: such a tree needs nobody, and a wake costs the session a turn.** Left held, it keeps waiting work out of
  the pool. A builder's end counts where the lane's runner started it and its report is written; a closed repair's tree is freed at once by
  `make repair-moot`, and by the watchdog otherwise. "Carries no work" means git lists no change, new files included, or only a fix-up's
  stopped merge into `staging`, which the release puts back; a tree git cannot read counts as carrying work. The watchdog looks only at a
  tree held ten minutes (a GUESS), `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`'s figure. Where the builder's end owed the session something,
  the lane's log has said so already and nothing more is said; any other tree with no live builder is that rule's finding.
- **`close_out_holds_tree`: a tree the registry reads free would be handed out under its close-out**, whose record is not yet committed,
  and a second close-out's work there would mix with the first's. The hold stands in a file beside the registry, `close-out-holds.json`,
  and outlasts the closed task's landing. A tree already held by a task whose own work is that close-out takes no second hold, and a tool's
  tree or one outside the pool takes none, as neither is handed out. `make procedure-take` holds the tree before it asks whether the
  take may run, so a take refused drops that hold: the close-out never began, and nothing would free the tree. A hold older than the
  ask stands, since a close-out under way asks again as it resumes.
- **`removed_by_pool`'s exception: the layout migration's rollback.** `make layout-restore STEP=trees` removes pool trees by
  design, warm or not, since it puts back the layout from before them. It is no way to give a tree's disk back: that is the
  drop.
- **Where `removed_by_pool` stops.** It reads `git`, `rm` and `mv`, the last two by the paths they take away, their globs
  and brace lists read as the shell reads them; what an `mv` moves into a directory takes nothing from it. Inside a cache
  the line is what cargo would have to build again: a directory, or a glob of every file of one, leaves the next builder
  as cold as the cache's own removal, while a single file or a glob of some passes, since a stale record is healed by
  removing it (`rm -f <cache>/tool/karo-gate.build.json`). Anything inside a pool tree passes: a builder removes files of its own tree
  as its work. Another program that empties a cache (`find <cache> -delete`) passes too, an accepted limit: none was run
  in the sessions' transcripts to 2026-12-20 (searched for `-delete`, `cargo clean`, `rmtree` and an `rm` run by `find`). A `git worktree
  remove` or `move` naming the tree by the last part of its path (`b1`) is refused wherever it is run, since git takes a
  worktree by it.
- **How `made_by_pool` and `removed_by_pool` read a command.** By where each write lands, its variables and `cd`s followed, and by the
  program's name, read by its path, past a leading backslash, quotes or `VAR=value` words, and behind a wrapper with its options (`env`,
  `sudo`, `timeout`, `xargs` and the others of `rust/guard/shared/text/src/spelled.rs`), since a tree made by `/usr/bin/git` is as cold. Two
  spellings pass, each an accepted limit. A name the shell builds (`$GIT`, `g\it`, `$(which git)`) passes because reading it means running
  the shell; it was used 0 times in the 71,565 Bash calls of 2026-11-20 to 11-27. A program a shell runs from its string (`sh -c 'git ...'`)
  passes because the walk would have to unquote the string and walk it where that shell stands; it was used once with git in those calls, a
  probe under `/tmp`. A `grep`, an `echo` or a commit message holding the words runs nothing and passes.
- **The escape**, under `made_by_pool`, is for a tree the pool cannot serve: the refusal of a tree whose history main no
  longer shares prints a hand `git worktree add` already carrying it, since that tree is remade beside the old one and then
  adopted. Under `removed_by_pool` it passes a hand `rm`, `git worktree remove` or `move` too, but no source gives a case for
  one: that same refusal retires the old tree by `make builder-tree-drop`, which, not the escape, is the way to give a pool
  tree's disk back. The two-word, eight-character floor of its reason is `GUARD_ESCAPE_STATES_REASON`'s.
- **`built_times_kept`: cargo judges a crate by its files' times, not their content.** The checkouts between one builder and the next
  write files over and back, and one such file of `karo_base`, which most crates are built on, compiled 22 crates where the change compiled
  one. An old time is honest only while nothing was built from the other content, so whatever the tree's build cache does not show to
  be idle - a unit, a program, a file of no known kind, a cargo at work - ends the note: a wrong guess costs a compile, never a program that
  is not the source's. The launchers' stamps (`.tools-*`, `.suite.*`) written meanwhile are removed for the same cause, each a compare made
  again. A build sent to a target directory outside the tree's cache is not seen, an accepted limit.
- **`comments_compile_nothing`: a comment is no change to a program.** The GM, 2026-12-25: "in the builders, I don't want comment changes to
  recompile crates." One in `karo_base` compiled 23. The checks' own run keeps the record, so it knows each build it made; one it did
  not make shows as a cargo unit begun since, and then no old time is given. Two kinds of reader need the text as it is and get it: a macro,
  through doc comments, `line!()` or `include_str!`, and a check that maps lines, the coverage run and the lint. A panic's line number may be
  off until the next real compile, an accepted limit that a red run states. Promotion and validation compile as before, as the GM allowed.
- **`same_bytes_keep_time`: promotion's tree goes from one batch to `origin/main` and on to the next.** Git writes each file that differs on the
  way, so one that comes back as it was built has a new time, and one of `karo_text` compiles some 70 crates. Over 6.7 hours to 2026-12-26 05:23Z
  that was 9.3 of promotion's 191 build minutes. The same bytes make the same program and hold the same lines, so the GM's allowance for those
  trees stands: a comment changed there still compiles. The launchers' stamps written since the last run are removed first, in a builder's
  tree too: one would vouch for a kept program over a file given its older time.
- **`put_back_file_compiled`: a text put back at the time it was saved looks built.** On 2026-12-26 a file put back so stayed red on the text it
  had replaced, through `make builder-checks`, a touch and a fresh run, until an edit: cargo saw a time older than its build, and the record
  then vouched for a text nothing had compiled. The file system's own time of a file's last change, which no command sets, tells such a time.
- **`task_left_out`: the registry knows which task a tree is for, and a refusal for the want of it cost a turn.** Most of the calls refused named
  the task and left out its feature. A target whose `T=` names another task than the tree's, such as `make prioritize`, or whose `F=` left
  out has a meaning of its own, takes nothing: a wrong task taken is worse than a refusal. So do the close-out's `procedure-*`, since the tree
  is held for the close-out and their `T=` is the task it closes. The kept output of a plan review asked again counts the tree's hold among
  what it was asked of, or a tree handed on at the same commit would be given the answer of the task before.
