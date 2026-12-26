# S894: how long `git worktree add` took for each paperwork tree still standing (its git directory's birth to its mark's, the mark being
# written as the add returns), and what it holds that `staging` lacks. Usage: trees.py <main checkout>. Read-only.
import glob, os, statistics, subprocess, sys

main = sys.argv[1]
def out(*a):
    return subprocess.run(a, capture_output=True, text=True).stdout
def born(p):
    return float(out('stat', '-c', '%.W', p))
secs = []
print('tree\tadd, s\tsince (UTC)\tuncommitted paths\tcommits staging lacks')
for mark in sorted(glob.glob(main + '/.git/worktrees/*/l7r-paperwork')):
    name = os.path.basename(os.path.dirname(mark))
    tree = f'{main}/.worktrees/{name}'
    s = born(mark) - born(os.path.dirname(mark))
    secs.append(s)
    git = ['git', '--no-optional-locks', '-C', tree]
    dirty = len(out(*git, 'status', '--porcelain').splitlines())
    lacks = sum(l.startswith('+') for l in out(*git, 'cherry', 'staging', 'HEAD').splitlines())
    print(name, round(s, 1), open(mark).read().split('"since":"')[1][:20], dirty, lacks, sep='\t')
print(f'{len(secs)} trees, median {statistics.median(secs):.1f} s, least {min(secs):.1f}, most {max(secs):.1f}')
