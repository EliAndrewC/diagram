#!/usr/bin/env bash
# test-karo-gate.1.sh - the first shard of karo-gate.sh's suite (feature 451 T21 split it by its case groups, plan D17): the stamp, the
# wrapper's no-build seam, the run's fresh binary, and the building-map and hamlet launchers; .2 is the browser and the archive, .3 the embedder.
# Tests for karo-gate stamp (rust/gate/crates/tree/src/stamp.rs) - the push-time "a green gate saw exactly this code" guard.
# Run: tests/hooks/test-karo-gate.<k>.sh, k 1 to 3   (exit 0 = all green). Runs under `make hooks-test`, a job a shard.
#
# THE CASE THAT MOTIVATED THIS FILE (2026-08-25): a session ran `make hooks-test` (RED), then
# `git commit; sync-with-main.sh done` chained with ';', and the push LANDED - the only code that
# had changed was under scripts/, which the stamp did not cover. A guard-script change must now
# carry a green `make hooks-test` stamp exactly as engine Python must carry a green `make done`.
set -uo pipefail
# the suite's own builds start incremental: a session that exported CARGO_INCREMENTAL=0 (the work-around before 451 T142)
# would otherwise hand it to every stub, and the stale-unit case's "one retry, incremental" read the session's value
unset CARGO_INCREMENTAL
# and an area's verb is its program's (499 T38): `make hooks-test` exports KARO_GATE_FRESH_ALL, which hands every verb to the run's fresh
# karo-gate, so the neighbor case's `plan` named karo-gate under hooks-test and karo-gate-rest alone (snapshot check-3475, repair r680)
unset KARO_GATE_FRESH_ALL KARO_GATE_STALE_OK
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
STAMP="$HERE/../../scripts/gates/karo-gate.sh"  # the Rust gate (a .py file's id its blob id since 449 T247 deleted codeid.py)
TMP=$(mktemp -d); trap 'rm -rf "$TMP"' EXIT
FAILED=0
check() { # label expected-rc actual-rc
  if [ "$2" = "$3" ]; then printf 'ok    %s (rc=%s)\n' "$1" "$3"; else printf 'FAIL  %s (expected rc=%s, got rc=%s)\n      out: %s\n' "$1" "$2" "$3" "${OUT:-}"; FAILED=1; fi
}

"$STAMP" stamp --selftest; check "selftest: the hash still bites" 0 $?

# ---- fixture: a repo with a remote main, a clone, and one commit per area -----------------------
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
MAIN=$TMP/main; git init -q -b main "$MAIN"
mkdir -p "$MAIN/scripts/hooks/lib" "$MAIN"
echo 'echo guard' > "$MAIN/scripts/hooks/x-hooks.sh"; echo 'x = 1' > "$MAIN/m.py"; mkdir -p "$MAIN/rust/x"; echo 'pub const X: u32 = 1;' > "$MAIN/rust/x/e.rs"; echo doc > "$MAIN/README.md"
# this project's names, which the gate reads from the repository it works in (F532.T10)
mkdir -p "$MAIN/.settings"; cp -R "$HERE/../../.settings/project" "$MAIN/.settings/"
git -C "$MAIN" add -A; git -C "$MAIN" commit -qm base
W=$TMP/clone; git clone -q "$MAIN" "$W"

# a docs-only change needs no stamp
echo more >> "$W/README.md"; git -C "$W" commit -qam docs
OUT=$(cd "$W" && "$STAMP" stamp --check origin/main 2>&1); check "docs-only change: no stamp needed" 0 $?

# a tests-only change needs no stamp either (feature 132 FR-024, the GM's ruling): tests/ is outside the karo area
mkdir -p "$W/tests"; echo 'def test_x(): pass' > "$W/tests/test_x.py"; git -C "$W" add -A; git -C "$W" commit -qm tests
OUT=$(cd "$W" && "$STAMP" stamp --check origin/main 2>&1); check "tests-only change: no stamp needed (FR-024)" 0 $?
mkdir -p "$W/map-data/ci"; echo 'x = 1' > "$W/map-data/ci/decision.py"; git -C "$W" add -A; git -C "$W" commit -qm ci
# GUARD_EDIT_OK: feature 178 FR-001 INVERTS this case, and only this half of the GM's FR-025 ruling.
# FR-025 (GM 2026-08-25) answered TWO questions at once - does a ci-only change owe a paid BUILD, and
# does it owe a local GATE - and said no to both. The paid half STANDS: `delta.is_engine` still
# excludes `ci/`, so a ci-only delta still routes DIRECT and still starts no build. The local half is
# superseded, because since 2026-09-02 the coverage floor MEASURES `map-data/ci/` (174's derived
# `source = ["karo"]`), and feature 177 found `make done` answering "already verified" on a delta that
# rewrote four ci modules. A surface that owes 100% coverage must be able to re-open the gate that
# enforces it. GM 2026-09-03: *"I think a short-circuit for 'measured but engine' is best."*
# 477 T697 left `.py` out of the karo area (0 tracked under karo/ since 444 T39 deleted the Python engine, its coverage floor
# with it), so a ci `.py` owes no stamp again: the module that case guarded is gone
OUT=$(cd "$W" && "$STAMP" stamp --check origin/main 2>&1); check "a ci .py change needs no stamp since 477 T697" 0 $?
# ...and then REMOVE it, restoring the fixture exactly as the cases below found it. Under FR-001 the
# ci file is karo-area content, so leaving it behind (as this case did while ci/ was excluded)
# hands every later case an unstamped karo change and they fail on that instead of on what they
# test. Stamping instead of reverting is NOT equivalent: it leaves a stamp, and the "refusal must name
# the karo area" case asserts the exact refusal, which changes from "no green gate recorded at all"
# to "ran against DIFFERENT code".
rm -f "$W/map-data/ci/decision.py"; git -C "$W" add -A; git -C "$W" commit -qm un-ci

# a guard-script change with NO hooks stamp is refused - THE motivating case
echo 'echo changed' > "$W/scripts/hooks/x-hooks.sh"; git -C "$W" commit -qam guard
OUT=$(cd "$W" && "$STAMP" stamp --check origin/main 2>&1); check "scripts/ change, no hooks stamp -> refused" 1 $?
case $OUT in *"hooks: no green gate"*"make hooks-test"*) : ;; *) echo "FAIL  refusal must name the hooks area and make hooks-test: $OUT"; FAILED=1 ;; esac

# a hooks stamp written against the code being pushed admits it...
( cd "$W" && "$STAMP" stamp --write hooks )
OUT=$(cd "$W" && "$STAMP" stamp --check origin/main 2>&1); check "scripts/ change, matching hooks stamp -> allowed" 0 $?
# ...and a stale one (the guard edited again after the green run) does not
echo 'echo edited again' > "$W/scripts/hooks/x-hooks.sh"; git -C "$W" commit -qam guard2
OUT=$(cd "$W" && "$STAMP" stamp --check origin/main 2>&1); check "scripts/ edited after the stamp -> refused" 1 $?
case $OUT in *"DIFFERENT code"*) : ;; *) echo "FAIL  stale-stamp refusal must say the code differs: $OUT"; FAILED=1 ;; esac

# the hooks stamp does not vouch for engine code, and vice versa (a Rust file: no `.py` is engine code since 477 T697)
( cd "$W" && "$STAMP" stamp --write hooks )
echo 'pub const X: u32 = 2;' > "$W/rust/x/e.rs"; git -C "$W" commit -qam engine
OUT=$(cd "$W" && "$STAMP" stamp --check origin/main 2>&1); check "engine Rust change, only a hooks stamp -> refused" 1 $?
case $OUT in *"karo: no green gate"*) : ;; *) echo "FAIL  refusal must name the karo area: $OUT"; FAILED=1 ;; esac
( cd "$W" && "$STAMP" stamp --write karo )
OUT=$(cd "$W" && "$STAMP" stamp --check origin/main 2>&1); check "both areas stamped -> allowed" 0 $?

# THE PAGE AREA (feature 188): an asset edit owes `make page-check`, and nothing else - not the full gate.
mkdir -p "$W/map-data/interactive/assets"
echo 'a.q { color: red; }' > "$W/map-data/interactive/assets/page.css"; git -C "$W" add -A; git -C "$W" commit -qm css
OUT=$(cd "$W" && "$STAMP" stamp --check origin/main 2>&1); check "asset edit, no page stamp -> refused" 1 $?
case $OUT in *"page: no green gate"*"make page-check"*) : ;; *) echo "FAIL  refusal must name the page area and make page-check: $OUT"; FAILED=1 ;; esac
case $OUT in *"karo:"*) echo "FAIL  an asset edit must NOT demand a karo (full gate) stamp: $OUT"; FAILED=1 ;; *) : ;; esac
# the short-circuit exit of make done writes `karo` and not `page` - so re-stamping karo does not admit the asset
( cd "$W" && "$STAMP" stamp --write karo )
OUT=$(cd "$W" && "$STAMP" stamp --check origin/main 2>&1); check "asset edit + a karo stamp (the short-circuit's) -> still refused" 1 $?
( cd "$W" && "$STAMP" stamp --write page )
OUT=$(cd "$W" && "$STAMP" stamp --check origin/main 2>&1); check "asset edit, matching page stamp -> allowed" 0 $?
echo 'a.q { color: blue; }' > "$W/map-data/interactive/assets/page.css"; git -C "$W" commit -qam css2
OUT=$(cd "$W" && "$STAMP" stamp --check origin/main 2>&1); check "asset edited after the page stamp -> refused" 1 $?
case $OUT in *"page: the last green gate ran against DIFFERENT code"*) : ;; *) echo "FAIL  stale page stamp must say the code differs: $OUT"; FAILED=1 ;; esac
( cd "$W" && "$STAMP" stamp --write page )

# a comment added AFTER the green run is not "different code" (GM 2026-08-26): the stamp hashes a .rs file's comment-free
# tokens, so only a token that runs re-opens the gate; a .py file's docstring-stripped AST left with codeid.py (449 T247)
mkdir -p "$W/rust/x"; printf 'fn f() -> i32 {\n    2\n}\n' > "$W/rust/x/m.rs"; git -C "$W" add -A; git -C "$W" commit -qm rs
( cd "$W" && "$STAMP" stamp --write karo )
printf '// see research/contents.json#water\nfn f() -> i32 {\n    2 // unchanged\n}\n' > "$W/rust/x/m.rs"; git -C "$W" commit -qam why
OUT=$(cd "$W" && "$STAMP" stamp --check origin/main 2>&1); check "a .rs comment edit after the stamp -> still allowed" 0 $?
printf '"""why this is 2"""\nx = 2\n' > "$W/m.py"; git -C "$W" commit -qam why-py
OUT=$(cd "$W" && "$STAMP" stamp --check origin/main 2>&1); check "a .py edit after the stamp -> allowed since 477 T697" 0 $?
echo 'pub const X: u32 = 3;' > "$W/rust/x/e.rs"; git -C "$W" commit -qam engine3
OUT=$(cd "$W" && "$STAMP" stamp --check origin/main 2>&1); check "code edit after the stamp -> refused" 1 $?
( cd "$W" && "$STAMP" stamp --write karo )

# --fresh: the stamp matches the current guard scripts -> 0 (make done skips hooks-test); an edit -> 1
( cd "$W" && "$STAMP" stamp --write hooks )
( cd "$W" && "$STAMP" stamp --fresh hooks ); check "--fresh hooks right after the stamp -> 0" 0 $?
echo 'echo edited once more' > "$W/scripts/hooks/x-hooks.sh"
( cd "$W" && "$STAMP" stamp --fresh hooks ); check "--fresh hooks after a guard edit -> 1" 1 $?
echo 'pub const X: u32 = 4;' > "$W/rust/x/e.rs"
( cd "$W" && "$STAMP" stamp --fresh karo ); check "--fresh karo after an engine edit -> 1" 1 $?
git -C "$W" commit -qam guard3

# a .py under scripts/ is a hooks-area file too, at any depth (as codeid.py was, until 449 T247); its label writes no glob of scripts/,
# which karo-guard deps reads in a suite's code as the suite globbing the tree, keying it to every shell file (464 T74)
( cd "$W" && "$STAMP" stamp --write hooks; "$STAMP" stamp --write karo; "$STAMP" stamp --write page ); OUT=$(cd "$W" && "$STAMP" stamp --check origin/main 2>&1); check "every area stamped, before a new .py -> allowed" 0 $?
mkdir -p "$W/scripts/hooks/lib"; echo 'y = 1' > "$W/scripts/hooks/lib/helper.py"; git -C "$W" add -A; git -C "$W" commit -qm helper
OUT=$(cd "$W" && "$STAMP" stamp --check origin/main 2>&1); check "a new .py under scripts/, stamp predates it -> refused" 1 $?

# A GIT WORKTREE: `.git` is a FILE there, not a directory (feature 161, 2026-08-30). This is not a
# curiosity - docs/process/feature-work/part-2.md MANDATES a detached worktree for the regression baseline,
# so `make done` in the tree the procedure tells you to create used to crash write_stamp with
# `NotADirectoryError: .../.git/gate-green-hooks`, once per area. The gate ran and passed; only the
# recording failed, noisily but non-fatally, which is the shape that gets scrolled past.
# The tree stands as the develop branch layout puts it (476 T55): under the checkout's `.worktrees/`, named the coordinator's by the registry.
WT="$W/.worktrees/coordinator"
rm -rf "$WT"; printf '.worktrees/\n' >> "$W/.git/info/exclude"
git -C "$W" worktree add --detach -q "$WT" HEAD
printf '{"trees": [{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": ""}]}\n' "$WT" > "$W/.git/builder-pool.json"
[ -f "$WT/.git" ] || { echo "FAIL  a worktree's .git should be a FILE - the fixture no longer reproduces the trap"; FAILED=1; }
COMMON=$(git -C "$WT" rev-parse --git-common-dir)
case $COMMON in /*) : ;; *) COMMON="$WT/$COMMON" ;; esac
# DELETE any stamp an earlier case left behind, or the "it landed" assertion below passes on the
# unfixed script by finding someone else's file - a check that cannot fail is not a check.
rm -f "$COMMON/gate-green-hooks"
( cd "$WT" && "$STAMP" stamp --write hooks ); check "--write inside a worktree (.git is a FILE) -> 0, no crash" 0 $?
[ -f "$COMMON/gate-green-hooks" ]; check "the worktree's stamp lands in the shared git dir" 0 $?
( cd "$WT" && "$STAMP" stamp --fresh hooks ); check "--fresh inside a worktree reads the stamp it just wrote" 0 $?
git -C "$W" worktree remove --force "$WT"

# ---- the wrapper's no-build seam (feature 449 T143): `guard_log` runs `log guard` from a hook, which must never wait on a build -----------
printf '#!/usr/bin/env bash\necho build >> "%s/cargo.calls"; exit 101\n' "$TMP" > "$TMP/cargo"; chmod +x "$TMP/cargo"
OUT=$(KARO_GATE_TARGET="$TMP/no-target" KARO_GATE_CARGO="$TMP/cargo" KARO_GATE_STALE_OK=1 KARO_GATE_NO_BUILD=1 "$STAMP" --version 2>&1)
check "no binary, KARO_GATE_NO_BUILD -> refused" 1 $?
[ ! -e "$TMP/cargo.calls" ]; check "no binary, KARO_GATE_NO_BUILD -> no build tried" 0 $?
case $OUT in *"KARO_GATE_NO_BUILD builds none"*) : ;; *) echo "FAIL  the no-build refusal says why: $OUT"; FAILED=1 ;; esac

# ---- a seam's call is never handed the shared build (461 T221): `make hooks-test` exports KARO_GATE_FRESH naming the account's shared
# build (`~/.cache/l7r-tools/good.<sha>/karo-gate`, 461 T215) where the tree's sources match it, and the launcher ran it for a fixture's
# call with the target or cargo seam - 37 of this shard's checks red under hooks-test, green when run alone. Asked here with a real
# shared build where the account has one, so the shard is red without hooks-test's environment too; an opted-in fixture
# (`KARO_TOOLS_DIR`, a scratch tools dir) is still handed its own.
realhome=$(getent passwd "$(id -u)" | cut -d: -f6)
shared=$(ls -1d "$realhome"/.cache/l7r-tools/good.*/karo-gate 2>/dev/null | head -1)
if [ -n "$shared" ] && [ -x "$shared" ]; then
  OUT=$(KARO_GATE_FRESH="$shared" KARO_GATE_TARGET="$TMP/no-target" KARO_GATE_CARGO="$TMP/cargo" KARO_GATE_NO_BUILD=1 "$STAMP" --version 2>&1)
  check "a seam's call with the shared build exported: not handed it (its own, unbuilt, refused)" 1 $?
else echo "skip  a seam's call with the shared build exported: this account has no shared build"; fi
ST="$TMP/scratch-tools"; mkdir -p "$ST/good.abc"; printf '#!/usr/bin/env bash\necho "scratch tools $*"\n' > "$ST/good.abc/karo-gate"; chmod +x "$ST/good.abc/karo-gate"
# (asked of a copy of the launcher in a tree of no repository: from a real tree the call found no build of develop's tip in this scratch
# dir and started its refresh, detached, whose checkout wrote on in `src` while the suite's trap removed it: every case passed and the
# suite was red as a LEAK, S1846. The false cargo stands should one start again: two whole builds of the tools once went on in /tmp after
# the suite had ended and held two of the four common compiler tokens for 22 min, 2026-12-23)
SEAMTREE="$TMP/seam-tree"; mkdir -p "$SEAMTREE/scripts/gates" "$SEAMTREE/scripts/hooks"
cp "$STAMP" "$SEAMTREE/scripts/gates/karo-gate.sh"; cp -r "$HERE/../../scripts/hooks/lib" "$SEAMTREE/scripts/hooks/lib"
OUT=$(KARO_TOOLS_CARGO=/bin/false KARO_TOOLS_DIR="$ST" KARO_GATE_FRESH="$ST/good.abc/karo-gate" KARO_GATE_TARGET="$TMP/no-target" KARO_GATE_CARGO="$TMP/cargo" KARO_GATE_NO_BUILD=1 "$SEAMTREE/scripts/gates/karo-gate.sh" --version 2>&1)
[ "$OUT" = "scratch tools --version" ]; check "a seam's call opted in (KARO_TOOLS_DIR): handed its scratch tools' build ($OUT)" 0 $?
# a call that starts a refresh writes `on` and `tmp` there first, so this needs no wait
OUT=$(ls -A "$ST"); [ "$OUT" = good.abc ]; check "a seam's call opted in: starts no refresh in its scratch tools" 0 $?

# ---- the run's fresh binary (feature 449 T205): `make hooks-test` names the fresh binary once (KARO_GATE_PRINT_FRESH=1) and exports it as
# KARO_GATE_FRESH; a call whose binary is that one skips the walk of its sources - no build though they are newer - and writes their roots
# to the read recorder's log as `c-tree` lines; any other binary walks and builds as before ------------------------------------------------
FT="$TMP/fresh-target"; mkdir -p "$FT/tool"; printf '#!/usr/bin/env bash\necho "stub $*"\n' > "$FT/tool/karo-gate"; chmod +x "$FT/tool/karo-gate"
OUT=$(KARO_GATE_TARGET="$FT" KARO_GATE_CARGO="$TMP/cargo" KARO_GATE_PRINT_FRESH=1 "$STAMP" 2>&1); check "print-fresh: a fresh binary is named" 0 $?
[ "$OUT" = "$FT/tool/karo-gate" ]; check "print-fresh: ...by its path ($OUT)" 0 $?
touch -d '2000-01-01' "$FT/tool/karo-gate"; rm -f "$TMP/cargo.calls"
OUT=$(KARO_GATE_TARGET="$FT" KARO_GATE_CARGO="$TMP/cargo" KARO_GATE_FRESH="$FT/tool/karo-gate" KARO_TEST_DEP_LOG="$TMP/dep.log" KARO_TEST_DEP_FILE=s.sh "$STAMP" a b 2>&1)
check "fresh: the named binary runs" 0 $?
[ "$OUT" = "stub a b" ] && [ ! -e "$TMP/cargo.calls" ]; check "fresh: no walk, no build, though the sources are newer ($OUT)" 0 $?
TOPDIR=$(cd "$HERE/../.." && pwd)
# (what else its crates build on is there too: shard 13 holds the whole list)
[ -z "$(printf 's.sh\tc-tree\t%s\n' "$TOPDIR/rust/gate" "$TOPDIR/scripts/container/sccache.pin" "$TOPDIR/rust/guard" "$TOPDIR/rust/Cargo.toml" "$TOPDIR/rust/Cargo.lock" "$TOPDIR/.cargo/config.toml" | grep -vxFf "$TMP/dep.log")" ]
check "fresh: the sources' roots in the recorder's log" 0 $?
OUT=$(KARO_GATE_TARGET="$FT" KARO_GATE_CARGO="$TMP/cargo" KARO_GATE_FRESH="$TMP/elsewhere/karo-gate" "$STAMP" a b 2>&1); check "another binary: walked, and the stale one built (the fake cargo fails)" 1 $?
[ -s "$TMP/cargo.calls" ]; check "another binary: the build was tried" 0 $?
OUT=$(KARO_GATE_TARGET="$FT" KARO_GATE_CARGO="$TMP/cargo" KARO_GATE_PRINT_FRESH=1 "$STAMP" 2>&1); check "print-fresh: a stale binary whose build failed is not named" 1 $?

# ---- a neighbor's uncompiling file (feature 451 T41): builders share a clone, so one builder's guard or gate-crate edit that does not
# compile fails every other builder's gate command (measured 2026-11-20, a scratch clone). The refusal names the file from the tree's root
# and what to do when it is not yours, and nothing runs on the binary built before it: a verdict must come from the code it judges --------
NT="$TMP/neighbor-target"; mkdir -p "$NT/tool"; printf '#!/usr/bin/env bash\necho "stub $*"\n' > "$NT/tool/karo-gate"; chmod +x "$NT/tool/karo-gate"
touch -d '2000-01-01' "$NT/tool/karo-gate"; OLD=$(stat -c %Y "$NT/tool/karo-gate")
cat > "$TMP/cargo-broken" <<'EOF'
#!/usr/bin/env bash
# cargo's own form: a path relative to the workspace (rust/), twice for one file, and once absolute
printf 'error: this file contains an unclosed delimiter\n  --> guard/src/shared.rs:36:18\n   |\n' >&2
printf 'error[E0308]: mismatched types\n  --> guard/src/shared.rs:40:2\n' >&2
printf 'error[E0425]: cannot find value\n  --> /abs/rust/gate/crates/owed/src/lib.rs:19:18\n' >&2
printf 'error: could not compile `karo_guard` (lib) due to 2 previous errors\n' >&2
exit 101
EOF
chmod +x "$TMP/cargo-broken"
# the run's fresh build is no seam call's (501 T01): where hooks-test's tree matched a kept shared build it exports that one,
# `<tools>/good.<sha>/karo-gate`, which hands `plan` to karo-gate whole (snapshot check-3479 named karo-gate, not karo-gate-rest)
OUT=$(env -u KARO_GATE_FRESH KARO_GATE_TARGET="$NT" KARO_GATE_CARGO="$TMP/cargo-broken" "$STAMP" plan decide 451 T41 2>&1); check "a neighbor's uncompiling file: refused" 1 $?
case $OUT in *"stub "*) echo "FAIL  the binary built before the edit ran: $OUT"; FAILED=1 ;; esac
case $OUT in *"--> guard/src/shared.rs:36:18"*) : ;; *) echo "FAIL  cargo's own report still shown: $OUT"; FAILED=1 ;; esac
case $OUT in *"karo-gate: rust/guard/src/shared.rs, /abs/rust/gate/crates/owed/src/lib.rs do not compile, so karo-gate-rest is not built and no command runs on the one built before them"*) : ;;
  *) echo "FAIL  the refusal names each file once, from the tree's root: $OUT"; FAILED=1 ;; esac
case $OUT in *"karo-gate: yours? fix what cargo names above. Not yours? another builder in this tree is mid-edit: leave it alone and re-run once it compiles"*) : ;;
  *) echo "FAIL  the refusal says what to do with a neighbor's file: $OUT"; FAILED=1 ;; esac
[ "$(stat -c %Y "$NT/tool/karo-gate")" = "$OLD" ]; check "a neighbor's uncompiling file: the old binary is not stamped fresh" 0 $?
OUT=$(KARO_GATE_TARGET="$NT" KARO_GATE_CARGO="$TMP/cargo-broken" KARO_GATE_PRINT_FRESH=1 "$STAMP" 2>&1); check "a neighbor's uncompiling file: print-fresh names no binary" 1 $?
OUT=$(KARO_GATE_TARGET="$NT" KARO_GATE_CARGO="$TMP/cargo" "$STAMP" a b 2>&1); check "a failure with no file named: refused" 1 $?
case $OUT in *"karo-gate: the build failed - fix what cargo names above"*) : ;; *) echo "FAIL  a build that names no file keeps its line: $OUT"; FAILED=1 ;; esac
rm -f "$TMP/broken.calls"
printf '#!/usr/bin/env bash\necho "inc=${CARGO_INCREMENTAL:-}" >> "%s/broken.calls"\nexec "%s/cargo-broken" "$@"\n' "$TMP" "$TMP" > "$TMP/cargo-broken-count"; chmod +x "$TMP/cargo-broken-count"
OUT=$(KARO_GATE_TARGET="$NT" KARO_GATE_CARGO="$TMP/cargo-broken-count" "$STAMP" a b 2>&1); check "a compile error: refused" 1 $?
[ "$(wc -l < "$TMP/broken.calls")" = 1 ]; check "a compile error: built once, no stale-state retry" 0 $?

# ---- a stale incremental unit (feature 451 T142): rust-lld's `undefined hidden symbol` from one crate's reused codegen unit failed the tool's
# link at every incremental build (2026-11-22, karo_gate_task's unit ads6op1mfn3gc3gvm7k1udw55, an object dated 11-21 12:01 reused into the
# rebuilds of 23:53, 00:14 and 00:15). The launcher drops that crate's incremental session and fingerprint - the ones the linker names, no
# other - rebuilds once incrementally, and says so; a second failure is refused; a link error that names no unit retries non-incrementally.
ST="$TMP/stale-target"; mkdir -p "$ST/tool/incremental/karo_gate_task-0y4ovoj4hibk7/s-hoe0p69tod-0jsk9kw-4f39" \
  "$ST/tool/incremental/karo_gate_task-2g61if4ng5haz/s-hobf59uo49-1lkybly-03og" "$ST/tool/.fingerprint/karo_gate_task-faf2a19073b9305a" \
  "$ST/tool/.fingerprint/karo_gate_task-295557feace9901b" "$ST/tool/incremental/karo_shared-1abc/s-x-y"
touch "$ST/tool/incremental/karo_gate_task-0y4ovoj4hibk7/s-hoe0p69tod-0jsk9kw-4f39/ads6op1mfn3gc3gvm7k1udw55.o" \
  "$ST/tool/incremental/karo_gate_task-0y4ovoj4hibk7/s-hoe0p69tod-0jsk9kw.lock" \
  "$ST/tool/incremental/karo_gate_task-2g61if4ng5haz/s-hobf59uo49-1lkybly-03og/other.o" "$ST/tool/incremental/karo_shared-1abc/s-x-y/ads6op1mfn3gc3gvm7k1udw55.o"
cat > "$TMP/cargo-stale" <<'EOF'
#!/usr/bin/env bash
# the first call fails as rustc's stale unit does; every later call builds (or, with STALE_TWICE, fails the same way again)
n=$(( $(cat "$STALE_CALLS" 2>/dev/null | wc -l) + 1 )); echo "call=$n inc=${CARGO_INCREMENTAL:-} $*" >> "$STALE_CALLS"
if [ "$n" = 1 ] || [ -n "${STALE_TWICE:-}" ]; then
  printf 'error: linking with `cc` failed: exit status: 1\n  = note: "cc" "-m64" "<a thousand words of link line>"\n' >&2
  if [ -n "${STALE_NO_UNIT:-}" ]; then printf '  = note: rust-lld: error: undefined hidden symbol: anon.0482a95c.1.llvm.177\n' >&2; else
  printf '  = note: rust-lld: error: undefined hidden symbol: anon.0482a95c9a0d52167fa52cfa0685df68.1.llvm.17705557342783902695\n' >&2
  printf '          >>> referenced by ads6op1mfn3gc3gvm7k1udw55\n          >>>               karo_gate_task-faf2a19073b9305a.ads6op1mfn3gc3gvm7k1udw55.rcgu.o:(try_fold) in archive /x/libkaro_gate_task-faf2a19073b9305a.rlib\n' >&2
  printf '          >>> referenced by ads6op1mfn3gc3gvm7k1udw55\n          >>>               karo_gate_task-faf2a19073b9305a.ads6op1mfn3gc3gvm7k1udw55.rcgu.o:(try_fold) in archive /x/libkaro_gate_task-faf2a19073b9305a.rlib\n' >&2; fi
  printf 'error: could not compile `karo_gate` (bin "karo-gate") due to 1 previous error\n' >&2; exit 101
fi
printf '#!/usr/bin/env bash\necho "stub $*"\n' > "$CARGO_TARGET_DIR/tool/karo-gate"; chmod +x "$CARGO_TARGET_DIR/tool/karo-gate"
EOF
chmod +x "$TMP/cargo-stale"; export STALE_CALLS="$TMP/stale.calls"
OUT=$(KARO_GATE_TARGET="$ST" KARO_GATE_CARGO="$TMP/cargo-stale" "$STAMP" a b 2>&1); check "a stale unit: dropped, rebuilt, and the command runs" 0 $?
case $OUT in *"stub a b"*) : ;; *) echo "FAIL  the rebuilt binary ran: $OUT"; FAILED=1 ;; esac
[ "$(wc -l < "$STALE_CALLS")" = 2 ] && grep -q '^call=2 inc= ' "$STALE_CALLS"; check "a stale unit: one retry, incremental" 0 $?
[ ! -e "$ST/tool/incremental/karo_gate_task-0y4ovoj4hibk7" ] && [ ! -e "$ST/tool/.fingerprint/karo_gate_task-faf2a19073b9305a" ]
check "a stale unit: the session holding the unit and its crate's fingerprint dropped" 0 $?
[ -e "$ST/tool/incremental/karo_gate_task-2g61if4ng5haz/s-hobf59uo49-1lkybly-03og/other.o" ] && [ -d "$ST/tool/.fingerprint/karo_gate_task-295557feace9901b" ] \
  && [ -e "$ST/tool/incremental/karo_shared-1abc/s-x-y/ads6op1mfn3gc3gvm7k1udw55.o" ]
check "a stale unit: the crate's other sessions, its other fingerprints and another crate's unit of that name kept" 0 $?
case $OUT in *"karo-gate: the link failed on stale incremental state (rust-lld: undefined hidden symbol, referenced from karo_gate_task's unit ads6op1mfn3gc3gvm7k1udw55): dropped tool/incremental/karo_gate_task-0y4ovoj4hibk7 and tool/.fingerprint/karo_gate_task-faf2a19073b9305a, rebuilding once (feature 451 T142)"*) : ;;
  *) echo "FAIL  the retry says what it dropped: $OUT"; FAILED=1 ;; esac
case $OUT in *"thousand words"*) echo "FAIL  a retried link's command line is not dumped: $OUT"; FAILED=1 ;; esac
case $OUT in *"rebuilt and linked"*) : ;; *) echo "FAIL  the retry says it linked: $OUT"; FAILED=1 ;; esac
rm -f "$STALE_CALLS" "$ST/tool/karo-gate"; mkdir -p "$ST/tool/incremental/karo_gate_task-0y4ovoj4hibk7/s-a-b"; touch "$ST/tool/incremental/karo_gate_task-0y4ovoj4hibk7/s-a-b/ads6op1mfn3gc3gvm7k1udw55.o"
OUT=$(STALE_TWICE=1 KARO_GATE_TARGET="$ST" KARO_GATE_CARGO="$TMP/cargo-stale" "$STAMP" a b 2>&1); check "a stale unit that survives the retry: refused" 1 $?
[ "$(wc -l < "$STALE_CALLS")" = 2 ]; check "a stale unit that survives the retry: one retry, no loop" 0 $?
case $OUT in *"stub "*) echo "FAIL  nothing runs on a failed retry: $OUT"; FAILED=1 ;; esac
case $OUT in *"karo-gate: the rebuild after dropping the stale state failed too"*) : ;; *) echo "FAIL  the second failure says so: $OUT"; FAILED=1 ;; esac
rm -f "$STALE_CALLS"
OUT=$(STALE_NO_UNIT=1 KARO_GATE_TARGET="$ST" KARO_GATE_CARGO="$TMP/cargo-stale" "$STAMP" a b 2>&1); check "a link error naming no unit: rebuilt non-incrementally" 0 $?
grep -q '^call=2 inc=0 ' "$STALE_CALLS"; check "a link error naming no unit: the retry is CARGO_INCREMENTAL=0" 0 $?
case $OUT in *"names no unit to drop, rebuilding once with CARGO_INCREMENTAL=0"*) : ;; *) echo "FAIL  the non-incremental retry says so: $OUT"; FAILED=1 ;; esac
unset STALE_CALLS

# ---- the building-map engine through the launcher (feature 449 T168): `karo-gate.sh building-maps` runs `l7r-building-maps`, its own program.
# On a stand-in, so nothing is built for it: a case that built the engine built it with the map work off too (S1691) ----------------------
BT="$TMP/building-maps-target"; mkdir -p "$BT/tool"
printf '#!/usr/bin/env bash\necho "l7r-building-maps $*"\n' > "$BT/tool/l7r-building-maps"; chmod +x "$BT/tool/l7r-building-maps"; touch -d '2100-01-01' "$BT/tool/l7r-building-maps"
OUT=$(KARO_GATE_TARGET="$BT" KARO_GATE_CARGO="$TMP/cargo" "$STAMP" building-maps --version 2>&1); check "building-maps: the launcher runs its program" 0 $?
[ "$OUT" = "l7r-building-maps --version" ]; check "building-maps: ...l7r-building-maps, handed the words after it ($OUT)" 0 $?
# `make building-programs CHECK=1`'s form of it finds the real page current: the real engine, built where stale, so run only while the
# map work is on, as `make quick` runs it. The switch answers 1 and nothing where it is on; it answers no one outside make, where the
# case is left out rather than build an engine nobody asked for
# PROCESS: MAP_CHECKS_WAIT_ON_SWITCH.map_paths_skipped
ASKED=$(cd "$HERE/../.." && "$STAMP" switches map-skip "test-karo-gate.1.sh's building-maps building-programs --check" 2>&1)
case $?:$ASKED in
  0:*) echo "$ASKED" ;;
  1:) OUT=$(cd "$HERE/../.." && "$STAMP" building-maps building-programs --check); check "building-maps building-programs --check: the real page" 0 $?
    case $OUT in *"building-programs: map-data/buildings/programs/magistracies.md is current"*) : ;; *) echo "FAIL  the check's line: $OUT"; FAILED=1 ;; esac ;;
  *"was not run through make"*) echo "building-maps building-programs --check: not run, the map-work switch is asked under make alone (make hooks-test)" ;;
  *) echo "FAIL  the map-work switch did not answer: $ASKED"; FAILED=1 ;;
esac

# ---- the hamlet driver through the launcher (feature 449 T221): `karo-gate.sh hamlet` is the tool build of `rust/phases`' `hamlet`, the
# binary the generation cache identifies the hamlets' engine by; `rust hamlet ...` (the counting runs) stays `karo-rust`'s ------------------
HT="$TMP/hamlet-target"; mkdir -p "$HT/tool"
for b in hamlet karo-rust; do printf '#!/usr/bin/env bash\necho "%s $*"\n' "$b" > "$HT/tool/$b"; chmod +x "$HT/tool/$b"; touch -d '2100-01-01' "$HT/tool/$b"; done
OUT=$(KARO_GATE_TARGET="$HT" KARO_GATE_CARGO="$TMP/cargo" KARO_GATE_PRINT_FRESH=1 "$STAMP" hamlet 2>&1); check "hamlet: the launcher names its tool build" 0 $?
[ "$OUT" = "$HT/tool/hamlet" ]; check "hamlet: ...by its path ($OUT)" 0 $?
OUT=$(KARO_GATE_TARGET="$HT" KARO_GATE_CARGO="$TMP/cargo" "$STAMP" rust hamlet --crate x 2>&1)
[ "$OUT" = "karo-rust hamlet --crate x" ]; check "rust hamlet: the Rust checks' runner, not the hamlet arm ($OUT)" 0 $?
# the hamlet arm walks rust/phases and the workspace's files alone (462 T591): rust/phases names no path crate, so a guard edit left the
# hamlet binary stale and every live hamlet's legend not current, though `make map` served them cached - a copy of the launcher in a toy
# tree, its sources (and their directories) dated 2000 and its binary 2010, each case one file moved to 2020
HK="$TMP/hamlet-tree"; mkdir -p "$HK/scripts/gates" "$HK/rust/phases/src" "$HK/rust/guard/src" "$HK/rust/gate/src" "$HK/.cargo" "$HK/target/tool"
mkdir -p "$HK/scripts/hooks/lib" "$HK/.git"; cp "$HERE/../../scripts/hooks/lib/"{put-back,build-slot,build-slot-pool}.sh "$HK/scripts/hooks/lib/"
cp "$STAMP" "$HK/scripts/gates/karo-gate.sh"
touch "$HK"/rust/{phases,guard,gate}/src/lib.rs "$HK"/rust/Cargo.{toml,lock} "$HK/.cargo/config.toml"
find "$HK/rust" "$HK/.cargo" -exec touch -d '2000-01-01' {} +  # the directories too: the walk sees their times
for b in hamlet karo-gate; do printf '#!/usr/bin/env bash\n' > "$HK/target/tool/$b"; chmod +x "$HK/target/tool/$b"; touch -d '2010-01-01' "$HK/target/tool/$b"; done
# its old times are the case's own, no file put back: named as the gate names those it gives (`given-times`, put-back.sh)
hamlet_fresh() { (cd "$HK" && find rust .cargo -printf '%T@ %C@ %p\n' | sed -E 's/([.][0-9]{9})0 /\1 /g' > .git/given-times); KARO_GATE_TARGET="$HK/target" KARO_GATE_CARGO="$TMP/cargo" KARO_GATE_STALE_OK=1 KARO_GATE_PRINT_FRESH=1 "$HK/scripts/gates/karo-gate.sh" "$@" >/dev/null 2>&1; }
hamlet_fresh hamlet; check "hamlet walk: nothing newer, fresh" 0 $?
touch -d '2020-01-01' "$HK/rust/guard/src/lib.rs"
hamlet_fresh hamlet; check "hamlet walk: a guard edit leaves the hamlet driver fresh (it builds on no guard crate)" 0 $?
hamlet_fresh; check "hamlet walk: ...while karo-gate, which builds on the guard, is stale" 1 $?
touch -d '2000-01-01' "$HK/rust/guard/src/lib.rs"; touch -d '2020-01-01' "$HK/rust/gate/src/lib.rs"
hamlet_fresh hamlet; check "hamlet walk: a gate edit leaves the hamlet driver fresh" 0 $?
touch -d '2000-01-01' "$HK/rust/gate/src/lib.rs"; touch -d '2020-01-01' "$HK/rust/phases/src/lib.rs"
hamlet_fresh hamlet; check "hamlet walk: a rust/phases edit makes it stale" 1 $?
touch -d '2000-01-01' "$HK/rust/phases/src/lib.rs"; touch -d '2020-01-01' "$HK/rust/Cargo.lock"
hamlet_fresh hamlet; check "hamlet walk: a workspace lock edit makes it stale" 1 $?
# make seeds, cohort and hamlet run the driver through this arm (470 T46): HAMLET_RUN's own `cargo run --release` compiled rust/phases
# with no build slot and no Phase line, a second build of the engine beside the arm's tool one that `make map` already runs
OUT=$(make -s -n -C "$HERE/../.." seeds cohort hamlet SPEC=pool/x.spec.json 2>&1)
[ "$(grep -c 'karo-gate.sh" hamlet ' <<< "$OUT")" = 3 ] && ! grep -q 'cargo run\|run --release' <<< "$OUT"
check "hamlet: make seeds, cohort and hamlet run the launcher's slotted arm, never cargo run" 0 $?

# ---- the build an answer was judged by (feature 451 T197): a build writes its id beside the binary - the tree's HEAD and each uncommitted
# file it is built from at its blob - and every run hands it to the binary in KARO_GATE_BUILD, so a recorded answer can say what judged it --
BT="$TMP/build-target"; mkdir -p "$BT/tool"
cat > "$TMP/cargo-id" <<'EOF2'
#!/usr/bin/env bash
printf '#!/usr/bin/env bash\nprintf "%%s" "$KARO_GATE_BUILD"\n' > "$CARGO_TARGET_DIR/tool/karo-gate"; chmod +x "$CARGO_TARGET_DIR/tool/karo-gate"
EOF2
chmod +x "$TMP/cargo-id"
OUT=$(KARO_GATE_TARGET="$BT" KARO_GATE_CARGO="$TMP/cargo-id" "$STAMP" x 2>&1); check "build id: the build runs" 0 $?
REPO=$(cd "$HERE/../.." && pwd)
case $OUT in "{\"commit\": \"$(git -C "$REPO" rev-parse HEAD)\", \"dirty\": {"*"}}") : ;; *) echo "FAIL  the binary is handed the build's id: $OUT"; FAILED=1 ;; esac
[ "$OUT" = "$(cat "$BT/tool/karo-gate.build.json")" ]; check "build id: the one written beside the binary" 0 $?
ok=0
while IFS= read -r p; do
  want=deleted; [ -e "$REPO/$p" ] && want=$(git -C "$REPO" hash-object -- "$REPO/$p")
  case $OUT in *"\"$p\": \"$want\""*) : ;; *) ok=1; echo "FAIL  the uncommitted $p at its blob $want: $OUT" ;; esac
done < <(git -C "$REPO" status --porcelain=v1 -uall -- rust/gate rust/guard rust/Cargo.toml rust/Cargo.lock .cargo/config.toml | cut -c4- | sed 's/.* -> //')
check "build id: every uncommitted source at its blob" 0 $ok
# an id past the environment's cap (477 T580) is written as one entry, its count and digest, and the binary still runs
rm -f "$BT/tool/karo-gate"
OUT=$(KARO_GATE_BUILD_CAP=10 KARO_GATE_TARGET="$BT" KARO_GATE_CARGO="$TMP/cargo-id" "$STAMP" x 2>&1); check "build id: one past the cap runs" 0 $?
case $OUT in "{\"commit\": \"$(git -C "$REPO" rev-parse HEAD)\", \"dirty\": {\"("*" uncommitted files, too many to name)\": \""*"\"}}") : ;; *) echo "FAIL  an id past the cap is one entry: $OUT"; FAILED=1 ;; esac
rm -f "$BT/tool/karo-gate.build.json"; touch -d '2100-01-01' "$BT/tool/karo-gate"
OUT=$(KARO_GATE_TARGET="$BT" KARO_GATE_CARGO="$TMP/cargo-id" "$STAMP" x 2>&1); check "build id: a binary built before T197 runs" 0 $?
[ -z "$OUT" ]; check "build id: ...and is handed none ($OUT)" 0 $?

# ---- a build inside a cover run (feature 451 T247): a crate's coverage tests run with the cover's environment - its RUSTFLAGS, the
# RUSTC_WORKSPACE_WRAPPER that adds `-C instrument-coverage` to the workspace's crates (`rustc/cover.rs`' `workspace_only`), cargo-llvm-cov's
# own variables - and a test that calls this launcher after a gate source edit rebuilt the tool inside it: an instrumented karo-gate, whose
# every later call dropped a default_*.profraw in its working directory (21 hook-suite tests failed on their fixture clones, 2026-11-25).
# The build clears that environment, and a binary that comes out instrumented anyway is removed, never run.
CT="$TMP/cover-target"; mkdir -p "$CT/tool" "$TMP/cover-cwd"
cat > "$TMP/cargo-cover" <<'EOF3'
#!/usr/bin/env bash
# names each coverage variable it was given, and builds a stub that is instrumented (carries the section's name, drops a profile) if any was
seen=; for v in RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_BUILD_RUSTFLAGS RUSTDOCFLAGS RUSTC_WORKSPACE_WRAPPER RUSTC_WRAPPER LLVM_PROFILE_FILE \
  CARGO_LLVM_COV CARGO_LLVM_COV_SHOW_ENV CARGO_LLVM_COV_TARGET_DIR; do [ -n "${!v+x}" ] && seen="$seen $v"; done
echo "seen=$seen" >> "$COVER_CALLS"
if [ -n "$seen" ] || [ -n "${COVER_ALWAYS:-}" ]; then
  printf '#!/usr/bin/env bash\n# __llvm_prf_cnts\n: > default_1_0.profraw; echo "stub $*"\n' > "$CARGO_TARGET_DIR/tool/karo-gate"
else printf '#!/usr/bin/env bash\necho "stub $*"\n' > "$CARGO_TARGET_DIR/tool/karo-gate"; fi
chmod +x "$CARGO_TARGET_DIR/tool/karo-gate"
EOF3
chmod +x "$TMP/cargo-cover"; export COVER_CALLS="$TMP/cover.calls"
cover_env=(RUSTFLAGS="-C link-arg=-fuse-ld=lld" CARGO_ENCODED_RUSTFLAGS= RUSTC_WORKSPACE_WRAPPER="$TMP/instrument.sh" LLVM_PROFILE_FILE="$TMP/cover-%p.profraw"
  CARGO_LLVM_COV=1 CARGO_LLVM_COV_SHOW_ENV=1 CARGO_LLVM_COV_TARGET_DIR="$TMP/llvm-cov-target")
OUT=$(cd "$TMP/cover-cwd" && env "${cover_env[@]}" KARO_GATE_TARGET="$CT" KARO_GATE_CARGO="$TMP/cargo-cover" "$STAMP" a b 2>&1); check "a cover run's build: the command runs" 0 $?
[ "$(cat "$COVER_CALLS")" = "seen=" ]; rc=$?; check "a cover run's build: cargo is handed none of the coverage environment ($(cat "$COVER_CALLS"))" 0 $rc
OUT=$(cd "$TMP/cover-cwd" && KARO_GATE_TARGET="$CT" KARO_GATE_CARGO="$TMP/cargo-cover" "$STAMP" a b 2>&1)
[ "$OUT" = "stub a b" ] && [ -z "$(ls "$TMP/cover-cwd")" ]; rc=$?; check "a cover run's build: a later call drops no profile where it runs ($OUT; $(ls "$TMP/cover-cwd" | paste -sd' ' -))" 0 $rc
rm -f "$TMP/cover-cwd"/*
rm -f "$CT/tool/karo-gate" "$COVER_CALLS"
OUT=$(cd "$TMP/cover-cwd" && COVER_ALWAYS=1 KARO_GATE_TARGET="$CT" KARO_GATE_CARGO="$TMP/cargo-cover" "$STAMP" a b 2>&1); check "an instrumented build: refused" 1 $?
case $OUT in *"stub "*) echo "FAIL  an instrumented binary never runs: $OUT"; FAILED=1 ;; esac
[ ! -e "$CT/tool/karo-gate" ] && [ ! -e "$CT/tool/karo-gate.build.json" ] && [ -z "$(ls "$TMP/cover-cwd")" ]
check "an instrumented build: removed, not left as the tool" 0 $?
case $OUT in *"karo-gate: karo-gate came out instrumented for coverage"*) : ;; *) echo "FAIL  the refusal says why: $OUT"; FAILED=1 ;; esac
OUT=$(COVER_ALWAYS=1 KARO_GATE_TARGET="$CT" KARO_GATE_CARGO="$TMP/cargo-cover" KARO_GATE_PRINT_FRESH=1 "$STAMP" 2>&1); check "an instrumented build: print-fresh names no binary" 1 $?
unset COVER_CALLS

echo -----
if [ "$FAILED" -eq 0 ]; then echo "all gate-stamp tests passed (shard 1)"; exit 0; else echo "SOME TESTS FAILED"; exit 1; fi
