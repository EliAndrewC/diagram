#!/usr/bin/env bash
# test-parts.2.sh - the second shard of parts.sh's suite (feature 451 T20 split it, plan D17): hookrun.sh, the runner of every suite -
# its sweep of a gone runner's directory and its TERM (feature 449 T101), its `c-tree` expansion (449 T205), and the shard form
# (451 T20): a shard's job stamps nothing, `--close` stamps the suite only when every shard is green, `--jobs` names a suite's job
# files and refuses a suite beside its shards, `--orphans` names a shard no guard's suite owns.
set -u
P="$(cd "$(dirname "$0")" && pwd)/parts.sh"
pass=0 fail=0
check() { if eval "$2"; then pass=$((pass + 1)); else fail=$((fail + 1)); echo "FAIL: $1"; fi; }
D=$(mktemp -d)
trap 'pkill -P $$ 2>/dev/null; rm -rf "$D"' EXIT


# hookrun.sh, the runner of every suite: a run whose runner is gone (SIGKILL, never its trap) leaves its directory to the next run,
# which removes it; a live run's and one of the form before T101 (the GM's pile) stay; a TERM removes the run's own
H="$D/h"; mkdir -p "$H/w" "$H/g" "$H/tmp" "$H/tmp2"
cp "$(dirname "$P")/hookrun.sh" "$H/"
printf '#!/bin/sh\nexit 0\n' > "$H/ok.sh"; printf '#!/bin/sh\nsleep 1\n' > "$H/slow.sh"; chmod +x "$H/ok.sh" "$H/slow.sh"
mkdir -p "$H/tmp/karo-hooks-suite-x-p99999991.abc/in" "$H/tmp/karo-hooks-suite-x-p$$.abc" "$H/tmp/karo-hooks-suite-x.abc" \
  "$H/tmp/karo-hooks-suite-x-p99999992.abc"
touch -d '4 hours ago' "$H/tmp/karo-hooks-suite-x-p99999991.abc" "$H/tmp/karo-hooks-suite-x-p$$.abc" "$H/tmp/karo-hooks-suite-x.abc"
TMPDIR="$H/tmp" bash "$H/hookrun.sh" "$H/w" "$H/g" ok ok.sh sha
check "a gone runner's directory goes with the next run" '[ ! -e "$H/tmp/karo-hooks-suite-x-p99999991.abc" ]'
check "a gone runner's directory changed within three hours stays" '[ -d "$H/tmp/karo-hooks-suite-x-p99999992.abc" ]'
check "a live runner's directory stays" '[ -d "$H/tmp/karo-hooks-suite-x-p$$.abc" ]'
check "a directory of the form before T101 stays" '[ -d "$H/tmp/karo-hooks-suite-x.abc" ]'
check "the run removes its own" '[ "$(ls -A "$H/tmp" | wc -l)" -eq 3 ] && [ "$(cat "$H/w/ok.rc")" = ok ]'
# feature 451 T153: each suite leaves its span and exit, `<t0> <t1> <rc>`, for make hooks-test's one Phase-writer call
check "a suite leaves its span for the Phase line" 'read -r a b c < "$H/w/ok.span" && [ "$c" = 0 ] && awk -v a="$a" -v b="$b" "BEGIN { exit !(b >= a && a > 1e9) }"'
TMPDIR="$H/tmp2" bash "$H/hookrun.sh" "$H/w" "$H/g" slow slow.sh sha &
pid=$!
for _ in $(seq 100); do [ -n "$(ls -A "$H/tmp2")" ] && break; timeout 0.05 tail -f /dev/null; done
kill -TERM "$pid"; wait "$pid"
check "a TERM of the runner leaves nothing" '[ -z "$(ls -A "$H/tmp2")" ]'
# feature 451 T372: make hooks-test sweeps ONCE a run, before its fan-out (`--sweep`), and its jobs (`--swept`) list no temp directory -
# the glob read all of /tmp before every suite, 16.5 ms each for 4,051 suite runs a day; a job run without `--swept` sweeps as above
mkdir -p "$H/tmp3/karo-hooks-suite-x-p99999991.abc/in" "$H/tmp3/karo-hooks-suite-x-p$$.abc" "$H/tmp3/karo-hooks-suite-x.abc" \
  "$H/tmp3/karo-hooks-suite-x-p99999992.abc"
touch -d '4 hours ago' "$H/tmp3/karo-hooks-suite-x-p99999991.abc" "$H/tmp3/karo-hooks-suite-x-p$$.abc" "$H/tmp3/karo-hooks-suite-x.abc"
rm -f "$H/w/ok.rc"
TMPDIR="$H/tmp3" bash "$H/hookrun.sh" --swept "$H/w" "$H/g" ok ok.sh sha
check "a job of a swept run runs its suite" '[ "$(cat "$H/w/ok.rc" 2>/dev/null)" = ok ]'
check "a job of a swept run sweeps nothing: a gone runner's directory stays, its own goes" '[ -d "$H/tmp3/karo-hooks-suite-x-p99999991.abc" ] && [ "$(ls -A "$H/tmp3" | wc -l)" -eq 4 ]'
TMPDIR="$H/tmp3" bash "$H/hookrun.sh" --sweep; swept=$?
check "the run's one sweep removes a gone runner's directory" '[ "$swept" -eq 0 ] && [ ! -e "$H/tmp3/karo-hooks-suite-x-p99999991.abc" ]'
check "the run's one sweep keeps a recent one, a live runner's and the form before T101" '[ -d "$H/tmp3/karo-hooks-suite-x-p99999992.abc" ] && [ -d "$H/tmp3/karo-hooks-suite-x-p$$.abc" ] && [ -d "$H/tmp3/karo-hooks-suite-x.abc" ] && [ "$(ls -A "$H/tmp3" | wc -l)" -eq 3 ]'
check "make hooks-test sweeps once, before its fan-out, and tells its jobs" 'grep -q "hookrun.sh\" --sweep \"\$\$gitdir\"; .*xargs .*hookrun.sh\" --swept \"\$\$work\"" "$(dirname "$P")/../../scripts/make/hooks-test.mk"'

# feature 451 T414: A FAILED SUITE'S WHOLE LOG IS KEPT under the common git directory, `karo-hooks-failed/<utc>-<job>-p<pid>.log`, and
# its name (relative to that directory) is left in `<job>.kept` for the FAIL line and the event line; a green suite keeps none. The red
# state-sync run of 2026-11-26 18:27 UTC left an event line and nothing else: its log was in the run's mktemp directory, then removed.
K="$D/keep"; mkdir -p "$K/w" "$K/g" "$K/tmp"
cp "$(dirname "$P")/hookrun.sh" "$K/"
printf '#!/bin/sh\necho "case 7: the state-sync case FAILED"\nexit 1\n' > "$K/red.sh"; printf '#!/bin/sh\nexit 0\n' > "$K/green.sh"
printf '#!/bin/sh\necho "shard two FAILED"\nexit 1\n' > "$K/test-sx.2.sh"; chmod +x "$K/red.sh" "$K/green.sh" "$K/test-sx.2.sh"
krun() { env -u HOOKS_SHIM TMPDIR="$K/tmp" bash "$K/hookrun.sh" "$@"; }
krun --swept "$K/w" "$K/g" red red.sh sha
kept=$(cat "$K/w/red.kept" 2>/dev/null)
check "a red suite's job names its kept log" 'case $kept in karo-hooks-failed/[0-9]*T[0-9]*Z-red-p[0-9]*.log) true ;; *) false ;; esac'
check "the kept log is the suite's whole log" '[ -f "$K/g/$kept" ] && cmp -s "$K/g/$kept" "$K/w/red.log" && grep -q "case 7: the state-sync case FAILED" "$K/g/$kept"'
krun --swept "$K/w" "$K/g" green green.sh sha
check "a green suite keeps no log and names none" '[ ! -e "$K/w/green.kept" ] && [ "$(ls "$K/g/karo-hooks-failed" | wc -l)" -eq 1 ]'
krun --swept "$K/w" "$K/g" sx test-sx.2.sh sha
check "a red shard's log is kept under its own job" 'case $(cat "$K/w/sx.2.kept" 2>/dev/null) in karo-hooks-failed/*-sx.2-p[0-9]*.log) grep -q "shard two FAILED" "$K/g/$(cat "$K/w/sx.2.kept")" ;; *) false ;; esac'
check "no part file is left beside the kept logs" '[ -z "$(ls -A "$K/g/karo-hooks-failed" | grep -v "\.log$")" ]'
# --keep: the same keeping for a log no job wrote (make hooks-test's user-level self-test); it prints the kept name
out=$(krun --keep "$K/g" missing-program-hook "$K/w/red.log")
check "--keep keeps a log no job wrote and prints its name" 'case $out in karo-hooks-failed/*-missing-program-hook-p[0-9]*.log) cmp -s "$K/g/$out" "$K/w/red.log" ;; *) false ;; esac'
# THE BOUND (HOOKS_FAILED_KEEP, a GUESS knob, 50): the oldest past it go, ONCE a run in `--sweep <gitdir>` before the fan-out, so no job
# of the run removes a log another job's FAIL line names; a job run without `--swept` bounds them itself, as it sweeps
B2="$K/g/karo-hooks-failed"
for s in 20200101T000001Z 20200101T000002Z 20200101T000003Z; do printf 'old\n' > "$B2/$s-old-p1.log"; done
: > "$B2/not-a-log.txt"
n_before=$(ls "$B2"/*.log | wc -l)
HOOKS_FAILED_KEEP=2 krun --swept "$K/w" "$K/g" red red.sh sha
check "a job of a swept run removes no kept log" '[ "$(ls "$B2"/*.log | wc -l)" -eq $((n_before + 1)) ]'
HOOKS_FAILED_KEEP=2 TMPDIR="$K/tmp" bash "$K/hookrun.sh" --sweep "$K/g"
check "the run's one sweep keeps the newest HOOKS_FAILED_KEEP logs" '[ "$(ls "$B2"/*.log | wc -l)" -eq 2 ] && [ ! -e "$B2/20200101T000003Z-old-p1.log" ] && [ -f "$K/g/$(cat "$K/w/red.kept")" ]'
check "the bound touches nothing but kept logs" '[ -f "$B2/not-a-log.txt" ]'
for s in 20200101T000001Z 20200101T000002Z; do printf 'old\n' > "$B2/$s-old-p1.log"; done
HOOKS_FAILED_KEEP=3 krun "$K/w" "$K/g" red red.sh sha
check "a job run by hand bounds them itself" '[ "$(ls "$B2"/*.log | wc -l)" -eq 3 ] && [ ! -e "$B2/20200101T000001Z-old-p1.log" ] && [ -f "$K/g/$(cat "$K/w/red.kept")" ]'
TMPDIR="$K/tmp" bash "$K/hookrun.sh" --sweep "$K/nowhere"
check "a sweep with no kept logs makes and removes nothing" '[ ! -e "$K/nowhere" ]'
check "make hooks-test names the kept log in the FAIL line and the event line" 'grep -q "HOOK TESTS FAILED: %s%s.*whole log kept: " "$(dirname "$P")/../../scripts/make/hooks-test.mk" && grep -q "suite:%s:%s:%s:%s%s" "$(dirname "$P")/../../scripts/make/hooks-test.mk"'

# GUARD_EDIT_OK: feature 449 T205 - hookrun.sh expands a launcher's `c-tree` lines (its sources' roots, written where the run's fresh
# binary skipped the walk) into every path under them, as the walk's reads were recorded: a directory listed and stat'ed, a file
# stat'ed, a missing root stat'ed - so `trace stamp` still ties the suite to the sources (rust/Cargo.lock, ignored by git, among them,
# which keeps such a suite untraced and on its `deps` key, as the walk did)
S="$H/src"; mkdir -p "$S/sub"; : > "$S/sub/a.rs"
printf '#!/bin/sh\nprintf "tree.sh\\tc-tree\\t%%s\\n" "%s" "%s" "%s" >> "$KARO_TEST_DEP_LOG"\n' "$S" "$S" "$H/gone.toml" > "$H/tree.sh"; chmod +x "$H/tree.sh"
TMPDIR="$H/tmp" HOOKS_SHIM=/dev/null HOOKS_ROOT="$H" bash "$H/hookrun.sh" "$H/w" "$H/g" tree.sh tree.sh sha
want=$(printf 'tree.sh\tc-dir\t%s\n' "$S" "$S/sub"; printf 'tree.sh\tc-file\t%s\n' "$S" "$S/sub" "$S/sub/a.rs" "$H/gone.toml")
# (only the lines of those paths: under make hooks-test this suite runs beneath the read recorder, which adds the fake suite's own reads)
got=$(grep -v "$(printf '\tc-tree\t')" "$H/w/tree.sh.reads" | grep -E "$(printf '\t')($S|$H/gone.toml)" | sort)
check "a c-tree root expands to every path under it, once" '[ "$got" = "$(printf "%s\n" "$want" | sort)" ]'

# feature 462 T568: A SUITE'S GIT DOES NOT FSYNC - the runner gives each suite `core.fsync=none` through GIT_CONFIG_*, as the Rust
# test runners have it (462 T563), APPENDED to whatever GIT_CONFIG_* the run already carries, on both of its command lines (the read
# recorder's and the plain one). Each case pins the runner's own GIT_CONFIG_*: under make hooks-test this shard runs inside a runner
# that has already set them. Git itself is asked, so an entry written at the wrong index shows.
printf '#!/bin/sh\n{ git config --get-all core.fsync; git config --get t568.kept; echo "count=$GIT_CONFIG_COUNT"; } > "%s" 2> /dev/null\n' "$H/fs.out" > "$H/fs.sh"; chmod +x "$H/fs.sh"
fsrun() { rm -f "$H/fs.out"; env -u GIT_CONFIG_COUNT -u GIT_CONFIG_KEY_0 -u GIT_CONFIG_VALUE_0 -u GIT_CONFIG_KEY_1 -u GIT_CONFIG_VALUE_1 -u HOOKS_SHIM TMPDIR="$H/tmp" "$@" bash "$H/hookrun.sh" --swept "$H/w" "$H/g" fs fs.sh sha; }
fsrun
check "a suite's git is told not to fsync" '[ "$(tr "\n" " " < "$H/fs.out")" = "none count=1 " ]'
fsrun GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=t568.kept GIT_CONFIG_VALUE_0=mine
check "the run's own GIT_CONFIG entries are kept, the fsync entry appended after them" '[ "$(tr "\n" " " < "$H/fs.out")" = "none mine count=2 " ]'
fsrun GIT_CONFIG_COUNT=junk
check "a GIT_CONFIG_COUNT that is no number counts as none" '[ "$(tr "\n" " " < "$H/fs.out")" = "none count=1 " ]'
fsrun HOOKS_SHIM=/dev/null HOOKS_ROOT="$H" GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=t568.kept GIT_CONFIG_VALUE_0=mine
check "under the read recorder too" '[ "$(tr "\n" " " < "$H/fs.out")" = "none mine count=2 " ]'
check "the runner's own git keeps its fsync: the entries go to the suite alone" '! grep -qE "^[[:space:]]*export[^#]*GIT_CONFIG_" "$H/hookrun.sh"'
# feature 469 T10, T12: NO SUITE'S GIT RUNS AN SSH - a fixture's `git fetch` against an ssh remote hung 15+ minutes in check-555
# (2026-12-01). T10 gave each suite BatchMode and a 5 s ConnectTimeout, and its own check against 192.0.2.1 went red in the tier
# (check-557: past 10 s under load), so the check hung on the network it guarded against. The runner now gives each suite a
# GIT_SSH_COMMAND that fails at once and names the fix, over whatever the session set. Hermetic: an `ssh` first on PATH records any
# call and fails, so no case here reaches a host, and the unfixed runner's red shows as that call (and `timeout 15` bounds it).
mkdir -p "$H/fakebin"; printf '#!/bin/sh\necho called >> "%s"\nexit 255\n' "$H/ssh.called" > "$H/fakebin/ssh"; chmod +x "$H/fakebin/ssh"
printf '#!/bin/sh\ns=$(date +%%s); timeout 15 git ls-remote ssh://git@example.invalid/t12.git > /dev/null 2> "%s"; echo "rc=$? $(( $(date +%%s) - s ))" > "%s"\n' "$H/ssh.err" "$H/ssh.out" > "$H/ssh.sh"; chmod +x "$H/ssh.sh"
rm -f "$H/ssh.out" "$H/ssh.err" "$H/ssh.called"; env -u HOOKS_SHIM PATH="$H/fakebin:$PATH" GIT_SSH_COMMAND=ssh TMPDIR="$H/tmp" bash "$H/hookrun.sh" --swept "$H/w" "$H/g" ssh ssh.sh sha
check "a suite's git runs no ssh, over the session's own GIT_SSH_COMMAND" '[ -f "$H/ssh.out" ] && [ ! -e "$H/ssh.called" ]'
check "an ssh remote fails at once, not timed out" 'read -r rc secs < "$H/ssh.out"; [ "$rc" != rc=0 ] && [ "$rc" != rc=124 ] && [ "$secs" -le 2 ]'
check "the failure names the fix" 'grep -q "no fixture may reach the network" "$H/ssh.err"'
# feature 468 T158: NO SUITE STARTS THE REAL CLAUDE - two runs of 468 T157's test started it (2026-12-05). The runner puts a stub
# `claude` first on the suite's PATH, recording its arguments in the work directory, and sets the marker KARO_TEST=1, under which the
# lane's dispatch starts no `claude` the environment does not name. Hermetic: a `claude` first on this shard's own PATH stands for the
# real one and records any call.
printf '#!/bin/sh\necho called >> "%s"\n' "$H/claude.real" > "$H/fakebin/claude"; chmod +x "$H/fakebin/claude"
printf '#!/bin/sh\nclaude -p "MODE review: x"\necho "rc=$? test=$KARO_TEST" > "%s"\n' "$H/cl.out" > "$H/cl.sh"; chmod +x "$H/cl.sh"
rm -f "$H/cl.out" "$H/claude.real"; env -u HOOKS_SHIM -u KARO_TEST PATH="$H/fakebin:$PATH" TMPDIR="$H/tmp" bash "$H/hookrun.sh" --swept "$H/w" "$H/g" cl cl.sh sha
check "a suite's claude is the runner's stub, never the one on the caller's PATH" '[ "$(cat "$H/cl.out" 2>/dev/null)" = "rc=0 test=1" ] && [ ! -e "$H/claude.real" ]'
check "the stub records its call in the work directory" '[ "$(cat "$H/w/cl.claude-calls" 2>/dev/null)" = "-p MODE review: x" ]'

# Asserts CHECK_PROVEN_TO_FIRE.escape_spares_its_test.
# S2160: NO SUITE READS THE SESSION'S FEATURE - a builder exports its own, which stands over the one a suite's fixture names
# (test-checks-hooks.sh, 2 of 27 red under it, 2026-12-27). The case beside it keeps an ordinary variable reaching the suite.
printf '#!/bin/sh\nenv | grep -E "^(SPECIFY_FEATURE|SPECIFY_FEATURE_DIRECTORY|KARO_FEATURE_DIRECTORY|KARO_EVENTS_DIR|S2160_KEPT)=" > "%s"\n' "$H/ft.out" > "$H/ft.sh"; chmod +x "$H/ft.sh"
rm -f "$H/ft.out"; env -u HOOKS_SHIM SPECIFY_FEATURE=140-x SPECIFY_FEATURE_DIRECTORY=specs/open/features/140-x KARO_FEATURE_DIRECTORY=specs/open/features/140-x KARO_EVENTS_DIR="$H/ev" S2160_KEPT=1 TMPDIR="$H/tmp" bash "$H/hookrun.sh" --swept "$H/w" "$H/g" ft ft.sh sha
check "a suite reads no feature the session exported, and any other variable of it" '[ "$(cat "$H/ft.out" 2>/dev/null)" = S2160_KEPT=1 ]'

# Asserts CHECK_PROVEN_TO_FIRE.escape_spares_its_test.
# S2850: A SUITE STARTED BY ITS PATH READS NO MORE OF THE SESSION THAN ONE UNDER hookrun.sh: every name either file unsets, set above a
# suite, reaches it neither way. Catches a name added to one list alone, which leaves the suites red from a headless builder's shell.
HR="$(dirname "$P")/hookrun.sh" MS="$(dirname "$P")/main-session.sh"
names=$(sed -n 's/^unset //p' "$HR" "$MS" | tr ' ' '\n' | sort -u)
sets=(S2850_KEPT=1 S2850_OK=x); for n in $names; do sets+=("$n=x"); done
printf '#!/usr/bin/env bash\n[ -z "${S2850_BARE:-}" ] || . "%s"\nenv | grep -E "^(S2850_KEPT|S2850_OK|%s)=" > "%s"\n' "$MS" "$(paste -sd'|' <<< "$names")" "$H/ms.out" > "$H/ms.sh"; chmod +x "$H/ms.sh"
rm -f "$H/ms.out"; env "${sets[@]}" S2850_BARE=1 bash "$H/ms.sh"
check "a suite started by its path is cleared of all that hookrun.sh clears" 'grep -qx CLAUDE_CODE_CHILD_SESSION <<< "$names" && [ "$(cat "$H/ms.out")" = S2850_KEPT=1 ]'
rm -f "$H/ms.out"; env -u HOOKS_SHIM "${sets[@]}" TMPDIR="$H/tmp" bash "$H/hookrun.sh" --swept "$H/w" "$H/g" ms ms.sh sha
check "...and one under hookrun.sh of all that main-session.sh clears" '[ "$(cat "$H/ms.out" 2>/dev/null)" = S2850_KEPT=1 ]'

# feature 473 T08: A SUITE'S TMPDIR IS A TMPFS, as the Rust test runners' is (462 T565, rust/gate/crates/rustc/src/rustc/tmpfs.rs): the
# runner mounts one over the suite's own directory in a namespace of its own and runs the suite as the caller in a nested one, so a
# read-only file still refuses a write; the leak pin reads the tmpfs's listing, written from inside; KARO_TESTS_TMPFS=0 keeps the disk.
# Where unprivileged user namespaces are off, the probe says so in the log and the suite runs on the disk, as before. "On the disk"
# is read as no mount of its own: under make hooks-test this shard's own TMPDIR is already a tmpfs.
F8="$D/tmpfs"; mkdir -p "$F8/w" "$F8/g" "$F8/tmp"
cp "$(dirname "$P")/hookrun.sh" "$F8/"
printf '#!/bin/sh\n{ stat -f -c %%T "$TMPDIR"; echo "$TMPDIR"; id -u; id -g; : > "$TMPDIR/ro"; chmod 444 "$TMPDIR/ro"; if (echo x > "$TMPDIR/ro") 2>/dev/null; then echo writable; else echo refused; fi; rm -f "$TMPDIR/ro"; [ "$(stat -c %%d "$TMPDIR")" = "$(stat -c %%d "$TMPDIR/..")" ] && echo shared || echo own; } > "%s/fs.out"\n' "$F8" > "$F8/fs.sh"
printf '#!/bin/sh\nmkdir -p "$TMPDIR/karo-tmp/kept-inside" "$TMPDIR/karo-test-scratch"; : > "$TMPDIR/leaked-file"\n' > "$F8/leak.sh"
chmod +x "$F8/fs.sh" "$F8/leak.sh"
f8run() { env -u HOOKS_SHIM -u KARO_TESTS_TMPFS TMPDIR="$F8/tmp" "$@" bash "$F8/hookrun.sh" --swept "$F8/w" "$F8/g" "${J:-fs}" "${J:-fs}.sh" sha; }
if unshare -Urm sh -c 'mount -t tmpfs -o size=1m tmpfs "$1" && unshare --map-user="$2" --map-group="$3" -U true' sh "$F8/tmp" "$(id -u)" "$(id -g)" 2>/dev/null; then
  rm -f "$F8/fs.out"; f8run
  { read -r fstype; read -r tdir; read -r u; read -r g; read -r wr; read -r mnt; } < "$F8/fs.out" 2>/dev/null
  check "a suite's TMPDIR is a tmpfs of its own" '[ "${fstype:-}" = tmpfs ] && [ "${mnt:-}" = own ] && [ "$(cat "$F8/w/fs.rc")" = ok ]'
  check "at the same path it had on the disk" 'case ${tdir:-} in "$F8/tmp/karo-hooks-suite-fs-p"*) true ;; *) false ;; esac'
  check "the suite runs as the caller, a read-only file refusing its write" '[ "${u:-}" = "$(id -u)" ] && [ "${g:-}" = "$(id -g)" ] && [ "${wr:-}" = refused ]'
  check "nothing of it is left on the disk, nor a listing beside the work files" '[ -z "$(ls -A "$F8/tmp")" ] && [ -z "$(ls -A "$F8/w" | grep -v "^fs\.\(rc\|log\|s\|span\)$")" ]'
  J=leak f8run
  check "the leak pin sees inside the tmpfs: a leaked file and karo-tmp's entry named, the passed-over directory not" '[ "$(cat "$F8/w/leak.rc")" = FAIL ] && grep -q "^LEAK: the suite left leaked-file karo-tmp/kept-inside  *in its TMPDIR" "$F8/w/leak.log"'
  rm -f "$F8/fs.out"; f8run KARO_TESTS_TMPFS=0
  check "KARO_TESTS_TMPFS=0 keeps the suite's TMPDIR on the disk" '[ "$(tail -1 "$F8/fs.out")" = shared ] && [ "$(cat "$F8/w/fs.rc")" = ok ]'
else
  echo "parts.2: unprivileged user namespaces are off here - the tmpfs cases are the fallback's"
fi
mkdir -p "$F8/nobin"; for b in bash sh env setsid stat id chmod rm mkdir ls grep sed tr awk cat cp mv date mktemp find ps pkill sleep tail timeout sha256sum cut head sort wc dirname basename seq tee; do p=$(command -v "$b") && ln -sf "$p" "$F8/nobin/$b"; done
rm -f "$F8/fs.out"; f8run PATH="$F8/nobin"
check "where no namespace can be made, the suite runs on the disk and its log says why" '[ "$(cat "$F8/w/fs.rc")" = ok ] && [ "$(tail -1 "$F8/fs.out")" = shared ] && grep -q "TMPDIR stays on the disk" "$F8/w/fs.log"'

# Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_split.
# THE SHARD FORM (feature 451 T20): two shards of a fixture suite `fx.sh`, the second red until its flag file exists; each run
# outside make hooks-test's read recorder (HOOKS_SHIM unset), whose trace stamp is not what these cases pin
S="$D/sh"; mkdir -p "$S/w" "$S/g" "$S/tmp"
cp "$(dirname "$P")/hookrun.sh" "$S/"
printf '#!/bin/sh\nexit 0\n' > "$S/test-fx.1.sh"; printf '#!/bin/sh\n[ -f "%s/green" ]\n' "$S" > "$S/test-fx.2.sh"
chmod +x "$S/test-fx.1.sh" "$S/test-fx.2.sh"
run() { env -u HOOKS_SHIM TMPDIR="$S/tmp" bash "$S/hookrun.sh" "$@"; }
run "$S/w" "$S/g" fx.sh test-fx.1.sh k1
check "a green shard's job stamps nothing" '[ ! -e "$S/g/hooks-test/fx.sh" ] && [ "$(cat "$S/w/fx.sh.1.rc")" = ok ]'
check "a shard's seconds are its own" '[ -f "$S/w/fx.sh.1.s" ] && [ -f "$S/g/hooks-test/fx.sh.1.s" ] && [ ! -e "$S/w/fx.sh.s" ]'
run "$S/w" "$S/g" fx.sh test-fx.2.sh k1
check "a red shard's job is its own" '[ "$(cat "$S/w/fx.sh.2.rc")" = FAIL ] && [ -f "$S/w/fx.sh.2.log" ]'
run --close "$S/w" "$S/g" fx.sh k1 test-fx.1.sh test-fx.2.sh; code=$?
check "a red shard keeps the suite unstamped" '[ "$code" = 1 ] && [ ! -e "$S/g/hooks-test/fx.sh" ] && [ ! -e "$S/g/hooks-test/fx.sh.jobs" ]'
run --close "$S/w" "$S/g" fx.sh k1 test-fx.1.sh test-fx.2.sh test-fx.3.sh; code=$?
check "a shard that never ran keeps the suite unstamped" '[ "$code" = 1 ] && [ ! -e "$S/g/hooks-test/fx.sh" ]'
: > "$S/green"
run "$S/w" "$S/g" fx.sh test-fx.2.sh k1
run --close "$S/w" "$S/g" fx.sh k1 test-fx.1.sh test-fx.2.sh
check "every shard green stamps the suite, its key's line keeping its shard list" '[ "$(cat "$S/g/hooks-test/fx.sh")" = "k1 test-fx.1.sh test-fx.2.sh" ]'
# Asserts HOOK_SUITES_RUN_BY_CHANGE.green_kept_by_content.
# feature 451 T304: the stamp is a SET of keys, newest first, a key's rendering kept beside each, bounded by HOOKS_STAMP_KEEP; a key
# stamped again moves to the front, and a stamp of the form before T304 (one key, no newline, its shard list in <guard>.jobs) is read as one
printf '#!/bin/sh\nexit 0\n' > "$S/test-one.sh"; chmod +x "$S/test-one.sh"
printf 'k0' > "$S/g/hooks-test/one.sh"; : > "$S/g/hooks-test/one.sh.jobs"
for k in k1 k2 k1 k3; do HOOKS_STAMP_KEEP=3 run "$S/w" "$S/g" one.sh test-one.sh "$k"; sleep 0.02; done
check "each tree's key is kept, newest first, a key stamped again moved to the front" '[ "$(cat "$S/g/hooks-test/one.sh" | tr "\n" " ")" = "k3 k1 k2 " ] && [ ! -e "$S/g/hooks-test/one.sh.jobs" ]'
check "a rendering is kept a key, the oldest past the bound removed" '[ "$(cd "$S/g/hooks-test/rendered" && ls one.sh@* | sort | tr "\n" " ")" = "one.sh@k1.jsonl one.sh@k2.jsonl one.sh@k3.jsonl " ]'
HOOKS_STAMP_KEEP=x run "$S/w" "$S/g" one.sh test-one.sh k4
check "a knob that is no count keeps six" '[ "$(wc -l < "$S/g/hooks-test/one.sh")" = 4 ]'
# --jobs: each suite's job files, one line a suite - its shards in order, or the suite; none is the suite alone, the suite beside its
# shards `<suite> !` with the fix
printf '#!/bin/sh\nexit 0\n' > "$S/test-fx.10.sh"
check "a split suite's jobs are its shards, in order" '[ "$(run --jobs "$S" test-fx.sh)" = "test-fx.sh test-fx.1.sh test-fx.2.sh test-fx.10.sh" ]'
rm "$S/test-fx.10.sh"; : > "$S/test-fx.notes.sh"
check "a name whose middle is not a number is no shard" '[ "$(run --jobs "$S" test-fx.sh)" = "test-fx.sh test-fx.1.sh test-fx.2.sh" ]'
: > "$S/test-whole.sh"
check "an unsplit suite is its own job" '[ "$(run --jobs "$S" test-whole.sh)" = "test-whole.sh test-whole.sh" ]'
check "a guard with neither has no jobs" '[ "$(run --jobs "$S" test-none.sh)" = test-none.sh ]'
check "every suite asked is answered, in one call" '[ "$(run --jobs "$S" test-whole.sh test-none.sh test-fx.sh | cut -d" " -f1 | tr "\n" " ")" = "test-whole.sh test-none.sh test-fx.sh " ]'
: > "$S/test-fx.sh"
out=$(run --jobs "$S" test-fx.sh 2> "$S/err")
check "a suite beside its shards is refused with the fix" '[ "$out" = "test-fx.sh !" ] && case $(cat "$S/err") in *"SUITE AND SHARDS BOTH"*"fix: "*) true ;; *) false ;; esac'
rm "$S/test-fx.sh"
rm "$S/test-fx.notes.sh" "$S/test-one.sh"
# Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_split.
# --orphans: a lone shard, whose suite no guard on the roster owns, would never run - named, with the fix
: > "$S/test-lone.1.sh"
out=$(run --orphans "$S" test-fx.sh test-whole.sh); code=$?
check "a lone shard is named, with the fix (exit 1)" '[ "$code" = 1 ] && case $out in *"SHARD WITHOUT ITS SUITE: test-lone.1.sh"*"fix: "*) true ;; *) false ;; esac'
check "an owned shard is not named" 'case $out in *test-fx.1.sh*) false ;; *) true ;; esac'
run --orphans "$S" test-fx.sh test-whole.sh test-lone.sh > /dev/null; code=$?
check "every shard owned passes" '[ "$code" = 0 ]'
# Asserts HOOK_SUITES_RUN_BY_CHANGE.suite_on_no_roster_refused.
# ... and a whole suite no roster name runs (496 T31: test-disk-floor.sh, test-check-tool-signals.sh and test-record-edit-gate.sh ran
# nowhere, the first red from 2026-12-01, when 473 T03 changed the rule it asserts, until 2026-12-19)
: > "$S/test-stray.sh"
out=$(run --orphans "$S" test-fx.sh test-whole.sh test-lone.sh); code=$?
check "a whole suite on no roster is named, with the fix (exit 1)" '[ "$code" = 1 ] && case $out in *"SUITE ON NO ROSTER: test-stray.sh"*"fix: "*) true ;; *) false ;; esac'
check "a suite the roster names is not" 'case $out in *test-whole.sh*|*test-fx.*|*test-lone.*) false ;; *) true ;; esac'
run --orphans "$S" test-fx.sh test-whole.sh test-lone.sh test-stray.sh > /dev/null; code=$?
check "every suite on the roster passes" '[ "$code" = 0 ]'

# feature 469 T09: A SUITE'S WALL TIME IS BOUNDED (HOOKS_SUITE_TIMEOUT_S). test-sync-with-main.sh hung 77 minutes in a fixture's git push
# (2026-12-01, check-554) and held the correctness tier and main; a suite past the bound is failed by name, "timed out after N s", and
# its whole process tree killed - here a fixture that sleeps forever, its child and grandchild too, the grandchild deaf to TERM
T9="$D/bound"; mkdir -p "$T9/w" "$T9/g" "$T9/tmp"
cp "$(dirname "$P")/hookrun.sh" "$T9/"
printf '#!/bin/sh\nsh -c '"'"'trap "" TERM; sleep 86401 & echo $! > "%s/grand.pid"; wait'"'"' &\necho $! > "%s/child.pid"\nwhile :; do sleep 86400; done\n' "$T9" "$T9" > "$T9/hang.sh"
chmod +x "$T9/hang.sh"
s0=$SECONDS
HOOKS_SUITE_TIMEOUT_S=1 env -u HOOKS_SHIM TMPDIR="$T9/tmp" timeout -k 2 30 bash "$T9/hookrun.sh" --swept "$T9/w" "$T9/g" hang hang.sh sha
took=$((SECONDS - s0))
check "a hung suite is stopped at its bound, not held" '[ "$took" -lt 20 ]'
check "a hung suite fails" '[ "$(cat "$T9/w/hang.rc" 2>/dev/null)" = FAIL ]'
check "its log names the suite and the bound" 'grep -q "TIMEOUT: hang.sh timed out after 1 s" "$T9/w/hang.log" && grep -q "fix: " "$T9/w/hang.log"'
check "its exit in the span is the timeout's" 'read -r _ _ c < "$T9/w/hang.span" && [ "$c" = 124 ]'
alive() { local f; for f in "$T9/child.pid" "$T9/grand.pid"; do [ -s "$f" ] && kill -0 "$(cat "$f")" 2>/dev/null && return 0; done; return 1; }
for _ in $(seq 40); do alive || break; timeout 0.1 tail -f /dev/null; done
check "its whole process tree is killed, a TERM-deaf grandchild too" '! alive'
for f in "$T9/child.pid" "$T9/grand.pid"; do [ -s "$f" ] && kill -KILL "$(cat "$f")" 2>/dev/null; done
pkill -KILL -f "sleep 8640[01]$" 2>/dev/null
check "a bound that is no count keeps the default" 'b=$(HOOKS_SUITE_TIMEOUT_S=x bash "$T9/hookrun.sh" --bound) && case $b in "" | *[!0-9]*) false ;; esac && [ "$(HOOKS_SUITE_TIMEOUT_S=x bash "$T9/hookrun.sh" --bound)" = "$(env -u HOOKS_SUITE_TIMEOUT_S bash "$T9/hookrun.sh" --bound)" ] && [ "$(HOOKS_SUITE_TIMEOUT_S=0 bash "$T9/hookrun.sh" --bound)" != 0 ]'
cp "$H/ok.sh" "$T9/ok.sh"; HOOKS_SUITE_TIMEOUT_S=30 env -u HOOKS_SHIM TMPDIR="$T9/tmp" bash "$T9/hookrun.sh" --swept "$T9/w" "$T9/g" ok ok.sh sha
check "a green suite under the bound stays green" '[ "$(cat "$T9/w/ok.rc")" = ok ] && ! grep -q TIMEOUT "$T9/w/ok.log"'
# 527 T07: A WAIT FOR A COMPILER PLACE IS LEFT OUT OF THE BOUND. test-source-block-hooks.sh was killed at 1200 s on 2026-12-24 having only
# stood in line for a token. Each fixture writes its waits as scripts/hooks/lib/build-slot.sh does: `<start> <build>`, then `<end>`
W7="$D/waits"; mkdir -p "$W7/w" "$W7/g" "$W7/tmp"; cp "$(dirname "$P")/hookrun.sh" "$W7/"
suite7() { { echo '#!/usr/bin/env bash'; echo 'us() { echo "${EPOCHREALTIME/[.,]/}"; }; nap() { timeout "$1" tail -f /dev/null; }'; cat; } > "$W7/$1.sh"; chmod +x "$W7/$1.sh"; }
run7() { HOOKS_SUITE_TIMEOUT_S=$2 env -u HOOKS_SHIM TMPDIR="$W7/tmp" timeout -k 2 60 bash "$W7/hookrun.sh" --swept "$W7/w" "$W7/g" "$1" "$1.sh" sha; }
suite7 waits <<'EOS'
echo "$(us) b9 (pid 1): cargo test some_cases" > "$KARO_SUITE_WAITS/$$-1"; nap 5; us >> "$KARO_SUITE_WAITS/$$-1"
EOS
suite7 hangs <<'EOS'
echo "$(us) b9 (pid 1): cargo test some_cases" > "$KARO_SUITE_WAITS/$$-1"; nap 3; us >> "$KARO_SUITE_WAITS/$$-1"
nap 600
EOS
suite7 gone <<'EOS'
sh -c 'echo $$' > "$TMPDIR/pid"; echo "$(us) b9 (pid 1): cargo test" > "$KARO_SUITE_WAITS/$(cat "$TMPDIR/pid")-1"
nap 600
EOS
run7 waits 2; s0=$SECONDS; run7 hangs 2; took=$((SECONDS - s0)); s1=$SECONDS; run7 gone 2; took1=$((SECONDS - s1))
check "a suite that only waits for a compiler place past its bound is not killed" '[ "$(cat "$W7/w/waits.rc")" = ok ] && ! grep -q TIMEOUT "$W7/w/waits.log"'
check "one that hangs after its wait is killed, once it has had its bound beside the wait" '[ "$(cat "$W7/w/hangs.rc")" = FAIL ] && [ "$took" -ge 5 ] && [ "$took" -lt 40 ]'
check "...and the line names the wait left out and the build that waited" 'grep -qE "timed out after 2 s .*, [3-9] s of waiting for a compiler place not counted: b9 .pid 1.: cargo test some_cases; its" "$W7/w/hangs.log"'
check "a wait whose process is gone with no end written leaves nothing out" '[ "$(cat "$W7/w/gone.rc")" = FAIL ] && [ "$took1" -lt 40 ] && grep -q "timed out after 2 s (HOOKS_SUITE_TIMEOUT_S); its" "$W7/w/gone.log"'
eval "$(sed -n '/^waited_us() {/,/^}/p' "$W7/hookrun.sh")"
U="$W7/us"; mkdir -p "$U"; printf '100 a\n300\n' > "$U/1-1"; printf '200 b\n400\n' > "$U/1-2"; printf '150 c\n160\n' > "$U/1-3"; printf '500 d\n' > "$U/$$-1"; printf 'x y\n9\n' > "$U/1-4"
check "waits side by side count once, an open one up to now, a line that is no time not at all" '[ "$(waited_us "$U" 650)" = 450 ]'
check "no wait: none left out" '[ "$(waited_us "$W7/none" 650)" = 0 ]'
# 470 T31: the watchdog's sleep ends with its suite. Its TERM trap exited the watchdog and left the sleep running, reparented to init
# before `pkill -P` could find it, so every suite run left a `sleep 1200` for 20 minutes - 558 to 625 sleeps at once in the sampler's
# pid_top, 2026-12-02 03:06-03:09Z, past half of pids.max; reproduced 5 of 5 runs on the code before the fix
for _ in 1 2 3; do HOOKS_SUITE_TIMEOUT_S=86397 env -u HOOKS_SHIM TMPDIR="$T9/tmp" bash "$T9/hookrun.sh" --swept "$T9/w" "$T9/g" ok ok.sh sha; done
for _ in $(seq 20); do pgrep -fx "sleep 86397" > /dev/null || break; timeout 0.1 tail -f /dev/null; done
check "a suite that ends under its bound leaves no watchdog sleep behind" '! pgrep -fx "sleep 86397" > /dev/null'
pkill -KILL -fx "sleep 86397" 2>/dev/null
check "make hooks-test bounds its user-level self-test too" 'grep -q "timeout -k [0-9]* \"\$\$bound\" bash \"\$\$uh\"" "$(dirname "$P")/../../scripts/make/hooks-test.mk"'

# feature 468 T24: A SUITE PASSED STAYS PASSED ACROSS A LINT OR FORMAT FIX-UP. A suite green at a lane attempt (KARO_LANE_ATTEMPT) - run
# green, or held at a kept key - is marked `<attempt> <key>` in `hooks-test/<guard>.attempts`; a fix-up's attempt told to keep `hooks`
# (KARO_KEPT_ACROSS=<sha> <red attempt> <checks>) stands on that mark (`--across`), and a run told nothing, or of no lane, marks nothing
A="$D/across"; mkdir -p "$A/w" "$A/g" "$A/tmp"
cp "$(dirname "$P")/hookrun.sh" "$A/"
printf '#!/bin/sh\nexit 0\n' > "$A/test-ac.sh"; printf '#!/bin/sh\nexit 0\n' > "$A/test-sp.1.sh"; chmod +x "$A/test-ac.sh" "$A/test-sp.1.sh"
arun() { env -u HOOKS_SHIM -u KARO_KEPT_ACROSS TMPDIR="$A/tmp" "$@"; }
arun env -u KARO_LANE_ATTEMPT bash "$A/hookrun.sh" --swept "$A/w" "$A/g" ac.sh test-ac.sh k0
check "a run of no lane attempt marks nothing" '[ ! -e "$A/g/hooks-test/ac.sh.attempts" ]'
arun KARO_LANE_ATTEMPT=lane-1-1 bash "$A/hookrun.sh" --swept "$A/w" "$A/g" ac.sh test-ac.sh k1
check "a green suite is marked at its attempt, with its key" '[ "$(cat "$A/g/hooks-test/ac.sh.attempts" 2>/dev/null)" = "lane-1-1 k1" ]'
printf '#!/bin/sh\nexit 1\n' > "$A/test-ac.sh"
arun KARO_LANE_ATTEMPT=lane-1-2 bash "$A/hookrun.sh" --swept "$A/w" "$A/g" ac.sh test-ac.sh k2
# 501 T77: told to the lane as it ends, by its kept log, in the attempt's own file
check "a red suite is named at its attempt with its kept log, a green one is not" '[ "$(cat "$A/g/hooks-test/reds/lane-1-2" 2>/dev/null)" = "ac.sh $(cat "$A/w/ac.sh.kept")" ] && [ ! -e "$A/g/hooks-test/reds/lane-1-1" ]'
arun env -u KARO_LANE_ATTEMPT bash "$A/hookrun.sh" --swept "$A/w" "$A/g" ac.sh test-ac.sh k2
check "a red suite of no lane attempt is named at none" '[ "$(ls "$A/g/hooks-test/reds")" = lane-1-2 ]'
for n in 1 2 3; do arun HOOKS_ATTEMPT_KEEP=2 KARO_LANE_ATTEMPT="lane-3-$n" bash "$A/hookrun.sh" --swept "$A/w" "$A/g" ac.sh test-ac.sh k2; touch -d "-$((9 - n)) minutes" "$A/g/hooks-test/reds/lane-3-$n"; done
check "the last attempts' files alone are kept" '[ "$(ls "$A/g/hooks-test/reds" | wc -l)" = 2 ] && [ -e "$A/g/hooks-test/reds/lane-3-3" ]'
check "a red suite is not marked" '[ "$(cat "$A/g/hooks-test/ac.sh.attempts" 2>/dev/null)" = "lane-1-1 k1" ]'
arun KARO_LANE_ATTEMPT=lane-2-1 bash "$A/hookrun.sh" --swept "$A/w" "$A/g" sp.sh test-sp.1.sh k3
check "a shard's job marks nothing" '[ ! -e "$A/g/hooks-test/sp.sh.attempts" ]'
arun KARO_LANE_ATTEMPT=lane-2-1 bash "$A/hookrun.sh" --close "$A/w" "$A/g" sp.sh k3 test-sp.1.sh
check "a split suite is marked when --close stamps it" '[ "$(cat "$A/g/hooks-test/sp.sh.attempts" 2>/dev/null)" = "lane-2-1 k3" ]'
printf 'ac.sh k1b\nheld.sh k9\nrunning.sh\n' | arun KARO_LANE_ATTEMPT=lane-1-1 bash "$A/hookrun.sh" --mark "$A/g"
check "suites held at a kept key are marked from make hooks-test's held list, an attempt marked again replaced" '[ "$(cat "$A/g/hooks-test/ac.sh.attempts")" = "lane-1-1 k1b" ] && [ "$(cat "$A/g/hooks-test/held.sh.attempts")" = "lane-1-1 k9" ] && [ ! -e "$A/g/hooks-test/running.sh.attempts" ]'
printf 'ac.sh k1c\n' | arun env -u KARO_LANE_ATTEMPT bash "$A/hookrun.sh" --mark "$A/g"
check "--mark of no lane attempt marks nothing" '[ "$(cat "$A/g/hooks-test/ac.sh.attempts")" = "lane-1-1 k1b" ]'
for n in 1 2 3 4 5 6 7 8 9; do printf 'bd.sh k%s\n' "$n" | arun KARO_LANE_ATTEMPT="lane-9-$n" bash "$A/hookrun.sh" --mark "$A/g"; done
check "a suite keeps its last eight attempts marked" '[ "$(wc -l < "$A/g/hooks-test/bd.sh.attempts")" = 8 ] && [ "$(head -1 "$A/g/hooks-test/bd.sh.attempts")" = "lane-9-2 k2" ]'
across() { env -u KARO_LANE_ATTEMPT KARO_KEPT_ACROSS="$1" bash "$A/hookrun.sh" --across "$A/g" "$2"; }
check "a fix-up told to keep hooks stands on the red attempt's mark: its key, sha and attempt" '[ "$(across "abc1234 lane-1-1 test,cover,hooks" ac.sh)" = "k1b abc1234 lane-1-1" ]'
check "a fix-up told to keep no hooks stands on nothing" '! across "abc1234 lane-1-1 test,cover" ac.sh > /dev/null'
check "a suite not marked at the red attempt stands on nothing" '! across "abc1234 lane-1-2 hooks" ac.sh > /dev/null && ! across "abc1234 lane-1-1 hooks" none.sh > /dev/null'
check "a run told nothing stands on nothing" '! env -u KARO_KEPT_ACROSS bash "$A/hookrun.sh" --across "$A/g" ac.sh > /dev/null && ! across "abc1234" ac.sh > /dev/null'
# feature 468 T203 (the GM 2026-12-05, "Validation re-runs only what the fix-up touched"): a fix-up's attempt told the scope `reach`
# stands a suite on its mark only where the fix-up's commit's paths do not select it - make
# hooks-test's HOOKS_REACHED, the suites `karo-guard deps --own` names over the commit's files; unread (`!` or none), nothing stands
reach() { env -u KARO_LANE_ATTEMPT KARO_KEPT_ACROSS="abc1234 lane-1-1 test,hooks:reach" HOOKS_REACHED="$1" bash "$A/hookrun.sh" --across "$A/g" ac.sh; }
check "a reach keep stands a suite the fix-up's paths do not select" '[ "$(reach " held.sh ")" = "k1b abc1234 lane-1-1" ] && [ "$(reach " ")" = "k1b abc1234 lane-1-1" ]'
check "a reach keep runs a suite the fix-up's paths select, and any suite where the selection was not read" '! reach " held.sh ac.sh " > /dev/null && ! reach "!" > /dev/null && ! env -u HOOKS_REACHED KARO_KEPT_ACROSS="abc1234 lane-1-1 hooks:reach" bash "$A/hookrun.sh" --across "$A/g" ac.sh > /dev/null'
# review f261: the scope is each check's own - `hooks:reach` reads the selection whatever the others carry, bare `hooks` beside
# scoped checks (a lint fix-up) stands wherever marked
own() { env -u KARO_LANE_ATTEMPT KARO_KEPT_ACROSS="abc1234 lane-1-1 $1" HOOKS_REACHED="$2" bash "$A/hookrun.sh" --across "$A/g" ac.sh; }
check "a suite's own scope reach runs it where its fix-up's paths select it" '! own "test:untouched,hooks:reach" " ac.sh " > /dev/null && [ "$(own "test,hooks:reach,lint:reach" " held.sh ")" = "k1b abc1234 lane-1-1" ]'
check "a bare hooks beside scoped checks stands though the paths select it" '[ "$(own "lint:reach,hooks" " ac.sh ")" = "k1b abc1234 lane-1-1" ]'
MK="$(dirname "$P")/../../scripts/make/hooks-test.mk"
check "make hooks-test reads the selection where hooks carries the scope reach" 'grep -qF "in *\"hooks:reach\"*)" "$MK"'
check "make hooks-test reads the suites a reach keep's commit selects and hands them to --across" 'grep -q "HOOKS_REACHED=\"\$\$reached\" \"\$\$root/tests/hooks/hookrun.sh\" --across" "$MK" && grep -q "deps --own \"\$\$work/reached\"" "$MK"'
check "make hooks-test asks --across for a suite that would run, outside HOOKS_ALL, and holds it at the kept key" 'grep -q "\[ -z \"\$(HOOKS_ALL)\" \] && \[ -n \"\$\${KARO_KEPT_ACROSS:-}\" \] && ak=\$\$(HOOKS_REACHED=\"\$\$reached\" \"\$\$root/tests/hooks/hookrun.sh\" --across \"\$\$gitdir\" \"\$\$b\") && kept_at \"\$\${ak%% \*}\"" "$MK"'
check "make hooks-test marks its held suites at the attempt" 'grep -q "hookrun.sh\" --mark \"\$\$gitdir\" < \"\$\$work/marks\"" "$MK"'
# repair r259 (batch lane-216, 2026-12-05 20:38Z): the landing's own run kept 35 suites across fix-up 5871c8ef87 and wrote no hooks
# stamp, so `make land` refused its own push ("hooks: the last green gate ran against DIFFERENT code"). The run stamps the area
# for its own attempt alone (526 T03: a stamp every tree read stood for suites unrun on the fixed code); test-parts.3.sh runs it, and
# the suites' own keys stay unmarked at the fixed code
check "... and the correctness tier's HOOKS_OWN run still writes none beside a kept suite" 'grep -q "\[ \"\$\$across\" = 0 \] || why=" "$MK"'

echo "parts.2: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
