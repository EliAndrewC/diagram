#!/usr/bin/env bash
# test-karo-gate.21.sh - A SOURCE PUT BACK WITH ITS OLD FILE TIME IS BUILT (S1880; scripts/hooks/lib/put-back.sh): the launchers over a fake
# cargo that, as cargo does, compiles only where the time of a source the program is built from is newer than its last build. A program says the text it was built of.
# Asserts BUILDER_TREES_FROM_POOL.put_back_file_compiled.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi; }
for v in $(compgen -e | grep -E '^KARO_|^CARGO_|^RUST|^MAKE|^MFLAGS$'); do unset "$v"; done
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
cd "$TMP" || exit 1

# a linked worktree, whose git directory its `.git` file names, every source two hours old
M="$TMP/main" A="$TMP/a"; mkdir -p "$M/scripts/gates" "$M/scripts/hooks" "$M/scripts/container" "$M/.cargo" "$M/rust"
cp "$ROOT/scripts/gates/karo-gate.sh" "$M/scripts/gates/"; cp "$ROOT/scripts/hooks/karo-guard.sh" "$M/scripts/hooks/"; cp -r "$ROOT/scripts/hooks/lib" "$M/scripts/hooks/"
: > "$M/rust/Cargo.toml"; : > "$M/rust/Cargo.lock"; : > "$M/.cargo/config.toml"; echo pin > "$M/scripts/container/sccache.pin"
for c in gate guard; do mkdir -p "$M/rust/$c/src"; echo one > "$M/rust/$c/src/main.rs"; : > "$M/rust/$c/Cargo.toml"; done
git init -q "$M" && git -C "$M" add -A && git -C "$M" commit -qm base && git -C "$M" worktree add -q --detach "$A"
find "$A/rust" "$A/.cargo" "$A/scripts" -exec touch -d '2 hours ago' {} +
S="$A/rust/gate/src/main.rs" G="$A/rust/guard/src/main.rs" GIVEN="$M/.git/worktrees/a/given-times"
cat > "$TMP/cargo" <<'EOS'
#!/usr/bin/env bash
case "$* " in *"-p karo_guard "*) n=karo-guard c=guard ;; *) n=karo-gate c=gate ;; esac
echo "$n" >> "$CALLS"; mkdir -p "$CARGO_TARGET_DIR/tool"; cd "$CARGO_TARGET_DIR/tool" || exit 1
[ -x "$n" ] && [ -z "$(find "$TREE_A/rust/$c/src/main.rs" -newer "$n.unit")" ] && exit 0
: > "$n.unit"
printf '#!/usr/bin/env bash\n[ "$1" = --self-check ] && exit 0\necho "%s"\n' "$(cat "$TREE_A/rust/$c/src/main.rs")" > "$n"; chmod +x "$n"
echo "$PWD/$n: $TREE_A/rust/$c/src/main.rs" > "$n.d"
EOS
chmod +x "$TMP/cargo"
export CALLS="$TMP/calls" TREE_A="$A" KARO_TOOLS_HOME="$TMP/home" KARO_GATE_CARGO="$TMP/cargo" KARO_GUARD_CARGO="$TMP/cargo" KARO_TOOL_PHASE_GATE=/bin/true
export KARO_GATE_TARGET="$TMP/t" KARO_GUARD_TARGET="$TMP/t" KARO_GUARD_BUILD_SECS=60; mkdir -p "$TMP/home"
gate() { "$A/scripts/gates/karo-gate.sh" x 2> "$TMP/err"; }
guard() { "$A/scripts/hooks/karo-guard.sh" x 2> "$TMP/err" < /dev/null; }
built() { local n; n=$(wc -l < "$CALLS" 2>/dev/null || echo 0); : > "$CALLS"; echo "$n"; }
tick() { sleep 0.03; }  # past the hundredth of a second a build's start is stamped early

# 1. each launcher: a source saved, edited, built, and put back by a command that keeps its time
for of in "gate $S" "guard $G"; do
  read -r run src <<< "$of"
  touch -d '2 hours ago' "$src"  # the round before moved the whole tree, and a file put back within a second of its time is not seen
  is "$run: the first text" one "$($run)"; cp -p "$src" "$TMP/saved"
  tick; echo two > "$src"; is "$run: the edit" two "$($run)"; tick
  cp -p "$TMP/saved" "$src"; is "$run: put back by cp -p: its program is built" one "$($run)"; built > /dev/null
  is "$run: ...once" "one 0" "$($run) $(built)"
  tick; echo three > "$src"; is "$run: another edit" three "$($run)"; tick
  tar -C "$TMP" -cf "$TMP/s.tar" --transform 's/saved/main.rs/' saved; touch -d '2 hours ago' "$TMP/saved"
  tar -C "${src%/*}" -xf "$TMP/s.tar"; is "$run: put back by tar" one "$($run)"
  tick; echo four > "$src"; is "$run: a third edit" four "$($run)"; tick
  mv "$TMP/saved" "$src"; is "$run: put back by mv" one "$($run)"
  tick; cp -rp "${src%/*}" "$TMP/dir"; echo five > "$src"; is "$run: a fourth edit" five "$($run)"; tick
  rm -r "${src%/*}"; mv "$TMP/dir" "${src%/*}"; is "$run: its directory put back by mv" one "$($run)"; built > /dev/null
  is "$run: ...once" "one 0" "$($run) $(built)"
  tick; : > "${src%/*}/new.rs"; rm "${src%/*}/new.rs"; was=$(stat -c %Y "$src"); $run > /dev/null
  is "$run: an entry added and removed: no other file made new" "$was" "$(stat -c %Y "$src")"; built > /dev/null
  # S1889: the directory's two times stand alike once an entry is added to it, and one above the tool's paths is in no walk of them
  dir=${src%/*}
  tick; cp -rp "$dir" "$TMP/dir"; echo six > "$src"; is "$run: a fifth edit" six "$($run)"; tick
  rm -r "$dir"; mv "$TMP/dir" "$dir"; : > "$dir/new.rs"; is "$run: its directory put back by mv, an entry added" one "$($run)"
  tick; cp -rp "$dir" "$TMP/dir"; echo seven > "$src"; is "$run: a sixth edit" seven "$($run)"; tick
  rm -r "$dir"; mv "$TMP/dir" "$dir"; rm "$dir/new.rs"; is "$run: ...an entry removed" one "$($run)"
  for above in "$A/rust" "$A"; do
    tick; cp -rp "$above" "$TMP/above"; echo eight > "$src"; is "$run: an edit before ${above##*/} is moved" eight "$($run)"; tick
    mv "$above" "$TMP/gone"; mv "$TMP/above" "$above"; is "$run: ${above##*/} put back whole by mv" one "$($run)"; built > /dev/null
    is "$run: ...once" "one 0" "$($run) $(built)"; rm -rf "$TMP/gone"
  done
  tick; mkdir "$dir/made"; : > "$dir/made/a.rs"; tick; $run > /dev/null; tick; : > "$dir/made/b.rs"; was=$(stat -c %Y.%y "$dir/made/a.rs" "$src"); $run > /dev/null
  is "$run: a directory made since: its other files not made new" "$was" "$(stat -c %Y.%y "$dir/made/a.rs" "$src")"
  tick; : > "$A/rust/other"; built > /dev/null; is "$run: an entry added above the paths: nothing built" "one 0" "$($run) $(built)"
  rm -r "$dir/made" "$A/rust/other"; $run > /dev/null; built > /dev/null
done

# 2. a file the gate gave its old time on purpose keeps it, and nothing is built; changed again under that time, it is made new
gate > /dev/null; built > /dev/null  # the guard's round moved the whole tree
# S1749: the gate writes both times to the nanosecond, which `stat` here rounds: a list this suite wrote by `stat` hid that none of the gate's own fitted
was=$(($(date +%s) - 7200))
for part in 123456789 000000001 499999951; do
  tick; touch -d "@$was.$part" "$S"
  (cd "$A" && find rust/gate/src/main.rs -printf '%T@ %C@ %p\n') | sed -E 's/([.][0-9]{9})0 /\1 /g' > "$GIVEN"
  is "the list holds the time to the nanosecond" "$was.$part" "$(cut -d' ' -f1 "$GIVEN")"
  is "a time the gate gave, .$part: left, nothing built" "one 0 $was" "$(gate) $(built) $(stat -c %Y "$S")"
done
tick; echo five > "$S"; touch -d "@$was" "$S"; is "the same time given by hand to another text: built" "five 1" "$(gate) $(built)"

# 3. the look itself: a kept answer's stamp, and one whose paths cannot be read
. "$ROOT/scripts/hooks/lib/tool-source.sh"
tick; : > "$TMP/stamp"; sources=("$A/rust/guard"); _tools_moved "$A" "$TMP/stamp" "${sources[@]}"; is "a kept answer stands while nothing moves" 1 $?
tick; touch -d '2 hours ago' "$G"; _tools_moved "$A" "$TMP/stamp" "${sources[@]}"; is "...and not past a file put back" 0 $?
sources_moved "$A" "$TMP/none" "${sources[@]}"; is "no stamp: moved" 0 $?
sources_moved "$A" "$TMP/stamp" "$TMP/none"; is "no path to read: neither" 2 $?
# S1986: a look asked within the hundredth of a second after an entry was added left the directory out of its list, and the next took it for one
# moved in. The clock is told, so the entry is always later than the look: by chance it was 1 run in 34
D="$TMP/dirs"; mkdir -p "$D/met"; : > "$D/met/a"; tick; : > "$TMP/seen"; looks() { sources_moved "$TMP" "$TMP/seen" "$D"; }
at_once() { ( unset EPOCHREALTIME; EPOCHREALTIME=$1; looks ); }
looks; tick; now=$EPOCHREALTIME; : > "$D/met/b"; was=$(stat -c %.9Y "$D/met/a"); at_once "$now"; looks
is "an entry added as the look began: its directory is not taken for one moved in" "$was" "$(stat -c %.9Y "$D/met/a")"
tick; mkdir "$D/new"; : > "$D/new/a"; tick; now=$EPOCHREALTIME; : > "$D/new/b"; was=$(stat -c %.9Y "$D/new/a"); at_once "$now"; looks
is "...nor one no look had met" "$was" "$(stat -c %.9Y "$D/new/a")"
# the last look and the directory in one second, but for a run that crosses into the next
tick; t=$EPOCHREALTIME; touch -d "@$t" "$TMP/seen.looked"; tick; mkdir "$D/fresh"; : > "$D/fresh/a"; was=$(stat -c %.9Y "$D/fresh/a"); looks
is "...nor one made in the second of the last look" "$was" "$(stat -c %.9Y "$D/fresh/a")"
tick; cp -rp "$D/met" "$TMP/kept"; tick; now=$EPOCHREALTIME; : > "$D/met/c"; at_once "$now"; was=$(stat -c %.9Y "$D/met/a")
rm -r "$D/met"; mv "$TMP/kept" "$D/met"; : > "$D/met/d"; looks
is "...and one moved in after that look is told" moved "$([ "$was" = "$(stat -c %.9Y "$D/met/a")" ] || echo moved)"
# a mode changed within a second of the writing: the times are told, since a build between the two passed the second on a busy machine
for _ in $(seq 20); do
  : > "$D/mode"; us=$((${EPOCHREALTIME/[.,]/} - 100000)); touch -d "@$((us / 1000000)).$(printf %06d $((us % 1000000)))" "$D/mode"
  ! stat -c '%.9Y %.9Z' "$D/mode" | awk '{ exit !($2 - $1 < 0.9) }' || break
done
: > "$TMP/wrote"; us=$((us + 50000)); touch -d "@$((us / 1000000)).$(printf %06d $((us % 1000000)))" "$TMP/wrote"; was=$(stat -c %.9Y "$D/mode")
sources_moved "$TMP" "$TMP/wrote" "$D/mode"; is "a mode changed within a second of the writing: not moved, its time left" "1 $was" "$? $(stat -c %.9Y "$D/mode")"
# many paths newer than the build are one answer, told in as few steps as one (S1933): a tree stamped before its sources read each of 6,081
mkdir -p "$TMP/many"; : > "$TMP/early"; touch -d '1 hour ago' "$TMP/early"; : > "$TMP/early.looked"
steps() { ( exec 7> "$TMP/trace"; BASH_XTRACEFD=7; set -x; sources_moved "$TMP" "$TMP/early" "$TMP/many"; set +x ); wc -l < "$TMP/trace"; }
: > "$TMP/many/1"; tick; : > "$TMP/early.looked"; one=$(steps)
for i in $(seq 2 300); do : > "$TMP/many/$i"; done; tick; : > "$TMP/early.looked"
is "300 newer paths: told in the steps of one" "$one" "$(steps)"
sources_moved "$TMP" "$TMP/early" "$TMP/many"; is "...and told moved" 0 $?

# 4. the tool store: a source edited and put back while the compile ran is seen
. "$ROOT/scripts/hooks/lib/tool-store.sh"
declare -A STORE_LISTS=([b]=$'rust/gate/src/main.rs\nrust/guard/src/main.rs'); STORE_TREE=$A STORE_LOOK=$TMP/look
tick; : > "$STORE_LOOK"; is "nothing written since the look" "" "$(tool_store_newer b)"
tick; touch -d '2 hours ago' "$G"; is "put back since the look" rust/guard/src/main.rs "$(tool_store_newer b)"
tick; : > "$STORE_LOOK"; mv "$A/rust/guard" "$TMP/away"; mv "$TMP/away" "$A/rust/guard"; is "its directory away and back" rust/guard "$(tool_store_newer b)"
[ "$FAILED" -eq 0 ] && echo "$(basename "$0"): all passed"
exit "$FAILED"
