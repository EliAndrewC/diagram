#!/usr/bin/env bash
# test-main-tree-hooks.sh - prove main-tree-hooks.sh MOVES a write that would land in the mirror to the
# session's tree, REFUSES one that names the mirror, and leaves everything else alone.
# (GUARD_EDIT_OK: feature 204 - the verdict changed shape; the 2026-08-30 incidents are rewrites now, and
# the suite replays the 173-command corpus the rework was measured on.)
#
# THREE DIRECTIONS. (1) The rewrites: every shape feature 169/170 refused because the write would have
# landed in main THROUGH THE SHELL - both real incidents, a write while standing in main, a cd deeper
# into main - is rewritten into the tree and the rewritten command is itself clean. (2) The refusals
# that remain: a write that NAMES main, an unresolvable or missing tree, a shape that cannot be
# rebuilt. (3) The correct work the old guard refused: the corpus, replayed, with ZERO refusals.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# feature 449 T010: the guard is Rust - the link `main-tree-hooks.sh` beside this suite runs `l7r-guard --only main-tree-hooks`
HOOK="$HERE/main-tree-hooks.sh"
PASS=0; FAIL=0
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
export GUARD_LOG_DIR="$T/guard-log"
# The resolver's sessions-json fallback reads $HOME; the suite must never resolve a REAL session.
export HOME="$T/home"; mkdir -p "$HOME"

# A fake mirror in the new shape (476 T62): the main checkout, the coordinator's tree under its .worktrees/, the pool's registry
# naming it - so the guard's own derivation (the layout resolver's main checkout, 463 T011) is exercised rather than stubbed, and
# every session's tree is the registry's coordinator, which the session's resolver (`l7r_base::session`, D3) reads first. A session
# with no id is the one whose tree cannot be resolved.
MAIN=$T/diagram
git init -q "$MAIN"; git -C "$MAIN" config user.email t@t; git -C "$MAIN" config user.name t
echo a > "$MAIN/f"; mkdir -p "$MAIN/specs"; git -C "$MAIN" add f; git -C "$MAIN" commit -qm a
printf '.worktrees/\n' >> "$MAIN/.git/info/exclude"
WORKER=$MAIN/.worktrees/coordinator
git -C "$MAIN" worktree add -q --detach "$WORKER"
registry() { printf '{"trees": [{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": ""}]}\n' "$1" > "$MAIN/.git/builder-pool.json"; }
registry "$WORKER"

SID=t
run() { # run <cwd> <command> -> RC, and OUT (stdout+stderr: the hook JSON on a rewrite, the refusal on a block)
  OUT=$(cd "$1" && printf '{"session_id":"%s","cwd":"%s","tool_name":"Bash","transcript_path":"%s/none.jsonl","tool_input":{"command":%s}}' \
        "$SID" "$1" "$T" "$(jq -nc '$ARGS.positional[0]' --args -- "$2")" | "$HOOK" pretool 2>&1); RC=$?
}
check() { if [ "$2" = "$3" ]; then printf 'ok    %s (rc=%s)\n' "$1" "$3"; PASS=$((PASS+1));
          else printf 'FAIL  %s (expected rc=%s, got rc=%s)\n      out: %s\n' "$1" "$2" "$3" "$OUT"; FAIL=$((FAIL+1)); fi; }
rewritten() { # rewritten <label> <substring the rewritten command must carry>
  local got; got=$(printf '%s' "$OUT" | jq -r '.["hookSpecificOutput"]["updatedInput"]["command"]' 2>/dev/null)
  case "$got" in *"$2"*) printf 'ok    %s\n' "$1"; PASS=$((PASS+1));;
    *) printf 'FAIL  %s\n      rewritten to: %s\n      out: %s\n' "$1" "$got" "$OUT"; FAIL=$((FAIL+1));; esac
  REWRITTEN=$got
}
untouched() { # untouched <label> - allowed, and NOT rewritten
  case "$OUT" in *updatedInput*) printf 'FAIL  %s - rewrote a command it should have left alone: %s\n' "$1" "$OUT"; FAIL=$((FAIL+1));;
    *) printf 'ok    %s\n' "$1"; PASS=$((PASS+1));; esac
}
says() { case "$OUT" in *"$2"*) printf 'ok    %s\n' "$1"; PASS=$((PASS+1));; *) printf 'FAIL  %s - text lacks: %s\n      out: %s\n' "$1" "$2" "$OUT"; FAIL=$((FAIL+1));; esac; }

echo "--- 1. a write that would land in the mirror THROUGH THE SHELL is moved to the tree ---"
# --- section 1
# Asserts SESSION_WRITES_IN_OWN_TREE.write_moved.
# Asserts SESSION_WRITES_IN_OWN_TREE.program_judged.
# THE TWO REAL INCIDENTS OF 2026-08-30, in the shape they actually took - refused by 169, rewritten now.
run "$WORKER" "cd $MAIN && git add -A && git commit -m 'work'"
check "the 166 incident: cd into the mirror, then add and commit -> rewritten (rc 0)" 0 "$RC"
rewritten "  ...the cd now names the tree" "cd $WORKER && git add -A && git commit -m 'work'"
says "  ...and the context says the command cd'd into the mirror" "cd'd into $MAIN"
run "$WORKER" "cd $MAIN; echo x > specs/163/request.md"
check "the 163 incident: cd into the mirror, then a redirect into a file -> rewritten" 0 "$RC"
rewritten "  ...the cd now names the tree, the rest untouched" "cd $WORKER; echo x > specs/163/request.md"
run "$WORKER" "cd $MAIN && sed -i 's/a/b/' f";       check "cd into the mirror, then sed -i -> rewritten" 0 "$RC"
run "$WORKER" "cd $MAIN && make done";               check "cd into the mirror, then make -> rewritten" 0 "$RC"
rewritten "  ...to make in the tree" "cd $WORKER && make done"
run "$WORKER" "( cd $MAIN && echo x > f )";          check "the subshell form into the mirror -> rewritten" 0 "$RC"
rewritten "  ...inside the subshell" "( cd $WORKER && echo x > f )"
# GUARD_EDIT_OK: 2026-10-17 - a write target a variable builds, standing in the mirror: refused with its segment, never a traceback
run "$WORKER" "cd $MAIN && for n in a; do echo x > /tmp/mt-\$n.json; done"
case "$OUT" in *Traceback*) printf 'FAIL  %s\n      out: %s\n' "an unresolvable target in the mirror crashed the refusal" "$OUT"; FAIL=$((FAIL+1));; *) printf 'ok    %s\n' "an unresolvable target in the mirror is answered without a traceback"; PASS=$((PASS+1));; esac
run "$WORKER" "cd $MAIN/specs && echo x > f";        check "cd DEEPER into the mirror -> rewritten" 0 "$RC"
rewritten "  ...to the same subdirectory of the tree" "cd $WORKER/specs && echo x > f"

# THE SHAPE THAT ACTUALLY HAPPENED 146 TIMES: the shell already standing in the mirror, no cd at all.
run "$MAIN" "git add -A && git commit -m work"
check "STANDING in the mirror, a commit -> rewritten" 0 "$RC"
rewritten "  ...with cd <tree> prepended" "cd $WORKER && git add -A && git commit -m work"
says "  ...and the context names the real cause: the shell was standing in the mirror" "shell was standing in $MAIN"
says "  ...and gives the read route" "git -C $MAIN <read>"
run "$MAIN" "echo x > notes.md";                     check "standing in the mirror, a relative redirect -> rewritten" 0 "$RC"
run "$MAIN/specs" "echo x > f";                      check "standing in a SUBDIRECTORY of the mirror -> rewritten" 0 "$RC"
rewritten "  ...to the same subdirectory of the tree" "cd $WORKER/specs && echo x > f"
run "$MAIN" "python3 -c \"open('o.txt','w').write('x')\""; check "standing in the mirror, a python3 -c that writes (spec D5) -> rewritten, free" 0 "$RC"
rewritten "  ...into the tree" "cd $WORKER && python3 -c"
# 451 T31: D5 restated - a python3 -c shown to only read is no write, so with no tree to move it to it is not refused
SID=
run "$MAIN" "SP=/tmp/sp; python3 -c \"data = open('\$SP/x.html','rb').read(); print(len(data))\""
check "standing in the mirror, no tree resolvable (no session id), a python3 -c that only READS -> allowed (451 T31)" 0 "$RC"; untouched "  ...untouched"
run "$MAIN" "python3 -c \"open('o.txt','w').write('x')\""; check "  ...and the same with one that WRITES -> refused" 2 "$RC"
run "$MAIN" "python3 -c 'print(1)' | tee out.txt";  check "  ...and a read piped into tee -> refused" 2 "$RC"
SID=t
run "$MAIN" "cd \$UNSET && git commit -am x";        check "standing in the mirror, cd through an UNSET variable (D6: unknown resolves toward main) -> rewritten" 0 "$RC"
run "$MAIN" "grep -rn MAIN_TREE_OK scripts/ && git commit -am x"
check "the escape token merely GREPPED for -> not an escape; rewritten like any other" 0 "$RC"
rewritten "  ...into the coordinator's tree" "cd $WORKER && grep -rn MAIN_TREE_OK"

# THE REWRITE IS CLEAN: fed back through the guard from the same cwd, it is allowed untouched.
run "$MAIN" "git add -A && git commit -m work"; rewritten "  (rewrite to re-judge)" "cd $WORKER"
run "$MAIN" "$REWRITTEN";                            check "the rewritten command, re-judged from the mirror -> allowed" 0 "$RC"
untouched "  ...and not rewritten again"

echo "--- 2. what is still refused, and the refusal names the ACTUAL cause ---"
# --- section 2
# Asserts SESSION_WRITES_IN_OWN_TREE.named_refused.
# Asserts SESSION_WRITES_IN_OWN_TREE.unmovable_refused.
# Asserts SESSION_WRITES_IN_OWN_TREE.unknown_last_known.
# Asserts SESSION_WRITES_IN_OWN_TREE.git_forms_read.
run "$WORKER" "git -C $MAIN commit -am x";           check "a write that NAMES the mirror (git -C) -> refused" 2 "$RC"
says "  ...as 'names a path inside the mirror'" "names a path inside the mirror"
run "$WORKER" "git -C $MAIN branch -r --contains abc123"; check "git branch LISTING (-r --contains) names the mirror -> allowed (a read; 447 was refused one)" 0 "$RC"
run "$WORKER" "git -C $MAIN branch -D old";          check "git branch -D names the mirror -> refused" 2 "$RC"
run "$WORKER" "git -C $MAIN branch newname";         check "git branch <name> (creates one) names the mirror -> refused" 2 "$RC"
run "$WORKER" "echo x > $MAIN/notes.md";             check "a redirect that names the mirror -> refused" 2 "$RC"
run "$MAIN" "sed -i 's/a/b/' $MAIN/f";               check "sed -i on a path inside the mirror -> refused" 2 "$RC"
run "$WORKER" "cd $MAIN && git commit -am x  # MAIN_TREE_OK"
check "an escape with NO reason -> refused (feature 170)" 2 "$RC"
# an Edit or Write call names its file: refused by that path from any directory, and a tree's file or a page session's record passes
edit() { OUT=$(cd "$1" && jq -nc --arg s "$SID" --arg f "$2" '{session_id: $s, tool_name: "Edit", tool_input: {file_path: $f, old_string: "a", new_string: "b"}}' | "$HOOK" pretool 2>&1); RC=$?; }
edit "$WORKER" "$MAIN/f";                            check "an Edit that names a file of the mirror -> refused" 2 "$RC"
says "  ...naming the same file in the tree" "Edit it in your tree: $WORKER/f"
edit "$WORKER" "$WORKER/f";                          check "an Edit of the tree's own file -> allowed" 0 "$RC"
edit "$WORKER" "$MAIN/.git/page-sessions/s/continue.md"; check "an Edit of a page session's record -> allowed" 0 "$RC"
SID=
run "$MAIN" "git commit -am x";                      check "standing in the mirror, a session whose tree cannot be resolved (no id) -> refused" 2 "$RC"
says "  ...saying so" "cannot be resolved"
# 451 T79's plan review: five writes of the mirror its first round let through - a variable no one assigns, a loop's literal
# values, a substitution the walk cannot run (spec 204 D6's bypass moved to a write word) - refused standing in it with no
# tree, and moved to the coordinator's tree with one
for probe in 'echo x > $n.txt' 'for i in 1 2; do echo x > $i.txt; done' 'for f in a.txt b.txt; do echo x > $f; done' \
  'F=$(ls | head -1); sed -i s/a/b/ $F' 'R=$(git rev-parse --show-toplevel); echo x > $R/f'; do
  SID=; run "$MAIN" "$probe"; check "T79's probe standing in the mirror, no tree: $probe -> refused" 2 "$RC"
  SID=t; run "$MAIN" "$probe"; rewritten "  ...and with a tree, moved to it" "$WORKER"
done
# the registry naming a coordinator's tree that does not stand (removed under it): refused, naming the tree
registry "$MAIN/.worktrees/gone"
run "$MAIN" "git commit -am x";                      check "a registered tree that does not exist -> refused" 2 "$RC"
says "  ...naming the tree" "$MAIN/.worktrees/gone"
registry "$WORKER"
run "$MAIN" "f() { echo hi; }; git commit -am x";    check "a command opening with a function definition (cd && would be a syntax error) -> refused" 2 "$RC"
says "  ...as a shape that could not be rewritten" "could not be rewritten"
case "$OUT" in *"git -C $MAIN"*) printf 'ok    every refusal still gives the git -C read route\n'; PASS=$((PASS+1));;
  *) printf 'FAIL  the refusal does not give the route\n'; FAIL=$((FAIL+1));; esac

echo "--- 3. correct work is untouched (the half that decides whether this guard survives) ---"
# --- section 3
# Asserts SESSION_WRITES_IN_OWN_TREE.landing_judged.
# Asserts SESSION_WRITES_IN_OWN_TREE.reads_unheld.
run "$WORKER" "cd $MAIN && git log --oneline -5";    check "a READ in the mirror after a cd -> allowed" 0 "$RC"; untouched "  ...untouched"
run "$WORKER" "cd $MAIN && git status --short";      check "git status in the mirror -> allowed" 0 "$RC"
run "$WORKER" "git -C $MAIN log --oneline -1";       check "git -C read, no cd at all -> allowed" 0 "$RC"
run "$WORKER" "cd $WORKER && git commit -am work";   check "a commit in the coordinator's TREE under the mirror -> allowed" 0 "$RC"; untouched "  ...untouched"
run "$WORKER" "( cd $WORKER && make quick )";        check "the documented subshell form in the tree -> allowed" 0 "$RC"
run "$WORKER" "git commit -am work";                 check "an ordinary commit with no cd -> allowed" 0 "$RC"
run "$WORKER" "cd \$UNSET && git commit -am x";      check "cd through an unset variable FROM THE TREE -> allowed (D6 only pulls toward main)" 0 "$RC"
run "$MAIN" "( cd $WORKER && git commit -am work )"; check "STANDING IN MAIN, the subshell form into the tree -> allowed" 0 "$RC"
run "$MAIN" "( cd $WORKER && echo x > f )";          check "standing in main, subshell into the tree, then a redirect -> allowed" 0 "$RC"
run "$MAIN" "cd $WORKER && git commit -am work";     check "standing in main, but cd INTO THE TREE first -> allowed" 0 "$RC"
run "$MAIN" "cd /tmp && echo x > f";                 check "standing in main, cd right out of the tree -> allowed" 0 "$RC"
run "$MAIN" "git log --oneline -5";                  check "a READ while standing in the mirror -> allowed" 0 "$RC"
run "$MAIN" "git status --short";                    check "git status while standing in the mirror -> allowed" 0 "$RC"
run "$MAIN" "grep -h X /tmp/f 2>/dev/null";          check "a read with 2>/dev/null while standing in main -> allowed" 0 "$RC"
run "$MAIN" "git log --oneline 2>&1 | head -3";      check "a read with 2>&1 -> allowed" 0 "$RC"
# THE 146: the shell in the mirror, the write somewhere else. Every one of these was refused by 170.
run "$MAIN" "git log > /tmp/out";                    check "standing in main, a redirect to /tmp -> allowed (the write lands in /tmp)" 0 "$RC"; untouched "  ...untouched"
run "$MAIN" "$(printf "cat > /tmp/x.py <<'PY'\nprint(1)\nPY")"
check "standing in main, a heredoc into /tmp -> allowed" 0 "$RC"
run "$MAIN" "C=$WORKER; git -C \$C rm -q f";        check "standing in main, git -C through a variable assigned in the command -> allowed" 0 "$RC"
run "$MAIN" "R=$WORKER; cd \$R && git add -A && git commit -q -m x"
check "standing in main, cd through a variable naming the tree -> allowed" 0 "$RC"; untouched "  ...untouched"
run "$MAIN" "S=/tmp; ( cd \$S && cat > m.py <<'PY'
import x
PY
)";                                                  check "standing in main, subshell through a variable into /tmp with a heredoc -> allowed" 0 "$RC"
run "$MAIN" "SP=/tmp/claude-1000/-diagram/abc/scratchpad; cat > \$SP/phases.py <<'PY'
import boto3
PY";                                                 check "the commonest corpus shape (a scratchpad path that CONTAINS '-diagram') -> allowed" 0 "$RC"
run "$MAIN" "cp $MAIN/f /tmp/";                      check "copying FROM the mirror is a read -> allowed" 0 "$RC"
run "$MAIN" "mkdir -p /tmp/x/y && touch /tmp/x/y/z"; check "mkdir and touch under /tmp -> allowed" 0 "$RC"
run "$MAIN" "$(printf "python3 - <<'PY'\nprint(1)\nPY")"
check "a python heredoc that only reads, standing in main -> allowed (451 T42: its body judged a read)" 0 "$RC"
run "$MAIN" "$(printf "python3 - <<'PY'\nimport pathlib\npathlib.Path('o.txt').write_text('x')\nPY")"
check "  ...and one whose body WRITES -> rewritten, free (451 T42)" 0 "$RC"; rewritten "  ...into the tree" "cd $WORKER && python3 -"
run "$MAIN" "curl -s https://example.org -o /tmp/page.html"; check "curl -o into /tmp -> allowed" 0 "$RC"

echo "--- 4. a MENTION is not an invocation; the escape is ---"
# --- section 4
# Asserts SESSION_WRITES_IN_OWN_TREE.escape_reasoned.
# Asserts SESSION_WRITES_IN_OWN_TREE.landing_judged.
run "$WORKER" "git commit -m 'never cd $MAIN && git commit - name the tree instead'"
check "the pattern quoted inside a commit message -> allowed" 0 "$RC"; untouched "  ...untouched"
run "$WORKER" "$(printf 'python3 - <<PY\ntext = "cd %s && git commit"\nPY' "$MAIN")"
check "the pattern inside a heredoc body -> allowed" 0 "$RC"
run "$WORKER" "cd $MAIN && git commit -am x  # MAIN_TREE_OK: render-sync, by hand, GM asked"
check "a real escape -> allowed, and NOT rewritten (the session said what it meant)" 0 "$RC"; untouched "  ...untouched"
run "$MAIN" "git commit -am x  # MAIN_TREE_OK: render-sync by hand"
check "standing in the mirror, escaped WITH a reason -> allowed" 0 "$RC"; untouched "  ...untouched"

echo "--- 5. THE CORPUS: every command the old guard refused, replayed with its recorded cwd ---"
# --- section 5
# Asserts SESSION_WRITES_IN_OWN_TREE.corpus_replayed.
# /diagram in the recorded cwd and commands becomes the fake mirror; session "t" resolves to the
# coordinator's tree (the registry's). The expected split is stated in the fixture and asserted exactly - a change in the
# judge that moves a single command between allow and rewrite fails here and says which.
# the rows side by side (feature 383 amendment 4, plan D28): each is one call of the hook on its own payload, sharing nothing but the fixture it only reads, and a wrong one is still reported in row order
RD="$T/replay"; mkdir -p "$RD"; FX="$HERE/fixtures/main-tree-refusals-2026-09.json"
# /diagram as a path ROOT only: `l7r/diagram/x.py` and the recorded commands' old skill path are relative paths that merely CONTAIN it
jq -c --arg main "$MAIN" --arg t "$T" 'def swap: gsub("(?<![\\w./-])/diagram(?=/|[\\s\"\\x27;&|):]|$)"; $main);
  .rows[] | {want: .verdict, ts: .ts, cwd: (.cwd | swap), cmd: (.command | swap)} | . + {payload: ({"session_id": "t", "cwd": .cwd, "tool_name": "Bash", "transcript_path": ($t + "/none.jsonl"), "tool_input": {"command": .cmd}} | tojson)}' "$FX" > "$RD/rows"
jq -r .cwd "$RD/rows" | sort -u | while IFS= read -r d; do mkdir -p "$d"; done  # the recorded cwd must EXIST: the resolver derives the mirror from it through git
judge_row() { local row out rc v; row=$(sed -n "$1p" "$RD/rows"); out=$(cd "$MAIN" && jq -r .payload <<<"$row" | "$HOOK" pretool 2>/dev/null); rc=$?
  case "$rc" in 2) v=refused ;; 0) case "$out" in *updatedInput*) v=rewrote ;; *) v=allowed ;; esac ;; *) v=rc$rc ;; esac; printf '%s\n' "$v" > "$RD/$1.v"; }
export -f judge_row; export RD HOOK MAIN
ROWS=$(wc -l < "$RD/rows"); seq 1 "$ROWS" | xargs -P8 -I{} bash -c 'judge_row {}'
for n in $(seq 1 "$ROWS"); do cat "$RD/$n.v"; done > "$RD/verdicts"
GOT=$(jq -Rsc 'split("\n") | map(select(length > 0)) | group_by(.) | map({(.[0]): length}) | add' "$RD/verdicts"); WANT=$(jq -c .expected "$FX")
WRONG=$(paste "$RD/verdicts" <(jq -r '[.want, .ts, (.cmd | .[0:100] | tojson)] | @tsv' "$RD/rows") | awk -F'\t' '$1 != $2 { print "row " (NR - 1) " (" $3 "): expected " $2 ", got " $1 ": " $4 }')
if [ -z "$WRONG" ] && jq -ne --argjson g "$GOT" --argjson w "$WANT" '$g == $w and (($g.refused // 0) == 0)' >/dev/null; then
  printf 'ok    the corpus: %s commands -> %s (expected %s)\n' "$ROWS" "$GOT" "$WANT"; PASS=$((PASS+1))
else
  printf 'FAIL  the corpus: %s commands -> %s (expected %s)\n' "$ROWS" "$GOT" "$WANT"; printf '%s\n' "$WRONG" | head -8 | sed 's/^/      /'; FAIL=$((FAIL+1))
fi

echo "--- 6. it records, with a rule slug and the fields an audit needs (features 168 and 204) ---"
# --- section 6
# Asserts SESSION_WRITES_IN_OWN_TREE.named_refused.
# the entry inspected is the one section 2's FIRST refusal wrote (git -C the mirror, from the coordinator's tree): section 2 writes three named-main entries and the glob's order is the filesystem's (feature 211)
rules=$(jq -rs --arg w "$WORKER" '(map("(" + ("\u0027" + .event + "\u0027, \u0027" + (.rule // "None") + "\u0027") + ")") | join(" ")), (map(select(.rule == "named-main" and ((.command // "") | startswith("git -C ")))) | .[0] | "FIELDS \(.session) \(.session_name) \(if .cwd == $w then "True" else "False" end) \(.tool) \(if (.command | length) > 0 then "True" else "False" end) \(.context.verdict)")' "$GUARD_LOG_DIR"/*.json 2>/dev/null)
for want in "'rewrote', 'moved-to-clone'" "'blocked', 'named-main'" "'blocked', 'clone-unresolved'" "'blocked', 'clone-missing'" "'blocked', 'shape'" "'escaped', 'main-tree-ok'" "'blocked', 'MAIN_TREE_OK-no-reason'"; do
  case "$rules" in *"($want)"*) printf 'ok    records (%s)\n' "$want"; PASS=$((PASS+1));;
    *) printf 'FAIL  did not record (%s): %s\n' "$want" "$rules"; FAIL=$((FAIL+1));; esac
done
case "$rules" in *"FIELDS t coordinator True Bash True refuse"*) printf 'ok    an entry carries session, session_name (the name of the tree the registry names), cwd, tool, command and the verdict\n'; PASS=$((PASS+1));;
  *) printf 'FAIL  the entry fields: %s\n' "$rules"; FAIL=$((FAIL+1));; esac

echo "-----"
printf 'test-main-tree-hooks: passed %s, failed %s\n' "$PASS" "$FAIL"
[ "$FAIL" = 0 ] || exit 1
