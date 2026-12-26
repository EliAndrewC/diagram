# Which of git's own housekeeping keeps the changed-path filters? A scratch repository, the filters written once.
R=$(mktemp -d /tmp/standalone-s1573-keep.XXXX); cd $R; git init -q r; cd r; git config feature.manyFiles true
add(){ for i in $(seq $1); do mkdir -p d$((RANDOM%9)); echo $RANDOM$i > d$((RANDOM%9))x$RANDOM; git add -A; git -c gc.auto=0 -c maintenance.auto=false commit -qm c; done; }
has(){ f=$(ls .git/objects/info/commit-graph .git/objects/info/commit-graphs/*.graph 2>/dev/null); [ -z "$f" ] && { echo "$1: no graph"; return; }; for x in $f; do echo "$1: $(basename $x | cut -c1-14) $(grep -ac BIDX $x >/dev/null && grep -aq BIDX $x && echo filters || echo NO-filters) $(stat -c %y $x | cut -c12-23)"; done; echo "   log -- d1 filter use: $(GIT_TRACE2_PERF=1 git log --oneline -- d1 2>&1 | grep -ao 'filter_not_present[^}]*' | cut -c1-120)"; }
add 60; git commit-graph write --reachable; has "written plain"
git commit-graph write --reachable --changed-paths; has "written --changed-paths"
add 20; git commit-graph write --reachable; has "plain write after"
add 20; git gc -q; has "git gc"
add 20; git -c gc.auto=1 gc --auto -q; sleep 1; has "git gc --auto"
add 20; git -c gc.auto=1 maintenance run --auto --quiet; sleep 1; has "maintenance run --auto"
add 20; git maintenance run --task=commit-graph --quiet; has "maintenance commit-graph task"
add 20; git -c fetch.writeCommitGraph=true fetch -q . ; has "fetch.writeCommitGraph"
git commit-graph write --reachable --no-changed-paths; has "--no-changed-paths"
add 5; git gc -q; has "gc after they were taken out"
git config commitGraph.changedPaths true; add 5; git gc -q; has "gc with commitGraph.changedPaths=true"
cd /; rm -rf $R
# the two runs above that did nothing, forced to run
R=$(mktemp -d /tmp/standalone-s1573-keep.XXXX); cd $R; git init -q r; cd r
add(){ for i in $(seq $1); do echo $RANDOM$i > f$RANDOM; git add -A; git -c gc.auto=0 -c maintenance.auto=false commit -qm c; done; }
st(){ x=.git/objects/info/commit-graph; echo "$1: $(grep -aq BIDX $x && echo filters || echo NO-filters) $(stat -c %y $x | cut -c12-23) packs=$(ls .git/objects/pack/*.pack | wc -l) loose=$(git count-objects)"; }
add 40; git gc -q; git commit-graph write --reachable --changed-paths; st "filters written"
sleep 1; add 20; git repack -dq; add 5; git repack -dq; git -c gc.autoPackLimit=1 -c gc.autoDetach=false gc --auto; st "gc --auto that ran"
sleep 1; add 20; git repack -dq; add 5; git repack -dq; git -c gc.autoPackLimit=1 -c maintenance.autoDetach=false -c gc.autoDetach=false maintenance run --auto; st "maintenance run --auto that ran"
cd /; rm -rf $R
