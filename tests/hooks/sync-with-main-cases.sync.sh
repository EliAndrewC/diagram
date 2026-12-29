# sync-with-main-cases.sync.sh - the sync-in's cases of test-sync-with-main.sh (its fixture, helpers and runner are there): the mirror,
# the pool index, render-sync, the merges of main, the prompt and edit hooks' sync-in, the staged tiers. Sourced, never run. One case:
# SYNC_CASES="case_01".

case_01() {  # 1 s measured 2026-10-11
echo "1. sync-in refreshes the mirror from GitHub main, then the clone"
D=$(topology a)
( cd "$D/seed" && echo more > g && git add -A && git commit -qm upstream && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "sync-in from a clean clone" 0 $?
[ "$(git -C "$D/main" rev-parse HEAD)" = "$(git -C "$D/github.git" rev-parse main)" ] && PASS=$((PASS+1)) || { echo "FAIL  mirror did not fast-forward to GitHub main"; FAIL=$((FAIL+1)); }
[ "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" = "$(git -C "$D/github.git" rev-parse main)" ] && PASS=$((PASS+1)) || { echo "FAIL  clone did not merge GitHub main"; FAIL=$((FAIL+1)); }
expect_out "synced with GitHub main"
}

case_02() {  # 494 T93: not yet measured
# Asserts SYNC_IN_LOCK_BOUNDED.settings_not_checked.
echo "2. no run asks or sets a git setting: a missing one is named, with the command that sets it, where a run stops (494 T93)"
# red before T93: every run of the script read and set the identity on two trees, the push setting, the include, the merge driver and
# the origin (about ten git calls a prompt). GIT_TRACE names every git call the script and its children make
D=$(topology b)
local k who=(GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t)
for k in user.name user.email receive.denyCurrentBranch merge.plan.driver; do git -C "$D/main" config --local --unset-all "$k"; done
OUT=$(export GIT_TRACE="$D/trace" "${who[@]}"; syncmain "$D" sync-in); check "sync-in with no git setting" 0 $?
grep -Eq 'git .*config .*(user\.|receive\.|merge\.plan|claude/gitconfig)|remote get-url' "$D/trace" && no_ "a sync-in asked for a git setting: $(grep -E 'config|get-url' "$D/trace" | head -3)" || yes_
[ -z "$(git -C "$D/main" config --local --get user.email)$(git -C "$D/main" config --local --get merge.plan.driver)" ] && yes_ || no_ "a sync-in set a git setting"
case "$OUT" in *"git setting"*) no_ "a sync-in that passed spoke of a git setting: $OUT" ;; *) yes_ ;; esac
( export "${who[@]}"; cd "$D/main" && echo rogue > rogue && git add -A && git commit -qm rogue )
OUT=$(syncmain "$D" sync-in); check "a sync-in that stops" 1 $?
expect_out "git setting merge.plan.driver is missing on $D/main - set it: make -C $D/main git-settings"
expect_out "git setting merge.keyed.driver is missing on $D/main - set it: make -C $D/main git-settings"
}

case_03() {  # 1 s measured 2026-10-11
echo "2b. sync-in refreshes the CLONE's pool index only when it is stale"
D=$(topology b2)
mkdir -p "$D/main/.worktrees/c/pool/hamlets/x"
printf 'pool-index:\n\t@echo built >> pool/index.html\npool-index-if-stale:\n\t@if [ ! -f pool/index.html ] || [ -n "$$(find pool -newer pool/index.html \\( -name "*.json" -o -name "*.png" -o -name "*.notes.md" \\) -print -quit 2>/dev/null)" ]; then $(MAKE) --no-print-directory pool-index; fi\n' > "$D/main/.worktrees/c/Makefile"
IDX="$D/main/.worktrees/c/pool/index.html"
OUT=$(syncmain "$D" sync-in); check "sync-in with no index" 0 $?
[ "$(cat "$IDX" 2>/dev/null)" = "built" ] && PASS=$((PASS+1)) || { echo "FAIL  missing index was not built"; FAIL=$((FAIL+1)); }
OUT=$(syncmain "$D" sync-in); check "sync-in with a fresh index" 0 $?
[ "$(cat "$IDX")" = "built" ] && PASS=$((PASS+1)) || { echo "FAIL  fresh index was rebuilt (efficiency check did not hold)"; FAIL=$((FAIL+1)); }
touch -d '-10 seconds' "$IDX"; echo '{}' > "$D/main/.worktrees/c/pool/hamlets/x/x.json"
OUT=$(syncmain "$D" sync-in); check "sync-in after a manifest changed" 0 $?
[ "$(cat "$IDX")" = "$(printf 'built\nbuilt')" ] && PASS=$((PASS+1)) || { echo "FAIL  stale index was not rebuilt: $(cat "$IDX")"; FAIL=$((FAIL+1)); }
}

case_04() {  # 1 s measured 2026-10-11
echo "3. IT FIRES: a hand commit in the mirror stops sync-in with the fast-forward message"
D=$(topology c)
( cd "$D/main" && echo rogue > rogue && git add -A && git commit -qm "committed in main by hand" )
( cd "$D/seed" && echo more > g && git add -A && git commit -qm upstream && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "mirror cannot fast-forward -> refused" 1 $?
expect_out "cannot fast-forward"
}

case_12() {  # 1 s measured 2026-10-11
echo "8. the main checkout's origin is the GM's: a tree never re-points it, a run says nothing of it (494 T93), and the mirror still refreshes by URL (2026-10-03, 463 T071)"
# one config every tree shares, so a tree's `remote set-url` would re-point the main checkout's origin (476 T56: the old shape's clone,
# whose own origin was re-pointed, and its mirror's separate one, cases 8 and 8b, are gone). The GM's origin here is GitHub by another
# spelling - a local path, never a network URL (469 T10): sync-in fetches origin by name through the shared config
D=$(topology h)
git -C "$D/main" remote set-url origin "file://$D/github.git"
( cd "$D/seed" && echo more > g && git add -A && git commit -qm upstream && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "sync-in with the GM's own origin on the main checkout" 0 $?
# the notice is the setup's (test-setup-dev-env.sh); red before 494 T93, when every run asked and said it
case "$OUT" in *"left as it is"*) no_ "a run that did not stop spoke of origin: $OUT" ;; *) yes_ ;; esac
[ "$(git -C "$D/main" config --get-all remote.origin.url)" = "file://$D/github.git" ] && yes_ || no_ "the main checkout's origin was re-pointed: $(git -C "$D/main" config --get-all remote.origin.url)"
gh=$(git -C "$D/github.git" rev-parse main)
[ "$(git -C "$D/main" rev-parse HEAD)" = "$gh" ] && yes_ || no_ "mirror did not fast-forward by URL"
[ "$(git -C "$D/main" rev-parse refs/remotes/origin/main)" = "$gh" ] && yes_ || no_ "the one origin/main every tree shares was not refreshed"
git -C "$D/main/.worktrees/c" merge-base --is-ancestor "$gh" HEAD && yes_ || no_ "the tree did not take GitHub main"
}

case_16() {  # 2 s measured 2026-10-11
echo "11. a clone whose history shares no commit with main's is refused, never merged (feature 301 FR-019)"
# Asserts UNRELATED_HISTORY_REFUSED.unrelated_tree_refused.
# Asserts UNRELATED_HISTORY_REFUSED.remade_never_merged.
D=$(topology unrelated301)
git init -q -b main "$D/rewritten"
( cd "$D/rewritten" && mkdir -p scripts && echo base > f && echo '.worktrees/' > .gitignore && cp -r "$HERE/../../scripts/." scripts/ && printf '#!/usr/bin/env bash\nexec "%s" "$@"\n' "$(cd "$HERE/../.." && pwd)/scripts/gates/karo-gate.sh" > scripts/gates/karo-gate.sh && git add -A \
  && git -c user.email=t@t -c user.name=t commit -qm "the rewritten history" && git push -q -f "$D/github.git" HEAD:main )
before=$(git -C "$D/main/.worktrees/c" rev-parse HEAD)
OUT=$(syncmain "$D" sync-in); check "sync-in on an unrelated history" 1 $?
expect_out "this tree's history shares no commit with main's"
# THE REMEDY IS A FRESH WORKTREE FROM origin/main, NEVER A CLONE (476 T98: the old shape's 'git clone $MAIN $ROOT.new' named a
# re-clone the develop branch layout has no place for); its commands pinned, the tree's path git's own answer
C=$(git -C "$D/main/.worktrees/c" rev-parse --show-toplevel)
expect_out "Remake it as a fresh worktree from origin/main, never a clone (docs/process/worktrees.md):
  git -C $D/main worktree add --detach $C.new origin/main  # BUILDER_TREE_OK: unrelated history remade
then cherry-pick into it any unpushed commits that record does not list (git -C $C log --oneline HEAD --not --remotes) and retire $C - a pool tree by make builder-tree-drop TREE=$C REASON=\"unrelated history\", then make builder-tree-adopt TREE=$C.new"
case "$OUT" in *"git clone"*) echo "FAIL  the refusal still names a clone: $OUT"; FAIL=$((FAIL+1)) ;; *) PASS=$((PASS+1)) ;; esac
[ "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" = "$before" ] && PASS=$((PASS+1)) || { echo "FAIL  the clone merged the unrelated history"; FAIL=$((FAIL+1)); }
# A REWRITE THAT KEPT MAIN'S EARLY COMMITS (526 T70): the tree left on the old history shares them and has a merge base, so it is told by
# its commit that the record on GitHub main gives another id. A commit the record gives its own id refuses nothing.
D=$(topology replaced526); C=$D/main/.worktrees/c
( cd "$C" && echo dropped > dropped && git add -A && git commit -qm "the old history" )
before=$(git -C "$C" rev-parse HEAD)
record() { # $1 = the new id of the tree's commit
  ( cd "$D/seed" && mkdir -p .tooling/logs/history-rewrite-301 && printf '    %s %s\n' "$before" "$1" > .tooling/logs/history-rewrite-301/00-ff.md \
    && git add -A && git commit -qm "the record" && git push -q "$D/github.git" HEAD:main )
}
record "$(git -C "$D/seed" rev-parse HEAD)"
OUT=$(syncmain "$D" sync-in); check "sync-in on a history main's rewrite replaced in part" 1 $?
expect_out "this tree is on the history that main's rewrite replaced (1 of its commits, the newest $before) - main's history was rewritten"
OUT=$(syncmain "$D" push); check "a push of a history main's rewrite replaced in part" 1 $?
expect_out "this tree is on the history that main's rewrite replaced (1 of its commits, the newest $before)"
[ "$(git -C "$C" rev-parse HEAD)" = "$before" ] && yes_ || no_ "the tree merged the history main's rewrite replaced"
record "$before"
OUT=$(syncmain "$D" sync-in); check "sync-in of a commit the rewrite kept" 0 $?
}

case_17() {  # 12 s measured 2026-10-11
# Asserts SYNC_IN_LOCK_BOUNDED.render_detached.
# Asserts SYNC_IN_LOCK_BOUNDED.lock_wait_bounded.
echo "12. a sync-in's render: render-sync detached, one runner at a time, a bounded lock wait (2026-10-02)"
D=$(topology bg)
mkdir -p "$D/main"
MARK="$D/rendered"
# THE FAKE RENDER WAITS FOR A RELEASE, NOT A CLOCK (feature 444 T36, measured 2026-11-07: its 6 s sleep and the 15 s polls behind
# it were most of the suite's 89 s): it blocks until $D/release exists, 20 s at most, so a sync-in that waited for it would take 20 s
# and find the mark written; one that did not finds no mark, and the release then lets the render finish at once
REL="$D/release"
printf 'render-sync:\n\t@for i in $$(seq 1 400); do [ -f %s ] && break; sleep 0.05; done; git -C %s rev-parse --short HEAD >> %s\n' "$REL" "$D/main" "$MARK" > "$D/main/Makefile"
( cd "$D/seed" && echo more > g && git add -A && git commit -qm upstream && git push -q "$D/github.git" HEAD:main ) && git -C "$D/main" fetch -q origin  # the ref as a push here leaves it
start=$(date +%s)
OUT=$(syncmain "$D" sync-in --hook); check "sync-in --hook" 0 $?
# the render is held until the release: no mark means sync-in returned without it, however loaded the box (a clock's bound - 2 s,
# then 5 s against a 6 s render - failed under memory pressure on 2026-10-17 though sync-in did not wait)
[ ! -f "$MARK" ] && PASS=$((PASS+1)) || { echo "FAIL  sync-in waited for the render"; FAIL=$((FAIL+1)); }
expect_out "render-sync started in the background"
[ "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" = "$(git -C "$D/github.git" rev-parse main)" ] && PASS=$((PASS+1)) || { echo "FAIL  clone did not merge"; FAIL=$((FAIL+1)); }
# a second start while the first runs exits at once and does not render twice
( cd "$D/main/.worktrees/c" && CLONE_MAIN="$D/main" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" render-sync-runner >/dev/null 2>&1 ); check "a second runner exits at once" 0 $?
: > "$REL"
for _ in $(seq 1 300); do grep -q '^ok' "$D/main/.worktrees/.render-sync.status" 2>/dev/null && break; sleep 0.05; done
[ "$(wc -l < "$MARK" 2>/dev/null)" = 1 ] && PASS=$((PASS+1)) || { echo "FAIL  expected one background render, got: $(cat "$MARK" 2>/dev/null)"; FAIL=$((FAIL+1)); }
grep -q '^ok .* at '"$(git -C "$D/main" rev-parse --short HEAD)" "$D/main/.worktrees/.render-sync.status" && PASS=$((PASS+1)) || { echo "FAIL  status: $(cat "$D/main/.worktrees/.render-sync.status" 2>/dev/null)"; FAIL=$((FAIL+1)); }
# an earlier failure is reported on the next sync
echo "FAILED 2026-10-02 exit 2 at abc1234" > "$D/main/.worktrees/.render-sync.status"
OUT=$(syncmain "$D" sync-in --hook); check "sync-in after a failed render" 0 $?
expect_out "last background render-sync FAILED"
for _ in $(seq 1 300); do grep -q '^ok' "$D/main/.worktrees/.render-sync.status" 2>/dev/null && break; sleep 0.05; done
# a busy lock: the mirror is skipped this turn, the clone still merges, and the call returns inside the wait
( cd "$D/seed" && echo again > h && git add -A && git commit -qm upstream2 && git push -q "$D/github.git" HEAD:main ) && git -C "$D/main" fetch -q origin  # the ref as a push here leaves it
# the holder keeps the lock until $LREL exists (60 s at most), so "gave up" is read from the holder still holding when sync-in
# returns, never from a clock: a 5 s bound on the whole sync-in failed under host load four times (2026-11-30, three on 2026-12-02,
# before 468 T58 and with it) while sync-in had given up after its 1 s wait (468 T58 repair r130)
LREL="$D/lock-release"
flock "$D/main/.worktrees/.sync.lock" sh -c 'i=0; while [ ! -f "$1" ] && [ $i -lt 1200 ]; do sleep 0.05; i=$((i+1)); done' _ "$LREL" & HOLDER=$!
lock_held "$D/main/.worktrees/.sync.lock"
mirror_before=$(git -C "$D/main" rev-parse HEAD)
# the hook's run takes its own wait, not the one a run by hand has: past its 25 s the edit hook ends the sync and refuses the edit (500 T70)
OUT=$(cd "$D/main/.worktrees/c" && SYNC_HOOK_LOCK_WAIT=1 SYNC_LOCK_WAIT=600 CLONE_MAIN="$D/main" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" sync-in --hook 2>&1); check "sync-in with the lock held" 0 $?
kill -0 "$HOLDER" 2>/dev/null && PASS=$((PASS+1)) || { echo "FAIL  sync-in did not give up on the lock (it returned only once the holder let go)"; FAIL=$((FAIL+1)); }
expect_out "mirror lock stayed busy for 1s"
[ "$(git -C "$D/main" rev-parse HEAD)" = "$mirror_before" ] && PASS=$((PASS+1)) || { echo "FAIL  the mirror moved without the lock"; FAIL=$((FAIL+1)); }
[ "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" = "$(git -C "$D/github.git" rev-parse main)" ] && PASS=$((PASS+1)) || { echo "FAIL  the clone did not merge while the mirror was busy"; FAIL=$((FAIL+1)); }
# GUARD_EDIT_OK: feature 449 T205 - the holder's `sleep` goes with it - killed alone, `flock` left its child holding the lock, and the case below
# waited out the rest of the 6 s for it (4.9 s of this case's 7.4 s, measured 2026-11-19)
: > "$LREL"; pkill -P "$HOLDER" 2>/dev/null; kill "$HOLDER" 2>/dev/null; wait "$HOLDER" 2>/dev/null
# a hand commit in the mirror still stops the hook's path, as it stops the synchronous one
( cd "$D/main" && echo rogue > rogue && git add -A && git commit -qm "committed in main by hand" )
OUT=$(syncmain "$D" sync-in --hook); check "a mirror commit -> refused on the hook's run" 1 $?
expect_out "cannot fast-forward"

}

case_23() {  # 2 s measured 2026-10-11
echo "15. a clone with work in flight syncs in a move of the project to the root (feature 329, FR-009)"
# GUARD_EDIT_OK: feature 329 - a NEW case. The old path is built by concatenation so the old-layout check (retired by feature 383; it read
# this file) did not count it; the global git config is switched off so the case proves the SCRIPT passes
# merge.directoryRenames, not the container's ~/.gitconfig.
# the root has no dev/ since 484 T13 (the citation baseline is .settings/), so the move's `git mv "$OLDP/dev" dev` makes it afresh (repair r315 took it out first)
OLDP=".claude/skills/""karo"
D=$(topology mv)
( cd "$D/seed" && mkdir -p "$OLDP/dev" "$OLDP/karo" && printf 'a\nb\nc\n' > "$OLDP/dev/x.md" && echo 'X = 1' > "$OLDP/karo/a.py" \
  && git add -A && git commit -qm old-layout && git push -q "$D/github.git" HEAD:main )
OUT=$(GIT_CONFIG_GLOBAL=/dev/null syncmain "$D" sync-in); check "the clone takes the old layout" 0 $?
( cd "$D/main/.worktrees/c" && printf 'a\nB\nc\n' > "$OLDP/dev/x.md" && echo new > "$OLDP/dev/new.md" \
  && git add -A && git commit -qm in-flight )
( cd "$D/seed" && git mv "$OLDP/dev" dev && git mv "$OLDP/karo" karo && git commit -qm move && git push -q "$D/github.git" HEAD:main )
OUT=$(GIT_CONFIG_GLOBAL=/dev/null syncmain "$D" sync-in); check "sync-in merges the move into the clone with work in flight" 0 $?
C="$D/main/.worktrees/c"
grep -qx B "$C/dev/x.md" 2>/dev/null && yes_ || no_ "the clone's edit did not land on the moved file"
[ "$(cat "$C/dev/new.md" 2>/dev/null)" = new ] && yes_ || no_ "a file the clone added under the old directory did not follow the rename"
[ ! -e "$C/$OLDP" ] && yes_ || no_ "the old directory was left behind"
[ -z "$(git -C "$C" status --porcelain)" ] && yes_ || no_ "the merge left the clone dirty: $(git -C "$C" status --porcelain | head -3)"
}

case_28() {  # 3 s
# Asserts SYNC_IN_LOCK_BOUNDED.no_lock_at_tip.
# Asserts SYNC_IN_LOCK_BOUNDED.lock_wait_bounded.
echo "X. sync-in with the mirror lock held: no lock taken when the mirror is at the tip; the bounded wait when main moved (feature 442)"
D=$(topology bh)
# NO CLOCK IN THIS CASE (469 T14): the holder keeps the lock until $LREL exists (120 s at most), so "gave up" is read from the holder
# still holding when sync-in returns, as case_17's lock check (468 T58 r130). Its wall-clock bounds (12 s, then 10 s, on the whole
# sync-in) went red under load - lane-96's gate, 2026-12-02, "waited 10s" - while flock -w 1 had given up: the time was sync-in's own
# git work, and the `sleep 20` holder could let go before the third sync-in on a slow enough host (34 s runs pinned to one busy cpu)
LREL="$D/lock-release"
flock "$D/main/.worktrees/.sync.lock" sh -c 'i=0; while [ ! -f "$1" ] && [ $i -lt 2400 ]; do sleep 0.05; i=$((i+1)); done' _ "$LREL" & holder=$!
lock_held "$D/main/.worktrees/.sync.lock"
OUT=$(SYNC_LOCK_WAIT=15 syncmain "$D" sync-in); rc=$?
check "sync-in, the mirror at the tip, the lock held" 0 $rc
# the "mirror lock stayed busy" line carries "no lock asked": the lock is held throughout, so an ask would give up and say so
case "$OUT" in *"mirror lock stayed busy"*) echo "FAIL  sync-in asked for the lock with the mirror at the tip"; FAIL=$((FAIL+1)) ;; *) PASS=$((PASS+1)) ;; esac
( cd "$D/seed" && echo more > g && git add -A && git commit -qm upstream && git push -q "$D/github.git" HEAD:main )
OUT=$(SYNC_LOCK_WAIT=1 syncmain "$D" sync-in); rc=$?
kill -0 "$holder" 2>/dev/null && PASS=$((PASS+1)) || { echo "FAIL  sync-in waited behind a held lock (bounded at 1 s; it returned only once the holder let go)"; FAIL=$((FAIL+1)); }
: > "$LREL"; pkill -P "$holder" 2>/dev/null; kill "$holder" 2>/dev/null; wait "$holder" 2>/dev/null  # T205: and its child, which outlived the case
check "sync-in, main moved, the lock held" 0 $rc
expect_out "mirror lock stayed busy"
[ "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" = "$(git -C "$D/github.git" rev-parse main)" ] && PASS=$((PASS+1)) || { echo "FAIL  the clone did not merge GitHub main past a busy mirror"; FAIL=$((FAIL+1)); }
}

case_29() {  # 1 s
echo "Y. render-sync runs the Rust only: every map, then the pool index and the record site, a failing map stopping neither (449 T222)"
# the REAL Makefile's render-sync, in a throwaway repository whose gate is a stub: it writes each command it was handed, one a line,
# and fails `pool map --all` when MAP_FAILS is set (as the driver does when one map's engine refuses it, having drawn the others).
# Red on the recipe before T222: render-maps (since removed) was a prerequisite, so a failed map stopped make before the record site was looked at.
local R=$T/render-sync; mkdir -p "$R/scripts/gates" "$R/.settings"; makefile_copy "$HERE/../.." "$R"; mkdir -p "$R/.settings" && : > "$R/.settings/switches.toml"
cat > "$R/scripts/gates/karo-gate.sh" <<'STUB'
#!/usr/bin/env bash
# `switches map-skip` (477 T697): 1, silent, where the map work runs; its line and 0 where MAP_OFF stands for the switch read `off`
case "${1:-} ${2:-}" in "switches map-skip") [ -n "${MAP_OFF:-}" ] || exit 1; echo "map-work off: $3 skipped"; exit 0 ;; esac
case "${1:-} ${2:-}" in "log "*|"switches "*) exit 0 ;; esac
# the layout resolver (463 T076), answered from LAYOUT_<NAME> and unlogged; unset, exit 2, as a binary built before T076 answers;
# `layout shape` is never answered (exit 2, as once R0 drops it): no recipe asks it since 476 T96
if [ "${1:-}" = layout ]; then
  case "${2:-}" in main-checkout) v=${LAYOUT_MAIN:-} ;; switch-home) v=${LAYOUT_HOME:-} ;; coordinator) v=${LAYOUT_COORD:-} ;; *) v= ;; esac
  [ -n "$v" ] || exit 2; echo "$v"; exit 0
fi
echo "$*" >> "$(git rev-parse --show-toplevel)/.calls"
case "$*" in
  "pool map --all") echo "CACHED       pool/x/a"; [ -z "${MAP_FAILS:-}" ] || { echo "make map: pool/x/b: its engine refused it (exit 1)" >&2; exit 1; } ;;
  "pool index") echo "pool index: pool/index.html written (2 maps)" ;;
  "record site-stale"*) echo fresh ;;
esac
STUB
chmod +x "$R/scripts/gates/karo-gate.sh"; git -C "$R" init -q
local want; want=$(printf 'pool map --all\npool index\nrecord site-stale --root %s' "$R")
OUT=$(cd "$R" && MAP_FAILS=1 make --no-print-directory render-sync 2>&1); local rc=$?
[ "$rc" -ne 0 ] && yes_ || no_ "a failed map: render-sync exited 0, so the runner's status would say ok"
[ "$(cat "$R/.calls" 2>/dev/null)" = "$want" ] && yes_ || no_ "a failed map: the index and the site were not brought up to date after it - the stub was handed: $(cat "$R/.calls" 2>/dev/null | paste -sd '|')"
expect_out "pool/x/b: its engine refused it"
expect_out "render-sync: FAILED"
rm -f "$R/.calls"
OUT=$(cd "$R" && make --no-print-directory render-sync 2>&1); check "every map drawn: render-sync exits 0" 0 $?
[ "$(cat "$R/.calls" 2>/dev/null)" = "$want" ] && yes_ || no_ "render-sync did not run the driver, the index and the site, in that order: $(cat "$R/.calls" 2>/dev/null | paste -sd '|')"
expect_out "render-sync: the record's site fresh (research/site/index.html)"
# the map work off (477 T697): no map drawn, the skip said, the index and the site still brought up to date
rm -f "$R/.calls"
OUT=$(cd "$R" && MAP_OFF=1 MAP_FAILS=1 make --no-print-directory render-sync 2>&1); check "map work off: render-sync exits 0" 0 $?
[ "$(cat "$R/.calls" 2>/dev/null)" = "$(printf 'pool index\nrecord site-stale --root %s' "$R")" ] && yes_ || no_ "map work off: render-sync drew a map or skipped the index or the site: $(cat "$R/.calls" 2>/dev/null | paste -sd '|')"
expect_out "map-work off: render-sync's maps (pool map --all) skipped"
# the main-tree guard: the resolver's main-checkout is main, refused without the GM's override, which sync-with-main.sh sets
# (476 T54: the old shape's arm, a tree holding .clones/ is main, removed with step 11)
local RP; RP=$(cd "$R" && pwd -P); rm -f "$R/.calls"; mkdir -p "$R/.clones"
OUT=$(cd "$R" && make --no-print-directory render-sync 2>&1); check "a tree holding .clones/ is no longer main by it alone: render-sync runs" 0 $?
rm -rf "$R/.clones" "$R/.calls"; export LAYOUT_MAIN="$RP"
OUT=$(cd "$R" && make --no-print-directory render-sync 2>&1); local rc2=$?
[ "$rc2" -ne 0 ] && [ ! -e "$R/.calls" ] && yes_ || no_ "render-sync ran in a main tree without KARO_ALLOW_MAIN=1 (rc=$rc2)"
OUT=$(cd "$R" && KARO_ALLOW_MAIN=1 make --no-print-directory render-sync 2>&1); check "main with KARO_ALLOW_MAIN=1: render-sync runs" 0 $?
# the tree rendered is the one it runs in: render_cache's ARGS are taken where they name it (a clone's sync script not yet merged past
# T222 still passes them), and refused naming that where they name another tree or anything else
OUT=$(cd "$R" && KARO_ALLOW_MAIN=1 make --no-print-directory render-sync ARGS="--skill-dir $R --main-repo $R/." 2>&1); check "render-sync ARGS naming its own tree runs" 0 $?
OUT=$(cd "$R" && KARO_ALLOW_MAIN=1 make --no-print-directory render-sync ARGS="--skill-dir $R --main-repo /elsewhere" 2>&1); check "render-sync ARGS naming another tree refused" 2 $?
expect_out "renders the tree it runs in"
OUT=$(cd "$R" && KARO_ALLOW_MAIN=1 make --no-print-directory render-sync ARGS="wip/x.svg" 2>&1); check "render-sync ARGS of anything else refused" 2 $?
expect_out "which it does not take"
unset LAYOUT_MAIN
echo "Y2. the main-tree guard and builder-done's coordinator read from the layout resolver (463 T069; the shape no longer asked, 476 T96)"
# the develop branch layout: the main checkout holds no .clones/ once the clones are parked, and is main where the resolver says so;
# red before T069: the guard read only the .clones/ directory, so the layout's main checkout ran render-sync unrefused; red before
# 476 T96: the guard took main-checkout only where `layout shape` answered `layout`, and the stub answers no shape (as once R0 drops it)
rm -f "$R/.calls"
OUT=$(cd "$R" && LAYOUT_MAIN="$RP" make --no-print-directory render-sync 2>&1); rc2=$?
[ "$rc2" -ne 0 ] && [ ! -e "$R/.calls" ] && yes_ || no_ "the layout's main checkout (the resolver's main-checkout) ran render-sync without KARO_ALLOW_MAIN=1 (rc=$rc2)"
OUT=$(cd "$R" && LAYOUT_MAIN=/elsewhere make --no-print-directory render-sync 2>&1); check "a layout worktree (not the main checkout): render-sync runs" 0 $?
OUT=$(cd "$R" && make --no-print-directory render-sync 2>&1); check "no main-checkout answer (no binary): render-sync runs" 0 $?
# builder-done runs the gate of the resolver's coordinator: here the coordinator
# is not the common directory's parent (the layout's /karo/.worktrees/coordinator); red before T069, which read dirname(common)
local X=$T/coordinator; mkdir -p "$X/scripts/gates"
printf '#!/usr/bin/env bash\necho "coordinator $*" >> "%s/.calls"\n' "$R" > "$X/scripts/gates/karo-gate.sh"; chmod +x "$X/scripts/gates/karo-gate.sh"
rm -f "$R/.calls"
OUT=$(cd "$R" && LAYOUT_COORD="$X" MSG=m KARO_HAND_IN_HELD=1 make --no-print-directory builder-done T=T01 F=140 2>&1); check "builder-done, the coordinator elsewhere: exits 0" 0 $?
[ "$(cat "$R/.calls" 2>/dev/null)" = "coordinator land --hand-in T01 140" ] && yes_ || no_ "builder-done did not run the resolver's coordinator's gate: $(cat "$R/.calls" 2>/dev/null | paste -sd '|')"
# no layout answer (a binary built before T076, or none): refused naming the build, nothing handed in (476 T54: the old shape's
# fallback, the common directory's parent, is the main checkout in the new shape)
rm -f "$R/.calls"
OUT=$(cd "$R" && MSG=m KARO_HAND_IN_HELD=1 make --no-print-directory builder-done T=T01 F=140 2>&1); check "builder-done, no layout answer: refused" 2 $?
expect_out "layout coordinator, then run this again; nothing was handed in"
[ ! -e "$R/.calls" ] && yes_ || no_ "builder-done with no layout answer handed in: $(cat "$R/.calls" 2>/dev/null | paste -sd '|')"
}

case_30() {  # 1 s
# Asserts SYNC_IN_LOCK_BOUNDED.render_detached.
echo "Z. a render-sync that fails is FAILED in the runner's status, never ok (449 T222)"
# found by T222: the runner calls `render_sync || rc=$?`, and bash ignores `set -e` inside a `||` context, so the function went on past a
# failed `make render-sync` to the dirty check and returned its 0 - the status read ok over a failed render, and the next sync-in
# warned of nothing
D=$(topology rf)
printf 'render-sync:\n\t@echo "make map: pool/x/b: its engine refused it (exit 1)" >&2; exit 1\n' > "$D/main/Makefile"
OUT=$(cd "$D/main/.worktrees/c" && CLONE_MAIN="$D/main" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" render-sync 2>&1); local rc=$?
[ "$rc" -ne 0 ] && yes_ || no_ "render-sync exited 0 over a failed make render-sync"
( cd "$D/main/.worktrees/c" && CLONE_MAIN="$D/main" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" render-sync-runner >/dev/null 2>&1 )
grep -q '^FAILED .* exit [1-9]' "$D/main/.worktrees/.render-sync.status" 2>/dev/null && yes_ || no_ "the runner's status after a failed render: $(cat "$D/main/.worktrees/.render-sync.status" 2>/dev/null)"
}

case_33() {  # 461 T30: not yet measured
echo "33. sync-in over an uncommitted sectioned file main changed: take-tip takes main, the edit kept; a piece both changed moves nothing"
D=$(topology take)
c="$D/main/.worktrees/c"
( cd "$D/seed" && mkdir -p specs/open/features/461-x && printf -- '- [ ] T1 one\n- [ ] T2 two\n' > specs/open/features/461-x/tasks.md && git add -A && git commit -qm tasks && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "sync-in takes the tasks file" 0 $?
printf -- '- [ ] T1 one\n- [ ] T2 two, the clone'"'"'s\n' > "$c/specs/open/features/461-x/tasks.md"
( cd "$D/seed" && printf -- '- [x] T1 one\n- [ ] T2 two\n' > specs/open/features/461-x/tasks.md && git commit -qam tick && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "sync-in over the dirty tasks file" 0 $?
expect_out "a pull would stop on the clone's uncommitted specs/open/features/461-x/tasks.md"
[ "$(git -C "$c" rev-parse HEAD)" = "$(git -C "$D/github.git" rev-parse main)" ] && yes_ || no_ "the clone did not take GitHub main"
[ "$(cat "$c/specs/open/features/461-x/tasks.md")" = "$(printf -- '- [x] T1 one\n- [ ] T2 two, the clone'"'"'s')" ] && yes_ || no_ "the tick and the clone's edit not both kept: $(cat "$c/specs/open/features/461-x/tasks.md")"
# the same line changed otherwise on both sides: refused, the clone where it was
before=$(git -C "$c" rev-parse HEAD)
( cd "$D/seed" && printf -- '- [x] T1 one\n- [ ] T2 two, main'"'"'s\n' > specs/open/features/461-x/tasks.md && git commit -qam reword && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "a piece both changed is refused" 1 $?
expect_out "T2's section, changed otherwise on both sides"
expect_out "the clone did not take GitHub main"
[ "$(git -C "$c" rev-parse HEAD)" = "$before" ] && yes_ || no_ "the clone moved on a refused take"
}

case_34() {  # 461 T187: not yet measured
echo "34. both pulls of main merge the review ledger by row: a row both sides appended in one hunk is kept once (461 T187)"
# red first (2026-11-29): git's union of the same three files wrote the shared row twice, on both pulls (65ebf1d46b's shape)
D=$(topology ledger)
c="$D/main/.worktrees/c"
( cd "$D/seed" && mkdir -p .settings .tooling/logs/review-ledger && printf '# ledger\n\n| date | check |\n|---|---|\n| r0 | base |\n' > .tooling/logs/review-ledger/2026-10.md \
  && echo '.tooling/logs/review-ledger/*.md merge=union' > .gitattributes && git add -A && git commit -qm ledger && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "sync-in takes the ledger" 0 $?
# sync-in's pull: the clone and main each append the same pass beside a row of their own
printf '| a | clone |\n| s | both |\n' >> "$c/.tooling/logs/review-ledger/2026-10.md" && git -C "$c" commit -qam "clone rows"
( cd "$D/seed" && printf '| s | both |\n| b | main |\n' >> .tooling/logs/review-ledger/2026-10.md && git commit -qam "main rows" && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "sync-in over both sides' rows" 0 $?
[ "$(grep -c '^| s | both |$' "$c/.tooling/logs/review-ledger/2026-10.md")" = 1 ] && yes_ || no_ "sync-in's pull wrote the shared row twice: $(cat "$c/.tooling/logs/review-ledger/2026-10.md")"
grep -q '^| a | clone |$' "$c/.tooling/logs/review-ledger/2026-10.md" && grep -q '^| b | main |$' "$c/.tooling/logs/review-ledger/2026-10.md" && yes_ || no_ "sync-in's pull lost a side's row"
# the push's locked pull: the same again, main moved between the clone's last sync and its push
( cd "$D/seed" && git pull -q "$D/github.git" main && printf '| t | both |\n| d | main |\n' >> .tooling/logs/review-ledger/2026-10.md && git commit -qam "main rows 2" && git push -q "$D/github.git" HEAD:main )
printf '| e | clone |\n| t | both |\n' >> "$c/.tooling/logs/review-ledger/2026-10.md" && git -C "$c" commit -qam "clone rows 2"
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "the push over both sides' rows (3: it merged into a file it touched)" 3 $?
[ "$(grep -c '^| t | both |$' "$c/.tooling/logs/review-ledger/2026-10.md")" = 1 ] && yes_ || no_ "the push's pull wrote the shared row twice: $(cat "$c/.tooling/logs/review-ledger/2026-10.md")"
[ "$(git -C "$D/github.git" show main:.tooling/logs/review-ledger/2026-10.md | grep -c '^| t | both |$')" = 1 ] && yes_ || no_ "GitHub main holds the shared row twice"
# take-tip's merge in sync-in's pull's place (461 T30): the clone's committed rows and an uncommitted one, main's beside them
( cd "$D/seed" && git pull -q "$D/github.git" main && printf '| u | both |\n| g | main |\n' >> .tooling/logs/review-ledger/2026-10.md && git commit -qam "main rows 3" && git push -q "$D/github.git" HEAD:main )
printf '| h | clone |\n| u | both |\n' >> "$c/.tooling/logs/review-ledger/2026-10.md" && git -C "$c" commit -qam "clone rows 3"
printf '| i | uncommitted |\n' >> "$c/.tooling/logs/review-ledger/2026-10.md"
OUT=$(syncmain "$D" sync-in); check "sync-in over the dirty ledger" 0 $?
expect_out "a pull would stop on the clone's uncommitted .tooling/logs/review-ledger/2026-10.md"
[ "$(git -C "$c" show HEAD:.tooling/logs/review-ledger/2026-10.md | grep -c '^| u | both |$')" = 1 ] && yes_ || no_ "take-tip's merge wrote the shared row twice: $(git -C "$c" show HEAD:.tooling/logs/review-ledger/2026-10.md)"
grep -q '^| i | uncommitted |$' "$c/.tooling/logs/review-ledger/2026-10.md" && yes_ || no_ "take-tip lost the uncommitted row"
}

case_36() {  # 464 T135: not yet measured (about 3 s alone)
echo "36. sync-in's take-tip over the clone's own tick and an uncommitted tasks.md: the archive's rule and the tasks driver (464 T135)"
# red first (2026-11-30): take-tip refused "the clone's commits conflict" on archive/index.json and INDEX.md - two ticks' parts
# numbered alike (merge 2901fef6cb, renumbered by hand) - and refused the clone's uncommitted note under a task main ticked, which
# the pulls' tasks driver (461 T240) settles for the tick
D=$(topology archive)
c="$D/main/.worktrees/c"
split() { ( cd "$1" && under_make scripts/gates/karo-gate.sh plan split 461 >/dev/null ); }
( cd "$D/seed" && git pull -q "$D/github.git" main && mkdir -p specs/open/features/461-x && printf '# plan\n' > specs/open/features/461-x/plan.md \
  && printf -- '- [ ] T92 ninety-two\n- [ ] T300 three hundred\n- [ ] T193 one-nine-three\n- [ ] T240 two-four-oh\n' > specs/open/features/461-x/tasks.md \
  && printf '# 461-x - ticked\n\n- [x] T1 one\n' > specs/open/features/461-x/tasks-done.md && split . && git add -A && git commit -qm archive \
  && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "sync-in takes the archive" 0 $?
# the clone ticks T92 (part 002), committed and not pushed; main ticks T240 and T193 (parts 002, 003)
( cd "$c" && printf -- '- [ ] T300 three hundred\n- [ ] T193 one-nine-three\n- [ ] T240 two-four-oh\n' > specs/open/features/461-x/tasks.md \
  && printf '# 461-x - ticked\n\n- [x] T92 ninety-two\n' > specs/open/features/461-x/tasks-done.md && split . && git add -A && git commit -qm "tick T92" )
( cd "$D/seed" && printf -- '- [ ] T92 ninety-two\n- [ ] T300 three hundred\n' > specs/open/features/461-x/tasks.md \
  && printf '# 461-x - ticked\n\n- [x] T240 two-four-oh\n' > specs/open/features/461-x/tasks-done.md && split . \
  && printf '# 461-x - ticked\n\n- [x] T193 one-nine-three\n' > specs/open/features/461-x/tasks-done.md && split . \
  && git add -A && git commit -qm "tick T240 T193" && git push -q "$D/github.git" HEAD:main )
# the clone's uncommitted work: a note under T240, which main ticked, and a task filed at the end
printf -- '- [ ] T300 three hundred\n- [ ] T193 one-nine-three\n- [ ] T240 two-four-oh\n      note: the clone'"'"'s\n- [ ] T301 filed\n' > "$c/specs/open/features/461-x/tasks.md"
OUT=$(syncmain "$D" sync-in); check "sync-in over the clone's tick and its uncommitted tasks.md" 0 $?
expect_out "a pull would stop on the clone's uncommitted specs/open/features/461-x/tasks.md"
git -C "$c" merge-base --is-ancestor "$(git -C "$D/github.git" rev-parse main)" HEAD && yes_ || no_ "the clone did not take GitHub main: $OUT"
a="$c/specs/open/features/461-x/archive"
[ -f "$a/tasks-done/002-T240-T240.md" ] && [ -f "$a/tasks-done/003-T193-T193.md" ] && [ -f "$a/tasks-done/004-T92-T92.md" ] \
  && [ ! -e "$a/tasks-done/002-T92-T92.md" ] && yes_ || no_ "main's parts not kept, or T92's not renumbered after them: $(ls "$a/tasks-done" 2>&1)"
grep -q '"tasks-done/004-T92-T92.md"' "$a/index.json" && grep -q '"tasks-done/002-T240-T240.md"' "$a/index.json" && yes_ || no_ "the index does not hold both sides' parts: $(cat "$a/index.json" 2>&1)"
[ -z "$(git -C "$c" diff --name-only --diff-filter=U)" ] && [ -z "$(git -C "$c" status --porcelain -- specs/open/features/461-x/archive)" ] && yes_ || no_ "the archive left unmerged or uncommitted: $(git -C "$c" status --porcelain)"
[ "$(cat "$c/specs/open/features/461-x/tasks.md")" = "$(printf -- '- [ ] T300 three hundred\n- [ ] T301 filed')" ] && yes_ || no_ "the ticks and the clone's filing not both kept: $(cat "$c/specs/open/features/461-x/tasks.md")"
wt=$(git -C "$c" worktree list); grep -q take-tip <<< "$wt" && no_ "take-tip left its merge's worktree: $wt" || yes_
}

case_37() {  # 465 T13: not yet measured
echo "37. sync-in's take-tip over the clone's own tick into a feature's flat done files: the done files' merge (465 T13)"
# red first (2026-12-01): take-tip refused "the clone's commits conflict" on tasks-done.md - two ticks at its end, a feature with no
# archive yet (465's sync of ~06:30Z, merge e24b28c711 united by hand) - its filter let only the archive's index and note reach the rule
D=$(topology donefiles)
c="$D/main/.worktrees/c"
( cd "$D/seed" && git pull -q "$D/github.git" main && mkdir -p specs/open/features/465-x && printf '# plan\n' > specs/open/features/465-x/plan.md \
  && printf -- '- [ ] T92 ninety-two\n- [ ] T300 three hundred\n- [ ] T240 two-four-oh\n' > specs/open/features/465-x/tasks.md \
  && printf '# 465-x - ticked\n\n- [x] T1 one\n' > specs/open/features/465-x/tasks-done.md && git add -A && git commit -qm base \
  && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "sync-in takes the base" 0 $?
( cd "$c" && printf -- '- [ ] T300 three hundred\n- [ ] T240 two-four-oh\n' > specs/open/features/465-x/tasks.md \
  && printf -- '- [x] T92 ninety-two\n' >> specs/open/features/465-x/tasks-done.md && git add -A && git commit -qm "tick T92" )
( cd "$D/seed" && printf -- '- [ ] T92 ninety-two\n- [ ] T300 three hundred\n' > specs/open/features/465-x/tasks.md \
  && printf -- '- [x] T240 two-four-oh\n' >> specs/open/features/465-x/tasks-done.md && git add -A && git commit -qm "tick T240" \
  && git push -q "$D/github.git" HEAD:main )
printf -- '- [ ] T300 three hundred\n- [ ] T240 two-four-oh\n- [ ] T301 filed\n' > "$c/specs/open/features/465-x/tasks.md"
OUT=$(syncmain "$D" sync-in); check "sync-in over the clone's tick in the flat done file" 0 $?
git -C "$c" merge-base --is-ancestor "$(git -C "$D/github.git" rev-parse main)" HEAD && yes_ || no_ "the clone did not take GitHub main: $OUT"
[ "$(cat "$c/specs/open/features/465-x/tasks-done.md")" = "$(printf -- '# 465-x - ticked\n\n- [x] T1 one\n- [x] T240 two-four-oh\n- [x] T92 ninety-two')" ] \
  && yes_ || no_ "main's tick and the clone's not both kept, main's first: $(cat "$c/specs/open/features/465-x/tasks-done.md")"
[ -z "$(git -C "$c" diff --name-only --diff-filter=U)" ] && [ ! -e "$c/specs/open/features/465-x/archive" ] && yes_ || no_ "left unmerged, or an archive made: $(git -C "$c" status --porcelain)"
[ "$(cat "$c/specs/open/features/465-x/tasks.md")" = "$(printf -- '- [ ] T300 three hundred\n- [ ] T301 filed')" ] && yes_ || no_ "the ticks and the clone's filing not both kept: $(cat "$c/specs/open/features/465-x/tasks.md")"
}

case_35() {  # 461 T232: not yet measured
# Asserts SYNC_IN_LOCK_BOUNDED.push_refreshes_checkout.
echo "35. mirror refreshes the mirror alone from GitHub main (the correctness tier's direct push), the clone left alone"
D=$(topology mirror)
( cd "$D/seed" && echo more > g && git add -A && git commit -qm upstream && git push -q "$D/github.git" HEAD:main )
before=$(git -C "$D/main/.worktrees/c" rev-parse HEAD)
OUT=$(syncmain "$D" mirror); check "mirror" 0 $?
[ "$(git -C "$D/main" rev-parse HEAD)" = "$(git -C "$D/github.git" rev-parse main)" ] && yes_ || no_ "mirror not advanced by mirror"
[ "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" = "$before" ] && yes_ || no_ "clone was touched by mirror"
# the push that moved main starts the render too (494 T45): the tier's direct push runs no `done`, and only the next prompt rendered it
printf 'render-sync:\n\t@echo drawn >> %s\n' "$D/drawn" > "$D/main/Makefile"
OUT=$(syncmain "$D" mirror); check "mirror, the checkout holding a Makefile" 0 $?
expect_out "render-sync started in the background"
for _ in $(seq 1 300); do grep -q '^ok' "$D/main/.worktrees/.render-sync.status" 2>/dev/null && break; sleep 0.05; done
[ -s "$D/drawn" ] && yes_ || no_ "mirror started no render: $(cat "$D/main/.worktrees/.render-sync.status" 2>/dev/null)"
rm -f "$D/main/Makefile"
# a mirror that cannot fast-forward (a commit made in it by hand) fails, naming why
( cd "$D/main" && echo stray > s && git add -A && git commit -qm stray )
( cd "$D/seed" && echo again > h && git add -A && git commit -qm upstream2 && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" mirror); check "mirror refused on a diverged mirror" 1 $?
expect_out "cannot fast-forward to GitHub main"
}

case_38() {  # 463 T071: not yet measured
echo "38. the main checkout is the layout resolver's (463 T071): no CLONE_MAIN seam; the lock beside the trees (476 T56)"
# the checkout holds the common directory, every tree under .worktrees/, the registry naming the coordinator's (476 T56: the old
# shape's half, a clone whose grandparent was main, removed); the sync lock and the render runner's files under .worktrees/, no .clones/
D=$(topology layout-new)
local M; M="$D/main"
git -C "$M" worktree add -q --detach "$M/.worktrees/b1" origin/main
( cd "$D/seed" && echo more > g && git add -A && git commit -qm upstream && git push -q "$D/github.git" HEAD:main )
OUT=$(cd "$M/.worktrees/c" && CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" sync-in 2>&1); check "sync-in from the coordinator's tree" 0 $?
gh=$(git -C "$D/github.git" rev-parse main)
[ "$(git -C "$M" rev-parse HEAD)" = "$gh" ] && yes_ || no_ "the main checkout (the mirror) did not fast-forward"
[ "$(git -C "$M" rev-parse refs/remotes/origin/main)" = "$gh" ] && yes_ || no_ "the one origin/main every tree shares was not refreshed"
git -C "$M/.worktrees/c" merge-base --is-ancestor "$gh" HEAD && yes_ || no_ "the coordinator's tree did not take GitHub main"
[ -f "$M/.worktrees/.sync.lock" ] && yes_ || no_ "the sync lock is not under .worktrees/"
[ ! -e "$M/.clones" ] && yes_ || no_ "sync-in made the old shape's .clones/"
( cd "$D/seed" && echo again > h && git add -A && git commit -qm upstream2 && git push -q "$D/github.git" HEAD:main )
OUT=$(cd "$M/.worktrees/b1" && CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" mirror 2>&1); check "mirror from a builder's tree" 0 $?
[ "$(git -C "$M" rev-parse HEAD)" = "$(git -C "$D/github.git" rev-parse main)" ] && yes_ || no_ "mirror did not advance the main checkout"
OUT=$(cd "$M" && CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" sync-in 2>&1); check "the main checkout refused" 1 $?
expect_out "this is MAIN"
# a tree outside .worktrees/ (a worktree of the checkout made elsewhere) is refused, the old shape's .clones/ with it
git -C "$M" worktree add -q --detach "$D/elsewhere" origin/main
OUT=$(cd "$D/elsewhere" && CLONE_MAIN="$M" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" sync-in 2>&1); check "a tree outside .worktrees/ refused" 1 $?
expect_out "is not a tree under $M/.worktrees/"
git -C "$M" worktree add -q --detach "$M/.clones/old" origin/main
OUT=$(cd "$M/.clones/old" && CLONE_MAIN="$M" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" sync-in 2>&1); check "a tree under the old shape's .clones/ refused" 1 $?
expect_out "is not a tree under $M/.worktrees/"
}

case_39() {  # 469 T11: 0 s with the stub; the unfixed suite's real ssh ran to the 15 s timeout here
echo "39. no fixture's git reaches the network over ssh (469 T11): an ssh remote fails at once, so the suite ends within its bound"
# 192.0.2.1 is TEST-NET-1 (RFC 5737), never routed: a real ssh hangs there (past 12 s plain, 5 s under T10's ConnectTimeout, and
# past 10 s under the correctness tier's load), so only a git that never runs ssh answers within 2 s; `timeout 15` keeps the unfixed
# suite's red case from hanging its part
local s rc secs
s=$(date +%s); OUT=$(timeout 15 git ls-remote ssh://git@192.0.2.1/t11.git 2>&1); rc=$?; secs=$(( $(date +%s) - s ))
[ "$rc" != 124 ] && [ "$secs" -le 2 ] && yes_ || no_ "an ssh remote did not fail within 2 s (rc=$rc, ${secs} s): the suite's git runs a real ssh"
expect_out "no fixture may reach the network"
}

# the stub as `make task-add` writes it: the plan crate's TEMPLATE, its literals joined
stub() { python3 -c 'import re,sys; s=open(sys.argv[1]).read(); b=s[s.index("pub const TEMPLATE: &str = concat!("):]; b=b[:b.index("\"#);")+3]; print("".join(a or q for a,q in re.findall(r"r#\"(.*?)\"#|\"([^\"]*)\"", b[b.index("(")+1:], re.S)).replace("{T}", sys.argv[2]), end="")' "$HERE/../../rust/gate/crates/plan/src/plan/template.rs" "$1"; }

case_41() {  # 468 T74: not yet measured
echo "41. both pulls of main drop a closed task's stale stub: the clone filed the task with its stub, main withdrew it (468 T74)"
# red first (2026-12-02): plan.md merged as text, so both pulls kept the clone's unfilled stub of T67 beside main's withdrawal of it
D=$(topology stubs)
c="$D/main/.worktrees/c"
( cd "$D/seed" && git pull -q "$D/github.git" main && mkdir -p specs/open/features/468-x && printf '# plan\n\n### T66 six\n\nFilled.\n\n' > specs/open/features/468-x/plan.md \
  && printf -- '- [ ] T66 six\n' > specs/open/features/468-x/tasks.md && task_files specs/open/features/468-x && git add -A && git commit -qm feature && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "sync-in takes the feature" 0 $?
# sync-in's pull: the clone files T67 with its stub; main files it, withdraws it and archives it (its tasks.md as it was)
( cd "$c" && printf -- '- [ ] T67 seven\n' >> specs/open/features/468-x/tasks.md && task_files specs/open/features/468-x add && stub T67 >> specs/open/features/468-x/plan.md && git add specs && git commit -qam "file T67" )
grep -q '^### T67 (' "$c/specs/open/features/468-x/plan.md" && yes_ || no_ "the fixture: the clone's stub of T67"
( cd "$D/seed" && printf -- '- [x] T67 seven Withdrawn 2026-12-02: a duplicate\n' > specs/open/features/468-x/tasks-done.md && git add -A \
  && git commit -qm "withdraw T67" && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "sync-in over the clone's stub and main's withdrawal" 0 $?
expect_out "the pull's stale stubs of closed tasks dropped - specs/open/features/468-x/plan.md (T67)"
grep -q 'T67' "$c/specs/open/features/468-x/plan.md" && no_ "sync-in's pull kept T67's stale stub" || yes_
[ -z "$(git -C "$c" status --porcelain -- specs)" ] && yes_ || no_ "the stub's drop left uncommitted: $(git -C "$c" status --porcelain)"
# the push's locked pull: the same with T68, main moved between the clone's last sync and its push
( cd "$c" && printf -- '- [ ] T68 eight\n' >> specs/open/features/468-x/tasks.md && task_files specs/open/features/468-x add && stub T68 >> specs/open/features/468-x/plan.md && git add specs && git commit -qam "file T68" )
( cd "$D/seed" && git pull -q "$D/github.git" main && printf -- '- [x] T68 eight Withdrawn 2026-12-02: a duplicate\n' >> specs/open/features/468-x/tasks-done.md \
  && git commit -qam "withdraw T68" && git push -q "$D/github.git" HEAD:main )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "the push over the clone's stub (3: it merged into a file it touched)" 3 $?
p=$(git -C "$D/github.git" show main:specs/open/features/468-x/plan.md) && seen p -q 'T68' && no_ "the push's pull kept T68's stale stub on GitHub main" || yes_
}

case_50() {  # S1241: not yet measured
echo "50. the coordinator's sync-in drops a stale stub at the merge it makes: main's with no develop, develop's where one stands (S1241)"
# the tree takes one of the two and never both, since develop's being there is what decides (S2147)
D=$(topology stubs-twice)
local M c dev f=specs/open/features/468-x; M="$D/main"; c="$M/.worktrees/c"; dev="$M/.worktrees/dev"
( cd "$D/seed" && git pull -q "$D/github.git" main && mkdir -p $f && printf '# plan\n\n### T66 six\n\nFilled.\n\n' > $f/plan.md \
  && printf -- '- [ ] T66 six\n' > $f/tasks.md && git add -A && git commit -qm feature && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "sync-in takes the feature" 0 $?
git -C "$M" worktree add -q --detach "$dev" "$(git -C "$c" rev-parse HEAD)"
withdraws() { printf -- "- [x] $1 it Withdrawn 2026-12-02: a duplicate\n" >> $f/tasks-done.md && git add -A && git commit -qm "withdraw $1"; }
files() { printf -- "- [ ] $1 it\n" >> $f/tasks.md && stub "$1" >> $f/plan.md && git commit -qam "file $1" && grep -q "^### $1 (" $f/plan.md; }
develops() { git -C "$M" update-ref refs/heads/develop "$(git -C "$dev" rev-parse HEAD)"; }
dropped() { # <task> <what>
  check "$2" 0 "$3"
  expect_out "the pull's stale stubs of closed tasks dropped - $f/plan.md ($1)"
  grep -q "$1" "$c/$f/plan.md" && no_ "$2: $1's stale stub was kept" || yes_
  [ -z "$(git -C "$c" status --porcelain -- specs)" ] && yes_ || no_ "$2: left uncommitted: $(git -C "$c" status --porcelain)"
}
# no develop: main's merge brings the withdrawal
( cd "$c" && files T67 ) && ( cd "$D/seed" && withdraws T67 && git push -q "$D/github.git" HEAD:main ) && yes_ || no_ "the fixture of T67"
OUT=$(syncmain "$D" sync-in); dropped T67 "main withdrew it" $?
# develop there: its merge brings it, and main, which moved too, is not taken
git -C "$dev" checkout -q --detach "$(git -C "$c" rev-parse HEAD)"
( cd "$c" && files T68 ) && ( cd "$D/seed" && echo two > g2 && git add g2 && git commit -qm two && git push -q "$D/github.git" HEAD:main ) \
  && ( cd "$dev" && withdraws T68 ) && develops && yes_ || no_ "the fixture of T68"
OUT=$(syncmain "$D" sync-in); dropped T68 "develop withdrew it" $?
expect_out "took develop's tip"
[ -e "$c/g2" ] && no_ "the tree took GitHub main beside develop" || yes_
}

case_42() {  # 463 T100: not yet measured
echo "42. sync-in in the coordinator's tree takes develop's tip; another tree takes main alone (463 T100)"
# Asserts SYNC_IN_LOCK_BOUNDED.staged_tree_takes_develop.
# the coordinator's tree tracks develop (the tools build from it, its builders start at it, 464 T62), and clone-sync judges it stale
# against develop's tip - so its sync must take develop, or the guard refuses what the sync cannot mend. red before T100: the sync took
# GitHub main alone, and develop's promoted commit stayed outside the tree. (476 T56: the old shape's clone, which took main alone, gone;
# a tree the registry does not name coordinator stands in for it)
D=$(topology layout-develop)
local M dv; M="$D/main"
# develop one commit past main: the correctness tier promoted work the coordinator's tree lacks
( cd "$M/.worktrees/c" && echo promoted > dv && git add dv && git commit -qm promoted && git update-ref refs/heads/develop HEAD && git checkout -q --detach HEAD~1 )
dv=$(git -C "$M" rev-parse refs/heads/develop)
OUT=$(syncmain "$D" sync-in); check "sync-in with develop ahead" 0 $?
git -C "$M/.worktrees/c" merge-base --is-ancestor "$dv" HEAD && yes_ || no_ "the coordinator's tree did not take develop's tip"
expect_out "took develop"
# a tree the registry names nothing: develop ahead of it is left alone (its sync-in takes main, never develop)
git -C "$M" worktree add -q --detach "$M/.worktrees/b1" origin/main
OUT=$(cd "$M/.worktrees/b1" && CLONE_MAIN="$M" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" sync-in 2>&1); check "another tree: sync-in with develop ahead" 0 $?
git -C "$M/.worktrees/b1" merge-base --is-ancestor "$dv" HEAD && no_ "a tree not the coordinator's took develop" || yes_
}

case_43() {  # 477 T184: not yet measured
echo "43. the edit hook's sync-in asks every gate query of the binary there is and builds none, and times its steps (477 T184)"
# Asserts SYNC_IN_LOCK_BOUNDED.hook_builds_no_gate.
# red before T184: take_develop's `layout coordinator`, the pool index's fallback and state-sync's layout queries ran with neither
# KARO_GATE_STALE_OK nor KARO_GATE_NO_BUILD, so a stale gate was rebuilt behind a build slot inside the 60 s UserPromptSubmit hook
# (2026-12-08 12:43:58Z and 12:44:58Z, 477 T180's report). The tree runs its own copy of the script, so its own gate is this logging
# wrapper; its pool walk fails under STALE_OK alone, as a stale binary's can, so the Makefile's fallback runs too
D=$(topology hook-gates)
local c real glog; c="$D/main/.worktrees/c"; glog="$D/gate-calls"
real=$(cd "$HERE/../.." && pwd)/scripts/gates/karo-gate.sh
cat > "$c/scripts/gates/karo-gate.sh" <<EOF
#!/usr/bin/env bash
printf '%s %s %s\n' "\${KARO_GATE_STALE_OK:--}" "\${KARO_GATE_NO_BUILD:--}" "\$*" >> "$glog"
[ "\$*" = "pool index" ] && [ -n "\${KARO_GATE_STALE_OK:-}" ] && [ -z "\${KARO_GATE_NO_BUILD:-}" ] && exit 1
exec "$real" "\$@"
EOF
# the recipe with where its scripts stand (S2834)
{ echo 'TOOLS_AT = $(CURDIR)'; awk '/^pool-index-if-stale:/{p=1;print;next} p&&/^\t/{print;next} p{exit}' <(makefile_text "$HERE/../.."); } > "$c/Makefile"  # the recipe starts the gate at TOOLS_AT (S2834)
( cd "$D/seed" && echo more > g && git add -A && git commit -qm upstream && git push -q "$D/github.git" HEAD:main ) && git -C "$D/main" fetch -q origin  # the ref as a push here leaves it
OUT=$(cd "$c" && CLONE_MAIN="$D/main" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$c/scripts/sync-with-main.sh" sync-in --hook 2>&1)
check "the hook's sync-in" 0 $?
calls=$(grep -c . "$glog" 2>/dev/null)
[ "${calls:-0}" -ge 3 ] && yes_ || no_ "the hook's sync-in asked the gate fewer than 3 times: $(cat "$glog" 2>/dev/null)"
grep -v '^1 1 ' "$glog" >/dev/null && no_ "a gate query on the hook's path could build: $(grep -v '^1 1 ' "$glog")" || yes_
grep -q '^1 1 layout coordinator$' "$glog" && yes_ || no_ "take_develop's layout query was not asked: $(cat "$glog")"
grep -q '^1 1 pool index$' "$glog" && yes_ || no_ "the pool index was not asked: $(cat "$glog")"
# each step's seconds, beside the trees: a start line, then its end with its seconds
local steps="$D/main/.worktrees/.sync-in.steps.log"
for s in setup fetch mirror take-main take-develop pool-index; do
  grep -Eq " step=$s [0-9]+\.[0-9]{3}s\$" "$steps" 2>/dev/null && yes_ || no_ "no seconds for step $s: $(cat "$steps" 2>/dev/null)"
done
grep -Eq ' hook end exit=0 [0-9]+\.[0-9]{3}s$' "$steps" && yes_ || no_ "no end line: $(cat "$steps" 2>/dev/null)"
# by hand the queries are as before: a fresh gate is built where it is stale
: > "$glog"
OUT=$(cd "$c" && CLONE_MAIN="$D/main" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$c/scripts/sync-with-main.sh" sync-in 2>&1)
check "a sync-in by hand" 0 $?
grep -q '^- - layout coordinator$' "$glog" && yes_ || no_ "a hand sync-in asked its layout query under the hook's no-build: $(cat "$glog")"
grep -Eq ' hand end exit=0 [0-9]+\.[0-9]{3}s$' "$steps" && yes_ || no_ "the hand run's end is not labeled hand: $(cat "$steps" 2>/dev/null)"
}

case_44() {  # 477 T188: not yet measured
echo "44. the edit hook's sync-in takes main through take-tip with its archive's gate calls building none (477 T188)"
# Asserts SYNC_IN_LOCK_BOUNDED.hook_builds_no_gate.
# red before T188: sync_in ran take-tip.sh outside built_only, so where the clone's uncommitted work sent the take there and only the
# archive conflicted, archive_merge asked `layout common` with neither KARO_GATE_STALE_OK nor KARO_GATE_NO_BUILD and `land
# --merge-archive` with STALE_OK alone - either could build the gate inside the hook's 60 s (477 T184's tier review, finding f390).
# case_36's fixture (both sides tick into one archive, the clone holding an uncommitted tasks.md), its gate case_43's logging wrapper
D=$(topology hook-take)
local c real glog; c="$D/main/.worktrees/c"; glog="$D/gate-calls"
real=$(cd "$HERE/../.." && pwd)/scripts/gates/karo-gate.sh
split() { ( cd "$1" && under_make scripts/gates/karo-gate.sh plan split 461 >/dev/null ); }
( cd "$D/seed" && git pull -q "$D/github.git" main && mkdir -p specs/open/features/461-x && printf '# plan\n' > specs/open/features/461-x/plan.md \
  && printf -- '- [ ] T92 ninety-two\n- [ ] T300 three hundred\n- [ ] T240 two-four-oh\n' > specs/open/features/461-x/tasks.md \
  && printf '# 461-x - ticked\n\n- [x] T1 one\n' > specs/open/features/461-x/tasks-done.md && split . && git add -A && git commit -qm archive \
  && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "sync-in takes the archive" 0 $?
( cd "$c" && printf -- '- [ ] T300 three hundred\n- [ ] T240 two-four-oh\n' > specs/open/features/461-x/tasks.md \
  && printf '# 461-x - ticked\n\n- [x] T92 ninety-two\n' > specs/open/features/461-x/tasks-done.md && split . && git add -A && git commit -qm "tick T92" )
( cd "$D/seed" && printf -- '- [ ] T92 ninety-two\n- [ ] T300 three hundred\n' > specs/open/features/461-x/tasks.md \
  && printf '# 461-x - ticked\n\n- [x] T240 two-four-oh\n' > specs/open/features/461-x/tasks-done.md && split . \
  && git add -A && git commit -qm "tick T240" && git push -q "$D/github.git" HEAD:main ) && git -C "$D/main" fetch -q origin  # the ref as a push here leaves it
printf -- '- [ ] T300 three hundred\n- [ ] T240 two-four-oh\n- [ ] T301 filed\n' > "$c/specs/open/features/461-x/tasks.md"
cat > "$c/scripts/gates/karo-gate.sh" <<EOF
#!/usr/bin/env bash
printf '%s %s %s\n' "\${KARO_GATE_STALE_OK:--}" "\${KARO_GATE_NO_BUILD:--}" "\$*" >> "$glog"
exec "$real" "\$@"
EOF
OUT=$(cd "$c" && CLONE_MAIN="$D/main" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$c/scripts/sync-with-main.sh" sync-in --hook 2>&1)
check "the hook's sync-in over the clone's tick and its uncommitted tasks.md" 0 $?
expect_out "a pull would stop on the clone's uncommitted specs/open/features/461-x/tasks.md"
git -C "$c" merge-base --is-ancestor "$(git -C "$D/github.git" rev-parse main)" HEAD && yes_ || no_ "the clone did not take GitHub main: $OUT"
[ -f "$c/specs/open/features/461-x/archive/tasks-done/003-T92-T92.md" ] && yes_ || no_ "the archive's rule did not renumber the clone's part: $(ls "$c/specs/open/features/461-x/archive/tasks-done" 2>&1)"
grep -q '^[^ ]* [^ ]* layout common$' "$glog" && grep -q '^[^ ]* [^ ]* land --merge-archive$' "$glog" && yes_ \
  || no_ "the take's archive merge did not ask the gate: $(cat "$glog" 2>/dev/null)"
grep -v '^1 1 ' "$glog" >/dev/null && no_ "a gate query on the hook's take could build: $(grep -v '^1 1 ' "$glog")" || yes_
}

case_45() {  # 477 T452: not yet measured
echo "45. under the staged tiers the coordinator's tree takes develop, never GitHub main; another tree still takes main (477 T452)"
# Asserts SYNC_IN_LOCK_BOUNDED.staged_tree_takes_develop.
# red before T452: the prompt hook's sync-in merged GitHub main into the coordinator's tree (7e997e81f6, 2026-12-13), an archive
# staging did not hold, and every later make file-staged stopped on it; promotion's integrate brings main, never this sync
D=$(topology staged-main)
local M c gh dv; M="$D/main"; c="$M/.worktrees/c"
( cd "$c" && git commit -q --allow-empty -m staged && git update-ref refs/heads/develop HEAD )
( cd "$D/seed" && echo upstream > g && git add -A && git commit -qm upstream && git push -q "$D/github.git" HEAD:main )
gh=$(git -C "$D/github.git" rev-parse main)
OUT=$(syncmain "$D" sync-in); check "staged: sync-in with GitHub main ahead" 0 $?
git -C "$c" merge-base --is-ancestor "$gh" HEAD && no_ "the staged coordinator's tree took GitHub main: $OUT" || yes_
expect_out "takes develop, never GitHub main"
follows "$M" || no_ "the mirror did not follow develop"
# develop still moves it
( cd "$c" && echo promoted > dv && git add dv && git commit -qm promoted && git update-ref refs/heads/develop HEAD && git checkout -q --detach HEAD~1 )
dv=$(git -C "$M" rev-parse refs/heads/develop)
OUT=$(syncmain "$D" sync-in); check "staged: sync-in with develop ahead" 0 $?
git -C "$c" merge-base --is-ancestor "$dv" HEAD && yes_ || no_ "the staged coordinator's tree did not take develop's tip: $OUT"
# a tree the registry does not name the coordinator's still takes main
git -C "$M" worktree add -q --detach "$M/.worktrees/b1" "$gh~1"
OUT=$(cd "$M/.worktrees/b1" && CLONE_MAIN="$M" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" sync-in 2>&1); check "staged: another tree's sync-in" 0 $?
git -C "$M/.worktrees/b1" merge-base --is-ancestor "$gh" HEAD && yes_ || no_ "a tree not the coordinator's did not take GitHub main: $OUT"
}

# a remote that HANGS (494 T45): an ssh origin whose ssh marks that it was asked, then answers nothing for <seconds> and marks its end
hangs() { # <topology dir> <seconds>: exports the stub for the case's own runs; $1/asked and $1/ended are its marks
  git -C "$1/main" remote set-url origin ssh://git@example.invalid/hangs.git
  HANG="t45_hang() { echo asked >> '$1/asked'; sleep $2; echo ended >> '$1/ended'; return 255; }; t45_hang"
}
hung() { # <topology dir> <tree> args: the script in that tree over the hanging remote, by name and by URL
  local d=$1 t=$2; shift 2
  ( cd "$t" && GIT_SSH_COMMAND="$HANG" CLONE_MAIN="$d/main" CLONE_GITHUB=ssh://git@example.invalid/hangs.git GITHUB_TOKEN=unused "$SYNC" "$@" 2>&1 )
}
staged_c() { # <topology dir>: the coordinator's tree at the staged tiers, develop at its HEAD
  ( cd "$1/main/.worktrees/c" && echo there > staged && git add staged && git commit -qm staged && git update-ref refs/heads/develop HEAD )
}

# the main checkout waited for until it stands, detached, at develop and its runner has ended (15 s at most)
follows() { # <main checkout>
  local _
  for _ in $(seq 1 300); do
    [ "$(git -C "$1" rev-parse HEAD)" = "$(git -C "$1" rev-parse refs/heads/develop)" ] && flock -n "$1/.worktrees/.render-sync.running" true && ! git -C "$1" symbolic-ref -q HEAD >/dev/null && return 0
    sleep 0.05
  done
  return 1
}
ended() { local _; for _ in $(seq 1 300); do grep -q "$2" "$1/.worktrees/.render-sync.status" 2>/dev/null && return 0; sleep 0.05; done; return 1; }  # <main checkout> <what its status holds>
promoted() { ( cd "$1" && git checkout -q --detach refs/heads/develop && echo "$2" > dv && git add dv && git commit -qm "$2" && git update-ref refs/heads/develop HEAD ); }  # <tree> <word>

case_49() {  # S1497: not yet measured
# Asserts SYNC_IN_LOCK_BOUNDED.checkout_follows_develop.
# Asserts SYNC_IN_LOCK_BOUNDED.checkout_moved_clean.
# Asserts SYNC_IN_LOCK_BOUNDED.diverged_checkout_stops.
echo "49. under the staged tiers the main checkout follows develop: moved behind a render, never over work in it, back on main with no develop (S1497)"
D=$(topology follow)
local M c b s; M="$D/main"; c="$M/.worktrees/c"; s="$M/.worktrees/.render-sync.status"
# with no develop nothing is moved
OUT=$(syncmain "$D" follow); check "follow with no develop" 0 $?
[ ! -e "$s" ] && [ "$(git -C "$M" symbolic-ref HEAD)" = refs/heads/main ] && yes_ || no_ "follow moved a checkout with no develop: $OUT"
staged_c "$D"
OUT=$(syncmain "$D" follow); check "follow after a promotion" 0 $?
follows "$M" && yes_ || no_ "the checkout did not follow develop: $(cat "$s" "$M/.worktrees/.render-sync.log")"
[ -f "$M/staged" ] && [ -z "$(git -C "$M" status --porcelain --untracked-files=no)" ] && yes_ || no_ "the checkout's files are not develop's"
# a render holds the lock: the checkout stands until it ends, then moves
promoted "$c" two; b=$(git -C "$M" rev-parse HEAD)
rm -f "$s"; flock "$M/.worktrees/.sync.lock" sh -c "until [ -e '$D/release' ]; do sleep 0.02; done" & lock_held "$M/.worktrees/.sync.lock"
OUT=$(syncmain "$D" follow); check "follow while a render draws returns at once" 0 $?
sleep 0.5; [ "$(git -C "$M" rev-parse HEAD)" = "$b" ] && yes_ || no_ "the checkout moved under a render"
: > "$D/release"; follows "$M" && yes_ || no_ "the checkout did not move once the render ended"
# work in a tracked file, then a git command's index lock: the checkout stands, the status says why, and the next sync tells it
promoted "$c" three; b=$(git -C "$M" rev-parse HEAD)
echo mine > "$M/f"; OUT=$(syncmain "$D" follow)
ended "$M" '^HELD .*tracked files are changed' && [ "$(git -C "$M" rev-parse HEAD)" = "$b" ] && [ "$(cat "$M/f")" = mine ] && yes_ || no_ "work in the checkout was not left alone: $(cat "$s")"
git -C "$M" checkout -q -- f; : > "$M/.git/index.lock"
OUT=$(syncmain "$D" sync-in); check "a sync-in with the checkout held" 0 $?
expect_out "did not follow develop"
ended "$M" '^HELD .*index.lock' && yes_ || no_ "a git command at work was not waited out: $(cat "$s")"
rm -f "$M/.git/index.lock"
# an untracked file where develop adds one: git refuses, nothing lost
( cd "$c" && echo theirs > fresh && git add fresh && git commit -qm fresh && git update-ref refs/heads/develop HEAD ); echo mine > "$M/fresh"
OUT=$(syncmain "$D" follow); ended "$M" '^HELD .*git refused' && [ "$(cat "$M/fresh")" = mine ] && yes_ || no_ "an untracked file was not kept: $(cat "$s")"
rm -f "$M/fresh"; OUT=$(syncmain "$D" follow); follows "$M" && yes_ || no_ "the checkout did not follow once clear: $(cat "$s")"
# validation lands on main: the checkout stays at develop, the local main follows GitHub's
( cd "$D/seed" && echo landed > g && git add -A && git commit -qm landed && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" mirror); check "mirror after a landing on main" 0 $?
for _ in $(seq 1 300); do [ "$(git -C "$M" rev-parse refs/heads/main)" = "$(git -C "$D/github.git" rev-parse main)" ] && break; sleep 0.05; done
follows "$M" && [ "$(git -C "$M" rev-parse refs/heads/main)" = "$(git -C "$D/github.git" rev-parse main)" ] && yes_ || no_ "a landing did not leave the checkout at develop with main followed"
# a commit made in it by hand stands
( cd "$M" && echo stray > s && git add s && git commit -qm stray ); b=$(git -C "$M" rev-parse HEAD); promoted "$c" four
OUT=$(syncmain "$D" follow); ended "$M" '^HELD .*neither develop nor GitHub main' && [ "$(git -C "$M" rev-parse HEAD)" = "$b" ] && yes_ || no_ "a hand commit was moved off: $(cat "$s")"
OUT=$(syncmain "$D" mirror); check "mirror over a hand commit" 1 $?
expect_out "which neither develop nor GitHub main holds"
git -C "$M" checkout -q --detach refs/heads/develop
# develop gone, the checkout detached on what GitHub main holds: it takes its branch main again
git -C "$M" checkout -q --detach refs/heads/main; git -C "$M" update-ref -d refs/heads/develop
OUT=$(syncmain "$D" mirror); check "mirror, develop gone" 0 $?
[ "$(git -C "$M" symbolic-ref HEAD)" = refs/heads/main ] && [ "$(git -C "$M" rev-parse HEAD)" = "$(git -C "$D/github.git" rev-parse main)" ] && yes_ || no_ "the checkout did not go back to main: $OUT"
}

case_46() {  # 494 T45: not yet measured
# Asserts SYNC_IN_LOCK_BOUNDED.hook_fetch_bounded.
echo "46. a hook's sync-in in the staged coordinator's tree asks GitHub nothing, so a remote that hangs holds no prompt (494 T45)"
# red before T45: step fetch asked origin with no bound (2026-12-18T23:41:46Z, 59.2 s; 2026-12-19T00:52:34Z, never ended), past the
# prompt hook's 60 s. No clock here: the stub marks that it was asked
D=$(topology hang-staged)
local M c dv pushed f; M="$D/main"; c="$M/.worktrees/c"
staged_c "$D"; hangs "$D" 5
# develop is ahead, and a push from this machine moved origin/main past the mirror: both are taken from the refs at hand
( cd "$c" && echo promoted > dv && git add dv && git commit -qm promoted && git update-ref refs/heads/develop HEAD && git checkout -q --detach HEAD~1 )
dv=$(git -C "$M" rev-parse refs/heads/develop)
pushed=$(git -C "$M" commit-tree -p refs/remotes/origin/main -m pushed "refs/remotes/origin/main^{tree}")
git -C "$M" update-ref refs/remotes/origin/main "$pushed"
OUT=$(hung "$D" "$c" sync-in --hook); check "staged: the edit hook's sync-in, the remote hanging" 0 $?
git -C "$c" merge-base --is-ancestor "$dv" HEAD && yes_ || no_ "the tree did not take develop's tip: $OUT"
follows "$M" || no_ "the mirror did not follow develop: $OUT"
[ "$(git -C "$M" rev-parse refs/heads/main)" = "$pushed" ] && yes_ || no_ "the local main did not follow the origin/main a push here moved: $OUT"
expect_out "clone synced with develop"
[ ! -e "$D/asked" ] && yes_ || no_ "a hook's sync-in in the staged coordinator's tree asked GitHub: $(wc -l < "$D/asked") time(s)"
# a commit made in the mirror by hand is still refused, from the refs at hand
( cd "$M" && echo stray > s && git add -A && git commit -qm stray )
OUT=$(hung "$D" "$c" sync-in --hook); check "staged: a hand commit in the mirror is refused" 1 $?
expect_out "which neither develop nor GitHub main holds"
}

case_47() {  # 494 T45: not yet measured
# Asserts SYNC_IN_LOCK_BOUNDED.hook_fetch_bounded.
echo "47. a tree that takes main: its edit hook cuts a fetch that hangs and goes on, a hand run waits (494 T45)"
D=$(topology hang-main)
local M c have; M="$D/main"; c="$M/.worktrees/c"
hangs "$D" 20
have=$(git -C "$M" commit-tree -p refs/remotes/origin/main -m have "refs/remotes/origin/main^{tree}")
git -C "$M" update-ref refs/remotes/origin/main "$have"
OUT=$(SYNC_FETCH_SECS=3 hung "$D" "$c" sync-in --hook); check "the edit hook's sync-in, the remote hanging" 0 $?
[ "$(wc -l < "$D/asked" 2>/dev/null)" = 1 ] && yes_ || no_ "GitHub was asked $(wc -l < "$D/asked" 2>/dev/null) time(s), not once"
[ ! -e "$D/ended" ] && yes_ || no_ "the fetch was waited for to its end, not cut at SYNC_FETCH_SECS"
[ "$(grep -c '^sync-with-main: NOTE - GitHub main was not fetched (no answer in 3 s' <<<"$OUT")" = 1 ] && yes_ || no_ "the cut fetch was not said in one line: $OUT"
git -C "$c" merge-base --is-ancestor "$have" HEAD && yes_ || no_ "the tree did not take the origin/main it had: $OUT"
[ "$(git -C "$M" rev-parse HEAD)" = "$have" ] && yes_ || no_ "the mirror did not take the origin/main it had: $OUT"
# by hand the fetch has its full wait, and its failure stops the run
rm -f "$D/asked" "$D/ended"; hangs "$D" 4
OUT=$(SYNC_FETCH_SECS=1 hung "$D" "$c" sync-in); check "a hand sync-in, the remote failing after 4 s" 1 $?
[ -e "$D/ended" ] && yes_ || no_ "a hand run's fetch was cut"
expect_out "cannot fetch GitHub main"
}

case_48() {  # 494 T45: not yet measured
# Asserts SYNC_IN_LOCK_BOUNDED.push_refreshes_checkout.
echo "48. a push to GitHub from elsewhere, is met by the landing's own fetch (494 T45)"
D=$(topology elsewhere)
local M c l gh; M="$D/main"; c="$M/.worktrees/c"; l="$M/.worktrees/lane"
staged_c "$D"
( cd "$D/seed" && echo elsewhere > g && git add -A && git commit -qm elsewhere && git push -q "$D/github.git" HEAD:main )
gh=$(git -C "$D/github.git" rev-parse main)
[ "$(git -C "$M" rev-parse refs/remotes/origin/main)" != "$gh" ] && yes_ || no_ "the fixture's origin/main already holds the push"
git -C "$M" worktree add -q --detach "$l" origin/main
( cd "$l" && echo landed > note.md && git add -A && git commit -qm "landed" )
OUT=$(cd "$l" && CI_ROUTE=DIRECT CI_MERGE=false CLONE_MAIN="$M" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" done 2>&1); check "the landing's push over it" 0 $?
git -C "$D/github.git" merge-base --is-ancestor "$gh" main && git -C "$D/github.git" cat-file -e main:note.md && yes_ || no_ "GitHub main does not hold both pushes: $OUT"
for _ in $(seq 1 300); do [ "$(git -C "$M" rev-parse refs/heads/main)" = "$(git -C "$D/github.git" rev-parse main)" ] && break; sleep 0.05; done
follows "$M" && [ "$(git -C "$M" rev-parse refs/heads/main)" = "$(git -C "$D/github.git" rev-parse main)" ] && yes_ || no_ "the landing did not leave the mirror at develop with main followed"
}

case_51() {  # S2861: not yet measured
# Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
# Catches a line of sync-with-main.sh or take-tip.sh that starts a script of the tree's own, or asks our GitHub for another project's main
echo "51. a project that holds none of our scripts: the running build's sync-in, take and push serve it (S2861)"
D=$(topology no-scripts)
local M c K t=specs/open/features/461-x/tasks.md gh; M="$D/main"; c="$M/.worktrees/c"; K="$D/good.1"
mkdir "$K"; cp -r "$HERE/../../scripts" "$K/"; echo "$HERE" > "$K/main-checkout"
ln -s "$(KARO_GATE_PRINT_FRESH=1 "$HERE/../../scripts/gates/karo-gate.sh" layout common)" "$K/karo-gate"
kept() { ( cd "$c" && env -u KARO_PROJECT_TREE CI_ROUTE=DIRECT CI_MERGE=false GITHUB_TOKEN=unused "$K/scripts/sync-with-main.sh" "$@" 2>&1 ); }
( cd "$D/seed" && git rm -rqf scripts rust && mkdir -p "${t%/*}" && printf -- '- [ ] T1 one\n- [ ] T2 two\n' > "$t" && printf '# plan\n' > "${t%/*}/plan.md" \
  && printf 'owed = "true"\ndeferred = "true"\n' > .settings/project/reviews.toml \
  && printf 'record = "true"\n' > .settings/project/commands.toml && git add -A && git commit -qm "no scripts" && git push -q "$D/github.git" HEAD:main )
git -C "$M" fetch -q origin && git -C "$M" merge -q --ff-only origin/main && git -C "$c" checkout -q --detach origin/main
[ ! -e "$c/scripts" ] && [ ! -e "$M/scripts" ] && yes_ || no_ "the fixture still holds scripts"
# its origin is the owner's, over SSH; what is asked of GitHub by address is that repository, over HTTPS
git -C "$M" remote set-url origin git@github.com:me/shop.git
git -C "$M" config --add "url.$D/github.git.insteadOf" https://github.com/me/shop
git -C "$M" config --add "url.$D/github.git.insteadOf" git@github.com:me/shop.git
( cd "$D/seed" && printf -- '- [ ] T2 two\n' > "$t" && git add -A && git commit -qm tick && git push -q "$D/github.git" HEAD:main )
printf -- '- [ ] T1 one\n- [ ] T2 two\n- [ ] T3 filed\n' > "$c/$t"
OUT=$(kept sync-in); check "sync-in over an uncommitted tasks.md" 0 $?
gh=$(git -C "$D/github.git" rev-parse main)
expect_out "a pull would stop on the clone's uncommitted $t"
grep -q 'No such file' <<<"$OUT" && no_ "a script was looked for in the tree: $OUT" || yes_
git -C "$c" merge-base --is-ancestor "$gh" HEAD && [ "$(git -C "$M" rev-parse HEAD)" = "$gh" ] && yes_ || no_ "the tree or the mirror did not take its own GitHub main: $OUT"
[ "$(cat "$c/$t")" = "$(printf -- '- [ ] T2 two\n- [ ] T3 filed')" ] && yes_ || no_ "the tick and the filing not both kept, by the driver: $(cat "$c/$t")"
git -C "$c" checkout -q -- . && ( cd "$c" && echo docs > note.md && git add note.md && git commit -qm docs )
OUT=$(kept push); check "push" 0 $?
grep -q 'No such file' <<<"$OUT" && no_ "a script was looked for in the tree: $OUT" || yes_
[ "$(git -C "$D/github.git" rev-parse main)" = "$(git -C "$c" rev-parse HEAD)" ] && yes_ || no_ "GitHub main did not receive the push: $OUT"
}
