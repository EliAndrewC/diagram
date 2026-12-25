# layout-world.sh - a scratch world of the develop branch layout, for a guard suite to stand in. Sourced, never run (feature 463
# T113, step 5 unit E1b).
#
#   layout_world <dir>
#
# builds, under <dir>: a bare `origin.git`; the main checkout `diagram`, a clone of it (its `.git` a directory, the git common
# directory); the four trees of the new shape, `diagram/.worktrees/{coordinator,b1,check,land}`, each a git worktree (its `.git` a
# file); and the pool's registry `diagram/.git/builder-pool.json` naming the coordinator's tree under the reserved holder
# `coordinator` - the word that makes the shape the new one (463 plan D3; `rust/guard/shared/text/src/layout.rs`). It sets
#   LW_ORIGIN  the bare origin      LW_MAIN   the main checkout     LW_COORD  .worktrees/coordinator
#   LW_B1      .worktrees/b1        LW_CHECK  .worktrees/check      LW_LAND   .worktrees/land
#   LW_TREES   the four trees, in that order
# Its own world, never another suite's or E1a's Rust one (the round arbiter, ask:spec-463-T028, 2026-12-02): a suite that took
# another's trees would fail with that one's cleanup.
# GUARD_EDIT_OK: feature 463 T113 - adding an operation: the new layout's scratch world, shared by the guard suites run in it.

layout_world() {
  local d=$1 r
  d=$(cd "$d" && pwd -P) || { echo "layout_world: no directory $1" >&2; return 1; }
  LW_ORIGIN=$d/origin.git LW_MAIN=$d/diagram
  LW_COORD=$LW_MAIN/.worktrees/coordinator LW_B1=$LW_MAIN/.worktrees/b1
  LW_CHECK=$LW_MAIN/.worktrees/check LW_LAND=$LW_MAIN/.worktrees/land
  LW_TREES="$LW_COORD $LW_B1 $LW_CHECK $LW_LAND"
  local g=(git -c user.name=t -c user.email=t@t -c init.defaultBranch=main)
  "${g[@]}" init -q --bare "$LW_ORIGIN" || return 1
  "${g[@]}" clone -q "$LW_ORIGIN" "$LW_MAIN" 2>/dev/null || return 1
  echo a > "$LW_MAIN/f"
  "${g[@]}" -C "$LW_MAIN" add f && "${g[@]}" -C "$LW_MAIN" commit -qm base && "${g[@]}" -C "$LW_MAIN" push -q origin HEAD:main || return 1
  echo .worktrees/ >> "$LW_MAIN/.git/info/exclude"
  for r in coordinator b1 check land; do
    "${g[@]}" -C "$LW_MAIN" worktree add -q -b "$r" "$LW_MAIN/.worktrees/$r" || return 1
  done
  printf '{"trees": [{"tree": "%s", "feature": "463", "tasks": ["coordinator"], "since": "2026-12-02"}]}\n' "$LW_COORD" \
    > "$LW_MAIN/.git/builder-pool.json"
}
