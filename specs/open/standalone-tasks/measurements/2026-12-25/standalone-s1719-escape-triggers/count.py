#!/usr/bin/env python3
"""The escapes of each process decision whose event trigger names one, against that trigger's own line. Read-only.

Usage, from the root of a project tree: make guard-log SINCE=2026-12-11 > log.txt; python3 -I count.py log.txt > counts.txt
The span is fixed below, so a later run gives the same figures while the guard log (30 days) still holds it.
"""
import glob, json, re, subprocess, sys
from collections import Counter
from datetime import datetime, timezone

SINCE, UNTIL = "2026-12-18T22:00:00", "2026-12-25T22:00:00"  # seven days, UTC
COMMON = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True).stdout.strip()

# ident: (the escapes' guard/rule, window in landed tasks, most uses the line allows; None, 0 where any use passes it)
G = {
    "AGENT_SHARED_PROMPT_IN_FILE": (["agent-prefix/escape"], 200, 20),
    "BUILDER_BRIEF_FROM_TOOLING": (["builder-brief/builder-brief-ok", "make/sizing-ok", "make/built-ok", "make/holder-ok"], None, 0),
    "BUILDER_STOPS_READY_TO_LAND (STOP_OK)": (["builder-stop/stop-ok"], 50, 5),
    "BUILDER_STOPS_READY_TO_LAND (BACKGROUND_STOP_OK)": (["builder-stop/background-stop-ok"], 50, 5),
    "BUILDER_TREES_FROM_POOL": (["builder-pool/builder-tree-ok"], 50, 5),
    "CHECKS_DECIDE_THEN_FREEZE": (["checks/freeze-ok"], 100, 5),
    "CHECK_PASS_OWES_LEDGER_ROW": (["ledger/ledger-lint-ok", "sync-with-main/ledger-rows-ok", "file-staged/ledger-rows-ok"], None, 0),
    "CONFLICT_MARKERS_NEVER_STAGED": (["conflict-marker/conflict-markers-ok"], 50, 5),
    "COORDINATOR_KEPT_AWAKE": (["pool-idle/LANE_WAIT_OK"], 50, 5),
    "COORDINATOR_ONLY_ORCHESTRATES": (["coordinator/coordinator-edit-ok", "coordinator/carry-here-ok"], 50, 5),
    "CRUCIAL_DEFECT_NOT_DEFERRED": (["defer/DEFER_OK"], 50, 5),
    "EXPENSIVE_RUN_NOT_REPEATED (gate; refusals too)": (["measure/*"], 500, 10),
    "EXPENSIVE_RUN_NOT_REPEATED (LAST_RUN_OK)": (["last-run/last-run-ok"], 500, 100),
    "FEATURE_CLOSES_WITH_REPORT": (["*/close-ok"], 50, 5),
    "GATE_PREFLIGHT_FIRST": (["*/preflight-ok"], 50, 5),
    "GATE_RUNS_WHOLE_SUITE": (["gate/*"], 100, 5),
    "GLYPH_CHECK_HOURLY": (["*/glyph-due-ok"], 50, 5),
    "GM_ASSISTANT_TREE_UNWRITTEN": (["gm-tree/*"], None, 0),
    "GM_ESCALATIONS_FILTERED": (["escalation/*"], 50, 5),
    "HOST_REPO_NO_GIT_WRITES": (["repo-safety/*"], None, 0),
    "MECHANISM_ARRIVES_WITH_AUDIT": (["audit-register/an-entry-per-mechanism"], 50, 2),
    "MODAL_ENTRY_DRIFT_CHECKED": (["*/entry-drift-ok"], 50, 5),
    "NO_POLLING": (["no-poll/poll-ok", "no-poll/cron-ok", "no-poll/detach-ok"], 50, 5),
    "ONE_AGENT_PER_JOB": (["pool-idle/spec-cycle-twice-ok", "pool-idle/tier-cycle-ok"], None, None),
    "PLAN_LINTED_BEFORE_REVIEW": (["plan-gate/defer-form-ok"], 50, 10),
    "PLAN_REVIEWED_BEFORE_TICK": (["plan-gate/plan-review-ok"], 50, 5),
    "RECORD_CHECKS_OWED_BY_WORDS": (["*/record-checks-ok", "check-bundle/check-not-owed-ok"], 50, 5),
    "RESEARCH_CLAIMS_CHECKED": (["*/claims-ok"], 50, 0),
    "RESEARCH_WAITS_ON_SWITCH": (["research-switch/*", "*/research-ok"], None, 0),
    "REVIEW_OWED_ON_OCCASION": (["*/review-gate-ok"], 50, 5),
    "ROUND_ARBITER_RULES_AT_TRIPWIRE": (["checks/arbiter-ok"], 50, 0),
    "SESSION_WRITES_IN_OWN_TREE": (["main-tree/main-tree-ok"], None, None),
    "SHELL_COMMAND_CHECKED_FIRST": (["shell-check/shell-check-ok"], None, 0),
    "SPEC_REVIEWED_BEFORE_BUILD": (["*/review-gate-ok"], 50, 5),
    "STATIC_RUNS_PER_TASK (the count; refusals too)": (["static-runs/static-ok", "static-runs/STATIC_OK-no-reason", "static-runs/third-static"], 500, 10),
    "STATIC_RUNS_PER_TASK (FOREGROUND_OK)": (["static-runs/foreground-ok"], 500, 10),
    "WHO_MAY_WRITE_WHERE": (["builder-confine/builder-confine-ok", "spec-commit/spec-commit-ok"], 50, 5),
    # no use of an escape is the event: a fault of the log or of the escape's own reading
    "GUARD_ESCAPE_STATES_REASON": ([], None, None),
    "GUARD_FIRINGS_LOGGED": ([], None, None),
}


def population():
    live = event = 0
    named = set()
    for f in sorted(glob.glob("docs/process/*/ident.json")):
        d = json.load(open(f))
        if d.get("retired"):
            continue
        live += 1
        t = d.get("triggers", [])
        if t and all(x["kind"] == "event" for x in t):
            event += 1
            if re.search("escape", json.dumps(t), re.I):
                named.add(f.split("/")[2])
    return live, event, named


def landed():
    """Each task by the time of its first commit on develop whose subject opens with its id and a colon (a filing, a tick, a withdrawal do not)."""
    log = subprocess.run(["git", "log", "develop", "--since=2026-11-28T00:00:00Z", "--format=%cI\t%s"], capture_output=True, text=True).stdout
    first = {}
    for line in log.splitlines():
        t, s = line.split("\t", 1)
        m = re.match(r"^(?:standalone )?((?:S\d+|\d{3} T\d+[a-z]?)(?:(?:, | and |,)(?:S\d+|T\d+))*)\s*:", s)
        if not m:
            continue
        u = datetime.fromisoformat(t).astimezone(timezone.utc).strftime("%Y-%m-%dT%H:%M:%S")
        feature = ""
        for x in re.findall(r"S\d+|\d{3} T\d+[a-z]?|T\d+", m[1]):
            if x[0].isdigit():
                feature = x[:3]
            elif x[0] == "T":
                x = f"{feature} {x}"
            first[x] = min(u, first.get(x, u))
    return sorted((u for u in first.values() if u < UNTIL), reverse=True)


def plain(rule):
    return rule.lower().replace("_", "-")


def rows(path):
    out = []
    for line in open(path, errors="replace"):
        p = line.split(None, 5)
        if len(p) > 4 and re.match(r"20\d\d-", p[0]) and "/" in p[3] and p[0] < UNTIL:
            event, rule = p[3].split("/", 1)
            out.append((p[0], p[2], event, rule))
    return out


def main():
    live, event, named = population()
    keys = {k.split(" ")[0] for k in G}
    print(f"live {live}; event triggers alone {event}; naming an escape {len(named)}; in this table {len(keys)}; differ {sorted(named ^ keys)}")
    land = landed()
    week = [u for u in land if u >= SINCE]
    print(f"span {SINCE}Z to {UNTIL}Z; landed tasks {len(week)}; the newest 50 since {land[49]}, 100 since {land[99]}, 200 since {land[199]}, 500 since {land[499]}")
    log = rows(sys.argv[1])
    print(f"log rows read {len(log)}, in the span {sum(r[0] >= SINCE for r in log)}, oldest {min(r[0] for r in log)}")
    bypass = Counter()
    for f in glob.glob(COMMON + "/l7r-records/bypass-log/**/*.json", recursive=True):
        text = open(f).read()
        d = json.loads(text)
        if SINCE <= d.get("utc", "")[:19] < UNTIL:
            for token in ("ENTRY_DRIFT_OK", "RECORD_CHECKS_OK", "CLAIMS_OK", "REVIEW_GATE_OK", "GLYPH_DUE_OK", "CLOSE_OK", "PREFLIGHT_OK", "GATE_OK"):
                bypass[token] += bool(re.search(r"(?<![A-Z_])" + token, text))
    print("bypass records in the span naming a token:", {k: v for k, v in bypass.items() if v} or "none")
    print("ident\tuses_7d\tper_100_landed_7d\tline\tuses_in_newest_window\tmiddle_window\tlargest_window\twindows_past/windows_7d\tnow")
    for name, (rules, n, limit) in sorted(G.items()):
        def ours(r):
            if "refusals too" not in name and r[2] != "escaped":
                return False
            return any((g == "*" or g == r[1]) and (k == "*" or plain(k) == plain(r[3])) for g, k in (x.split("/") for x in rules))
        times = [r[0] for r in log if ours(r)]
        uses = sum(t >= SINCE for t in times)
        rate = f"{100 * uses / len(week):.1f}"
        if n is None:
            now = "-" if limit is None else ("PAST" if uses else "within")
            print(name, uses, rate, "no rate" if limit is None else "any use", "-", "-", "-", "-", now, sep="\t")
            continue
        edges = [UNTIL] + [land[i] for i in range(n - 1, len(week), n)]
        counts = [sum(b <= t < a for t in times) for a, b in zip(edges, edges[1:])]
        print(name, uses, rate, f"over {limit} of {n}", counts[0], sorted(counts)[len(counts) // 2], max(counts), f"{sum(c > limit for c in counts)}/{len(counts)}", "PAST" if counts[0] > limit else "within", sep="\t")


main()
