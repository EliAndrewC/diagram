# Counts the firings of this decision's rules in saved `make guard-log ... FULL=1` listings.
# usage: python3 -I tally.py <check-bundle.log> <pair.log> <record-edit.log> <checks.log>
import re
import sys
from collections import Counter

SHAPES = [
    ("page_frozen", r"is frozen while its checks run"),
    ("round_edits_alone, an Edit no block holds", r"this edit is none of the"),
    ("round_edits_alone, no block returned", r"returned no edit to apply"),
    ("round_edits_alone, apply-edits of a block not the round's", r"is not one its round's checks returned"),
    ("plan_text_held", r"the plan review of .* is running"),
]


def firings(path):
    text = open(path, encoding="utf-8", errors="replace").read()
    return re.split(r"\n(?=\d{4}-\d\d-\d\dT\d\d:)", text)


bundle, pair, record, checks = (firings(p) for p in sys.argv[1:5])
print("decided_first refused:", sum("blocked/decide-first" in f for f in bundle + pair))
print("decided_first escaped, DECIDE_OK:", sum("escaped/decide-ok" in f for f in bundle + pair))
resent = [f for f in bundle if "blocked/round-open-or-capped" in f]
print("round_not_resent refused:", sum("already in" in f for f in resent), "of", len(resent), "round-open-or-capped lines")
frozen = [f for f in record if "blocked/frozen-while-checked" in f]
got = Counter(next((n for n, p in SHAPES if re.search(p, f)), "another rule's (the arbiter's holds)") for f in frozen)
print("record-edit's frozen-while-checked refusals:", len(frozen))
for name, n in got.most_common():
    print("  ", name + ":", n)
escaped = [f for f in checks if "escaped/freeze-ok" in f]
own = [f for f in escaped if re.search(r"verbatim|very edit|returned|own EDIT|this round's own|applied", f)]
print("FREEZE_OK escapes:", len(escaped), "- whose reason says the edit is the round's own:", len(own))
