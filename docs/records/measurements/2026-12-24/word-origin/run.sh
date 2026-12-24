cd /diagram/.worktrees/pickaxe
M="python3 /tmp/pickaxe-m/m.py"; F=$(git grep -lF RESET_BOUND)
$M treegrep-1 git grep -lF RESET_BOUND HEAD
$M treegrep-2 git grep -lF RESET_BOUND HEAD
$M blame-1 git blame -s -- rust/gate/crates/pages/src/runner/retry.rs
$M blame-2 git blame -s -- rust/gate/crates/pages/src/runner/retry.rs
L=$(grep -n RESET_BOUND rust/gate/crates/pages/src/runner/retry.rs | head -1 | cut -d: -f1)
$M logL-1 git log --format='%h %as %s' -s -L$L,$L:rust/gate/crates/pages/src/runner/retry.rs
$M logL-2 git log --format='%h %as %s' -s -L$L,$L:rust/gate/crates/pages/src/runner/retry.rs
git clone -q --shared --no-checkout /diagram/.git /tmp/pickaxe-m/clone && git -C /tmp/pickaxe-m/clone update-ref --no-deref HEAD $(git rev-parse HEAD)
C="git -C /tmp/pickaxe-m/clone"
$M clone-nofilter-1 $C log --format='%h %as %s' -SRESET_BOUND -- $F
$M clone-nofilter-2 $C log --format='%h %as %s' -SRESET_BOUND -- $F
$M graph-write $C commit-graph write --reachable --changed-paths
ls -l /tmp/pickaxe-m/clone/.git/objects/info
$M filter-1 $C log --format='%h %as %s' -SRESET_BOUND -- $F
$M filter-2 $C log --format='%h %as %s' -SRESET_BOUND -- $F
$M asrun-1 git log --format='%h %ad %s' --date=short -SRESET_BOUND -- .
$M asrun-2 git log --format='%h %ad %s' --date=short -SRESET_BOUND -- .
echo FINISHED
