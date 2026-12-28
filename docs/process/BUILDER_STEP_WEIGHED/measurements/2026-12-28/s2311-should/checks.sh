#!/usr/bin/env bash
# Processor seconds of each check of `make builder-checks` that can be run by hand, as its recipe asks it: three runs each, in this tree.
g=scripts/gates/l7r-gate.sh; b=$(git merge-base HEAD develop); export L7R_DELTA_BASE=$b L7R_GATE_KEPT_SAID=1
R=$(L7R_GATE_PRINT_FRESH=1 L7R_GATE_AS_BUILT=1 $g rust); H=$(L7R_GATE_PRINT_FRESH=1 L7R_GATE_AS_BUILT=1 $g check)
TIMEFORMAT='  %R clock %U user %S sys'
t() { echo "$*" | sed 's/^env [^ ]* [^ ]* //'; for i in 1 2 3; do time "$@" > /dev/null 2>&1; done; }
echo "load $(cut -d' ' -f1-3 /proc/loadavg); $(git status --short | wc -l) paths changed"
t git status --porcelain; t git diff --name-only "$b"; t $g --version
for a in "rust base" "rust comments --base $b" "rust format --changed --crate rust/gate/crates/pace"; do t env L7R_GATE_AS_BUILT="$R" $g $a; done
for a in "check spec-lint --touched ." "check md-size --base $b" "check comment-form --delta ." "check feature-sets --delta ." "check process-idents --delta ."; do t env L7R_GATE_AS_BUILT="$H" $g $a; done
t scripts/gates/builder-green.sh tree; t scripts/gates/meets-staging.sh ask; t make switches; t make plan-section T=S2311; t make builder-next
