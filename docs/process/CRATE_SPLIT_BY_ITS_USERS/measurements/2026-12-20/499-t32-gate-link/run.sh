#!/bin/bash
# 499 T32 series 2: every edit line removed, all three programs built (prep); then for each crate: a line added, its value changed, the line removed
rmline() { python3 - "$1" <<'P'
import re, sys
p = {"core": "core/src/own_tool.rs", "checks": "checks/src/checks.rs", "land_hand_in": "land_hand_in/src/hand_in.rs"}[sys.argv[1]]
p = "/tmp/499-t32-src/rust/gate/crates/" + p; s = open(p).read()
open(p, "w").write(re.sub(r"\n    std::hint::black_box\(\d+u32\); // t32\n", "\n", s))
P
}
for e in core checks land_hand_in; do rmline $e; done
for p in whole land checks; do /tmp/499-t32-bench.sh prep $p; done
n=200
for e in core checks land_hand_in; do
  n=$((n+1)); python3 /tmp/499-t32-edit.py $e $n; for p in whole land checks; do /tmp/499-t32-bench.sh $e-add $p; done
  n=$((n+1)); python3 /tmp/499-t32-edit.py $e $n; for p in whole land checks; do /tmp/499-t32-bench.sh $e-val $p; done
  rmline $e; for p in whole land checks; do /tmp/499-t32-bench.sh $e-rm $p; done
done
echo done >> /tmp/499-t32-results.tsv
