# The worktrees and the stop-work procedure: the full spec - part 5 of 5

Part 5 of [worktrees.md](../worktrees.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## History: the session clone (to 463's cutover, 2026-12-02)

*Kept as history (463 T164): none of this describes where work happens now - "The layout", above, does. From 2026-07-20 to the
cutover every session that modified this repository worked in a clone of `/diagram` named for the session, under
`/diagram/.clones/`, and its builder, check and lane trees were worktrees of that clone named `<clone>-<role>`; a hand-in was kept
under `refs/l7r/done/<feature>-<task>`. The clone `diagram-backlog` is parked by 463 step 12. The rules as they stood:*

- *(history)* **Session clones (REQUIRED for every session that modifies this repo)**: any session that is about to change a file in this repo first makes an **isolated clone under `.clones/`** and does all of its work there - this is the standard workflow for every code-modifying session, not just for known-parallel work. A shared working tree is what causes the cross-session pain: constant "file modified since read" churn on shared files (`settlement.py`, `pyproject.toml`, ...), a `git status` that mixes multiple features' uncommitted work, and test-globs (`test_villages` globbing `pool/*/*.gen.py`, etc.) picking up another session's in-flight files. The clone is the workspace; main `/diagram` is the integration point. Sessions that only *read* this repo, or that only write to `/host-l7r-repo`, Obsidian Portal, or the scratchpad, do not need a clone.
- *(history)* **Clone name = the Claude Code session name, kebab-cased**: lowercase, spaces to hyphens, punctuation dropped. "Diagram (city)" -> `.clones/diagram-city`; "miscellaneous" -> `.clones/miscellaneous`. **Resolve YOUR OWN session name reliably - do NOT guess or default** (GM 2026-07-22, after a session that ignored its name defaulted to the shared clone and collided with another that did the same): your `session_id` is in your scratchpad path; the LAST `{"type":"custom-title","customTitle":...}` line in `~/.claude/projects/<cwd-mangled>/<session_id>.jsonl` is the name (`/rename` writes it synchronously; `/clear` mints a new `session_id` and re-emits it as line 1 of the new transcript; `--resume` carries it). Only if there is none, grep `~/.claude/sessions/*.json` for that id and read its `.name` - that file is the process's STATUS record, rewritten asynchronously, and reading it first is what made names look "lost" after `/clear` (GM 2026-08-27; `Session::canonical` (`rust/guard/shared/base/src/session.rs`) reads the transcript first, via the hook input's `transcript_path`). The sessions-json filename is the session's PID and its body carries `{"id": "<your session_id>", "name": "...", "nameSource": ...}`, so the id is the reliable key. `nameSource: "derived"` means an auto-generated title, not a GM-chosen name; a GM-set name must never be overridden.
- *(history)* **`diagram` - this repository's own name - and `gm-assistant` were FORBIDDEN clone names under `.clones/`** (GM 2026-07-22; both hooks forbid the basename of whichever main they run under, and `gm-assistant`, the repository this one split from): each is a repository, not a session, and being the old unnamed-default is exactly what let two sessions share one working tree. An unnamed or auto-derived session resolved to the repository's own name, which was forbidden, so it stopped and asked the GM to `/rename` it before doing any repo work (Claude cannot rename a session from inside it - `/rename` is user-facing only, verified 2026-07-20); `scripts/sync-with-main.sh` refused to run from a forbidden clone (until 476 T56 retired the check with the clones), and the PreToolUse hook blocks edits that resolve or route to one. **ASK IN TURN 1, NOT AFTER THE RECON** (GM 2026-08-08): the `prompt` hook checked the name on the FIRST prompt of any session that had not claimed a clone yet - a rename asked only at the first edit was measured at 4.6 minutes of dead time on 2026-08-08, after 4.7 minutes of recon that could have run concurrently with it.
- *(history)* **Clone isolation was ENFORCED by the PreToolUse hook** (`clone_sync_hooks.rs`, tested by `tests/hooks/test-clone-sync-hooks.sh`): at a clean work-unit boundary it (1) blocked the forbidden clones and unnamed sessions, (2) NAME-ROUTED - blocked any edit whose clone was not `.clones/<this session's resolved name>`, (3) CLAIM-BACKSTOP - blocked a clone another **live** session already occupied (session_id -> PID = the sessions-json filename -> `/proc`), (4) blocked a clone whose HEAD was behind main. Rules (1) to (3) answer nothing once the registry names the coordinator's tree.
- *(history)* **`.clones/` is gitignored and lives on the host mount** (`/diagram` is bind-mounted), so clones survived container rebuilds; a resumed session reused its clone. **Create the clone (cheap):** `git clone /diagram .clones/<session-name>` - a local clone hardlinks the object store; its `origin` was re-pointed to GitHub by the procedure's first run (feature 130), and `sync-with-main.sh` set its committer identity. **A clone captures only committed state**: the GM's own in-progress edits in main were absent from it unless committed first.
- *(history)* A builder's worktree came from the clone's standing pool as `.clones/<clone>-b<N>`, its registry `<clone>/.git/builder-pool.json`; the tooling landing's tree was `.clones/<clone>-tooling`; the CLONE's own pool index was browsed at `.clones/<name>/pool/index.html`; and the claim scan read every clone's `specs/` under `<mirror>/.clones/`.

### The session-clone rules of the root CLAUDE.md, as they stood on 2026-12-04

(moved VERBATIM from the root CLAUDE.md by feature 470 T101, which slimmed the root to what every session needs every time; history)

- Every session that modifies this repo works in `/diagram/.clones/<session-name>` (the session's
  name, kebab-cased; `diagram` and `gm-assistant` are forbidden clone names; an unnamed session asks the GM to
  `/rename` it; in the develop branch layout a session may carry any name, the repository's own included). Create it with `git clone /diagram .clones/<name>`; reuse it on resume.
- GitHub `main` is main; `/diagram` is a mirror that fast-forwards from it and is never a workspace
  (render-sync is the one thing that runs there). `scripts/sync-with-main.sh sync-in` at the start of
  every piece of work; the edit hook runs it on a stale base.
<!-- PROCESS: LANDING_ONLY_IN_LANE.lane_tree_only -->
<!-- PROCESS: TASK_TICK_BRANCH.landing_ticks_nothing -->
- Stop-work procedure, every time you stop: commit in the clone, then `scripts/sync-with-main.sh
  done` from inside it - under the staged tiers (`make tiers`: `hand-in-base` `staged`), `make file-staged MSG=` in its
  place, which files onto `staging` and never pushes to main (464 T61, T71). The route is chosen from the delta, never by you: no engine code -> DIRECT (a
  locked fast-forward push); engine code (`l7r/diagram/buildings/types.json`, `rust/`'s `.rs`, `Cargo.toml` and `Cargo.lock`, `pool/`'s `.json`, `.svg` and `.notes.md`, `legacy-hand-authored-pool/`'s `.json` - a map's spec, a hand sheet and its notes; any edit
  counts, a comment's too, since 449 T247) -> GATED on a green local `make done`. *(No longer the route: a task's work goes in by its hand-in,
  `make builder-done T= F= MSG=`, which ticks its box, and the lane lands it; `make land` is refused outside the lane's tree, 461 T29,
  and ticks nothing, 486 T07. As it stood:)* `make land F= T=<task(s)> NOTE=` lands a task and ticks it: every
  cheap refusal first and together, then `make done` and `make cohort-landing` only where needed (side by side, 405 T48) with the claims round beside them, the
  tick and ONE push carrying both (405 T50, T51).
  A started task (`make task-start`, one mark a task in its own tree, 451 T254) holds a push only where the push carries its edits, and a started task whose plan section is CLEAR and whose files are its own lands beside another (451 T101); a task nobody has started holds nothing. A feature's TOOLING
  also lands alone: `make land-tooling FILES="<paths>"` lands the named `scripts/`,
  `tests/`, agent-instruction, Makefile or settings files as a new commit on main, so a guard fix made mid-feature reaches
  every session's hooks (feature 379; an arbiter's fix is not done until it has).
- **The three branches** (461 plan D16 to D24, 464 T05): at `hand-in-base` `staged` a hand-in lands on the tools' own `staging`,
  the correctness tier moves `develop`, and the lane lands `develop`'s snapshot on main; nobody commits to either by hand.
  There the coordinator never pushes to main: it files with `make file-staged MSG=`, and a brief reads the task's line from `staging` at once, its tree still at `develop` (464 T144).
  `make tiers-staged REASON=` and `make tiers-origin REASON=` switch both bases together; `make tiers` shows them (full text:
  `docs/session-clones.md`, "The three branches and the switch").
<!-- PROCESS: HISTORY_NEVER_REWRITTEN.rewrite_refused -->
<!-- PROCESS: HOST_REPO_NO_GIT_WRITES.git_write_refused -->
- Never rewrite history (no rebase, squash, amend or force push); never commit or push against
  `/host-l7r-repo`. `git -C <path>` for every git call, one tree per command, no bare `cd`.
