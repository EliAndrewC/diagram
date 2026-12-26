# 491 T79: the branch arms of the modules 491 T58 moved off real git, from a cargo llvm-cov --branch --json report (argv[1]), merged
# over instantiations by (line, column) as 491 T21's t21-branch-arms.py does: an arm is reached where any instantiation reached it.
# Prints file, arms reached of all, lines, and each missed arm (line:column true|false).
import collections, json, re, sys

WANT = re.compile(
    r"rust/guard/(shared/hooks/src/guards/(conflict_marker_hooks|feature_approval_hooks)"
    r"|tree_rules/src/guards/(check_bundle_hooks|discard_hooks|ledger_hooks|no_branch_hooks|record_edit_hooks|spec_commit_hooks)"
    r"|src/suite_tools/(messages|trace)|shared/base/src/testkit/git)(/.*)?\.rs$"
)
for f in json.load(open(sys.argv[1]))["data"][0]["files"]:
    name = f["filename"]
    if not WANT.search(name) or "tests" in name.split("/")[-2:] or name.endswith("tests.rs"):
        continue
    arms = collections.defaultdict(lambda: [0, 0])
    for b in f["branches"]:
        arms[(b[0], b[1])][0] += b[4]
        arms[(b[0], b[1])][1] += b[5]
    hit = sum((t > 0) + (n > 0) for t, n in arms.values())
    miss = ["%d:%d %s" % (l, c, w) for (l, c), (t, n) in sorted(arms.items()) for w, k in (("true", t), ("false", n)) if k == 0]
    s = f["summary"]["lines"]
    print("%s\tarms %d/%d\tlines %d/%d\t%s" % (name.split("rust/guard/")[-1], hit, 2 * len(arms), s["covered"], s["count"], "; ".join(miss)))
