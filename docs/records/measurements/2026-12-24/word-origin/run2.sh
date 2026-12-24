cd /diagram/.worktrees/pickaxe; M="python3 /tmp/pickaxe-m/m.py"
$M msg-1 git log --format='%h %as %s' -F --grep=RESET_BOUND
$M msg-2 git log --format='%h %as %s' -F --grep=RESET_BOUND
$M tree1-1 git grep --threads=1 -lF -e RESET_BOUND HEAD
$M tree1-2 git grep --threads=1 -lF -e RESET_BOUND HEAD
