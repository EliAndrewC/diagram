#!/usr/bin/env bash
# test-karo-gate.19.sh - the nineteenth shard of karo-gate.sh's suite: A MEASUREMENT OF AN OLDER TOOL COMPILES NOTHING (the GM, 2026-12-24;
# scripts/hooks/lib/tool-source.sh's `kept-at`, scripts/gates/callgrind.sh). A scratch checkout whose commits change the gate, a comment,
# a note and the gate again, two of them with a kept build; a trap stands for cargo, and a fake valgrind runs the program it is given.
# PROCESS: HOOK_AND_GUARD_BRANCH.guard_from_develop
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi; }
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
for v in $(compgen -e | grep '^KARO_'); do unset "$v"; done
M="$TMP/main" TOOLS="$TMP/tools"; mkdir -p "$M"/rust/{gate,guard}/src "$M/scripts/hooks" "$M/scripts/gates" "$M/.cargo" "$TMP/bin"
cp -r "$ROOT/scripts/hooks/lib" "$M/scripts/hooks/"; cp "$ROOT/scripts/gates/callgrind.sh" "$M/scripts/gates/"
: > "$M/rust/Cargo.toml"; : > "$M/rust/Cargo.lock"; : > "$M/.cargo/config.toml"; echo 'fn g() {}' > "$M/rust/guard/src/lib.rs"
git init -q -b main "$M"
n=0
# commit <file> <text>: the file written and committed an hour after the last one; SHA, the commit
commit() { n=$((n + 1)); echo "$2" > "$M/$1"; git -C "$M" add -A; GIT_COMMITTER_DATE="2026-12-24T0$n:00:00Z" git -C "$M" commit -qm "$n"; SHA=$(git -C "$M" rev-parse HEAD); }
# keep <sha>: a kept build of it, each program naming its commit
keep() {
  mkdir -p "$TOOLS/good.$1"; echo "$1" > "$TOOLS/good.$1/commit"; echo "$M" > "$TOOLS/good.$1/clone"; echo rust/gate/src/lib.rs > "$TOOLS/good.$1/compiled"
  for b in karo-gate karo-guard karo-rust; do printf '#!/usr/bin/env bash\necho "%s %s $*"\n' "$b" "$1" > "$TOOLS/good.$1/$b"; chmod +x "$TOOLS/good.$1/$b"; done
}
commit rust/gate/src/lib.rs 'fn a() {}'; one=$SHA
commit rust/gate/src/lib.rs $'// said\nfn a() {}'; comment=$SHA
commit note.md x; note=$SHA
commit rust/gate/src/lib.rs 'fn b() {}'; other=$SHA
commit rust/gate/src/lib.rs 'fn c() {}'; last=$SHA
export KARO_TOOLS_DIR="$TOOLS" KARO_TOOLS_CARGO="$TMP/bin/cargo"
printf '#!/usr/bin/env bash\ntouch "%s/cargo-ran"\nexit 1\n' "$TMP" > "$TMP/bin/cargo"; chmod +x "$TMP/bin/cargo"
at() { bash "$M/scripts/hooks/lib/tool-source.sh" kept-at "$M" "$@" 2>&1; }

mkdir -p "$TOOLS"
is "no build kept: said, exit 1" "l7r-tools: no kept karo-gate holds the tool sources of ${one:0:10}, and none is compiled for a measurement; no build is kept in $TOOLS 1" "$(at karo-gate "$one") $(at karo-gate "$one" > /dev/null; echo $?)"
keep "$one"; keep "$last"
is "the commit's own build" "$TOOLS/good.$one/karo-gate" "$(at karo-gate "$one")"
is "a comment moved: the kept build of the same program" "$TOOLS/good.$one/karo-gate" "$(at karo-gate "$comment")"
is "a commit of no tool source after it: the same" "$TOOLS/good.$one/karo-gate" "$(at karo-gate "$note")"
is "the gate changed: none, the nearest named" "l7r-tools: no kept karo-gate holds the tool sources of ${other:0:10}, and none is compiled for a measurement; the nearest kept is ${last:0:10} (2026-12-24T05:00:00Z): name that commit" "$(at karo-gate "$other")"
case $(at karo-guard "$other") in "$TOOLS"/good.*/karo-guard) got=kept ;; *) got=none ;; esac
is "the guard, whose own sources stood still: kept" kept "$got"
is "a word that names no commit" "l7r-tools: nope names no commit of $M" "$(at karo-gate nope)"

# make callgrind: the before by REF=, the after by BIN=, a refusal where neither or both are given
cat > "$TMP/bin/valgrind" <<'EOF'
#!/usr/bin/env bash
for a; do shift; case $a in --callgrind-out-file=*) printf 'summary: 42\n' > "${a#*=}" ;; --*) ;; *) exec "$a" "$@" ;; esac; done
EOF
printf '#!/usr/bin/env bash\necho annotated\n' > "$TMP/bin/callgrind_annotate"; chmod +x "$TMP/bin/"*
grind() { (cd "$M" && env PATH="$TMP/bin:$PATH" CMD="measure x" SLUG=s FOR=A_DECISION "$@" bash scripts/gates/callgrind.sh 2>&1); }
day=$(date -u +%F); mkdir -p "$M/docs/process/A_DECISION" "$M/specs/closed/features/451-x" "$M/specs/open/standalone-tasks"
out=$(grind REF="$comment")
is "REF=: the kept build of it is run" "ref: $comment|instructions (Ir): 42" "$(sed -n 1p <<< "${out#*callgrind$'\n'}")|$(grep '^instructions' <<< "$out")"
is "...and its output kept" "karo-gate $one measure x" "$(zcat "$M/docs/process/A_DECISION/measurements/$day/callgrind-s/${comment:0:10}/stdout.txt.gz")"
printf '#!/usr/bin/env bash\necho "after $*"\n' > "$TMP/after"; chmod +x "$TMP/after"; d=bin-$(sha256sum < "$TMP/after" | cut -c1-10)
is "BIN=: that program, under its digest" "binary: $TMP/after|after measure x" "$(grind BIN="$TMP/after" | grep '^binary')|$(zcat "$M/docs/process/A_DECISION/measurements/$day/callgrind-s/$d/stdout.txt.gz")"
grind BIN="$TMP/after" FOR=F451 > /dev/null; grind BIN="$TMP/after" FOR=S9 > /dev/null
is "FOR= a feature or a standalone task: saved there" "run.txt run.txt" "$(cd "$M" && for h in closed/features/451-x open/standalone-tasks; do basename "specs/$h/measurements/$day/callgrind-s/$d/run.txt"; [ -f "specs/$h/measurements/$day/callgrind-s/$d/run.txt" ] || echo missing; done | xargs)"
is "no FOR=: refused" 1 "$(grind BIN="$TMP/after" FOR= | grep -c 'no FOR - ')"
is "FOR= that names nothing: refused" 2 "$( (grind BIN="$TMP/after" FOR=F452; grind BIN="$TMP/after" FOR=GONE) | grep -c 'names no process decision')"
is "a commit with no build kept: stopped, the nearest named" 2 "$(grind REF="$other" | grep -c "the nearest kept is ${last:0:10}\|nothing run for REF=$other (above); it compiles none")"
is "...exit 2" 2 "$(grind REF="$other" > /dev/null; echo $?)"
is "neither: refused" 1 "$(grind | grep -c 'no REF and no BIN')"
is "both: refused" 1 "$(grind REF="$one" BIN="$TMP/after" | grep -c 'REF and BIN both')"
is "BIN names no program: refused" 1 "$(grind BIN="$M" | grep -c 'is no program')"
is "no cargo ran" no "$([ -e "$TMP/cargo-ran" ] && echo yes || echo no)"
[ "$FAILED" -eq 0 ] && echo "$(basename "$0"): all passed"
exit "$FAILED"
