# 499 T32: set a one-line body edit (a black_box of N) as the first line of a chosen function of crate E
import sys, re
SITES = {
    "core": ("rust/gate/crates/core/src/own_tool.rs", "fn repeated(mut reply: Reply, kept: &str) -> Reply {"),
    "checks": ("rust/gate/crates/checks/src/checks.rs", "pub fn cli(args: &[String], root: &Path) -> crate::Reply {"),
    "land_hand_in": ("rust/gate/crates/land_hand_in/src/hand_in.rs", "pub fn cli(args: &[String], cwd: &Path, hold: &dyn super::HandHold) -> Reply {"),
}
crate, n = sys.argv[1], sys.argv[2]
path, sig = SITES[crate]
p = "/tmp/499-t32-src/" + path
s = open(p).read()
s = re.sub(r"\n    std::hint::black_box\(\d+u32\); // t32\n", "\n", s)
assert s.count(sig) == 1, (crate, s.count(sig))
s = s.replace(sig, sig + f"\n    std::hint::black_box({n}u32); // t32")
open(p, "w").write(s)
