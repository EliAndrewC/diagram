#!/usr/bin/env python3
"""464 T145: should builders lint, or only the correctness tier (with clippy --fix applied there)?

Reads only what is recorded (no compile, no cargo; the containers were at their memory cap, 2026-11-30):
  <common>/l7r-events/*.jsonl          the rust `lint` Phase lines (clone, make, t0/t1, code, crates, lints)
  <common>/builder-pool.log            the builders' brief/done spans (hand-ins, repairs)
  <common>/l7r-lane/lane.jsonl         ejections (change, batch, repair)
  <common>/l7r-lane/repairs.jsonl      the repairs and their units
  <common>/l7r-lane/attempts/<id>.log  a tier attempt's own log (which crate's lint failed)
  clippy-applicability-1.87.json       each clippy lint's declared Applicability (clippy-applicability.py)

Usage: builder-lint.py [--common /diagram/.clones/diagram-backlog/.git] [--since 2026-11-30T02:00] [--until <iso>]

A hand-in "linted" when its tree wrote a lint line between its brief and its done. A hand-in "would have been
ejected" by the tier, had the builder not linted, when any lint line in that span was red. It is "machine-fixed"
when every lint its reds named is MachineApplicable in clippy's docs (clippy --fix applies only those), and no red
named no lint (a compile error clippy --fix cannot touch). Unspecified/MaybeIncorrect/HasPlaceholders count as NOT
fixed: a conservative reading, since some such lints do emit a machine suggestion in some forms.
"""
import argparse, collections, datetime as dt, glob, json, os, re, statistics, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
TIERS = {"diagram-backlog-check": "check tier", "diagram-backlog-land": "land tier"}
INHERIT_S = 7200.0  # a GUESS knob: two hours either side
CAP_S = 3600.0  # the same cap make task-time's lint rows use (lints.rs CAP_S): a longer gap is an idle tree, not a fix


def ts(s):
    return dt.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()


def jl(path):
    with open(path, errors="replace") as f:
        for line in f:
            try:
                yield json.loads(line)
            except ValueError:
                pass


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--common", default="/diagram/.clones/diagram-backlog/.git")
    ap.add_argument("--since", default="2026-11-30T02:00:00Z")
    ap.add_argument("--until", default="2099-01-01T00:00:00Z")
    a = ap.parse_args()
    lo, hi = ts(a.since), ts(a.until)
    app = json.load(open(os.path.join(HERE, "clippy-applicability-1.87.json")))

    def fixable(lints):
        return bool(lints) and all(app.get(k) == "MachineApplicable" for k in lints)

    # --- the lint lines, all of them (a red's next line may lie past the window) ---
    lines = []
    for f in glob.glob(os.path.join(a.common, "l7r-events", "*.jsonl")):
        for e in jl(f):
            if e.get("ev") == "Phase" and e.get("src") == "rust" and e.get("step") == "lint":
                e["_t0"], e["_t1"] = ts(e["t0"]), ts(e["t1"])
                tree = e.get("clone", "").rstrip("/").split("/")[-1]
                e["_tree"] = tree
                e["_kind"] = TIERS.get(tree, "builder trees")
                lines.append(e)
    lines.sort(key=lambda e: e["_t1"])
    win = [e for e in lines if lo <= e["_t1"] <= hi]

    # INHERITED: a red whose (crate, lint names) another tree also showed red within INHERIT_S is the base's lint debt
    # (on 2026-11-30 02:20-05:22Z develop carried debt every tree and the land tier saw), not the hand-in's own change:
    # the tier would eject it from no hand-in, so it is not counted against turning builder lint off.
    sig = collections.defaultdict(list)
    for e in lines:
        if e["code"] and e.get("lints"):
            for c_ in e.get("crates") or []:
                sig[(c_, frozenset(e["lints"]))].append((e["_t1"], e["_tree"]))

    def inherited(e):
        if not e.get("lints"):
            return False
        return any(tr != e["_tree"] and abs(t - e["_t1"]) <= INHERIT_S
                   for c_ in e.get("crates") or [] for t, tr in sig[(c_, frozenset(e["lints"]))])

    print(f"# window {a.since} .. {a.until if hi < 4e9 else 'the logs end'}: {len(win)} lint lines (one a crate a run)\n")
    print("## 1. lint runs and machine minutes, by where they ran")
    print("| where | runs | red | minutes | mean s/run |")
    print("|---|---:|---:|---:|---:|")
    by = collections.defaultdict(list)
    for e in win:
        by[e["_kind"]].append(e)
    for k in sorted(by):
        v = by[k]
        s = sum(e["_t1"] - e["_t0"] for e in v)
        print(f"| {k} | {len(v)} | {sum(1 for e in v if e['code'])} | {s/60:.1f} | {s/len(v):.1f} |")
    bm = collections.Counter()
    for e in by["builder trees"]:
        bm[e.get("make")] += e["_t1"] - e["_t0"]
    print("\nbuilder-tree minutes by make target: " + ", ".join(f"{k} {v/60:.1f}" for k, v in bm.most_common()))

    # --- the builders' own red->next seconds (the fix time builder lint costs today, task-time's method) ---
    seq = collections.defaultdict(list)
    for e in lines:
        seq[(e["_tree"], " ".join(e.get("crates") or []))].append(e)
    fix_s, capped, unclosed = 0.0, 0, 0
    for e in by["builder trees"]:
        if not e["code"]:
            continue
        s = seq[(e["_tree"], " ".join(e.get("crates") or []))]
        nxt = next((x for x in s if x["_t1"] > e["_t1"]), None)
        if nxt is None:
            unclosed += 1
        elif nxt["_t1"] - e["_t1"] > CAP_S:
            capped += 1
        else:
            fix_s += nxt["_t1"] - e["_t1"]
    print(f"builder reds: red-to-next-lint-line seconds {fix_s/60:.1f} min booked "
          f"({capped} past the {CAP_S:.0f}s cap, {unclosed} with no later line)\n")

    # --- the hand-ins ---
    pool = list(jl(os.path.join(a.common, "builder-pool.log")))
    briefs = {}
    handins = []
    for e in pool:
        k = (e.get("tree"), e.get("detail"))
        if e.get("event") == "brief":
            briefs[k] = e
        elif e.get("event") == "done" and lo <= ts(e["utc"]) <= hi and e.get("commit"):
            b = briefs.get(k)
            if b:
                handins.append((b, e))
    ejects = {}
    for e in jl(os.path.join(a.common, "l7r-lane", "lane.jsonl")):
        if e.get("event") == "eject" and e.get("change"):
            ejects[e["change"]] = e

    def attempt_lint(batch):
        p = os.path.join(a.common, "l7r-lane", "attempts", f"{batch}.log")
        if not os.path.exists(p):
            return None
        return re.findall(r"lint FAILED on (\S+)", open(p, errors="replace").read())

    def rust_files(commit):
        r = subprocess.run(["git", "-C", os.path.dirname(a.common.rstrip("/")), "show", "--name-only", "--format=", commit],
                           capture_output=True, text=True)
        return sum(1 for f in r.stdout.split() if f.startswith("rust/") and f.endswith(".rs"))

    rows = []
    for b, d in handins:
        t_b, t_d, tree = ts(b["utc"]), ts(d["utc"]), d["tree"].rstrip("/").split("/")[-1]
        span = [e for e in lines if e["_tree"] == tree and t_b <= e["_t1"] <= t_d]
        reds = [e for e in span if e["code"] and not inherited(e)]
        n_inh = sum(1 for e in span if e["code"] and inherited(e))
        named = collections.Counter()
        unnamed = 0
        for e in reds:
            if e.get("lints"):
                named.update(e["lints"].keys())
            else:
                unnamed += 1
        ej = ejects.get(d["commit"])
        ej_lint = attempt_lint(ej["batch"]) if ej else None
        rows.append(dict(
            task=d["detail"], tree=tree, kind=b.get("kind"), repair=d.get("repair_of"),
            minutes=(t_d - t_b) / 60, linted=bool(span), lint_runs=len(span),
            lint_s=sum(e["_t1"] - e["_t0"] for e in span), red_runs=len(reds), lints=dict(named),
            unnamed=unnamed, inherited=n_inh, fixable=fixable(named),
            # a red naming no clippy lint is a compile error: the builder's test step compiles the same code and
            # catches it with lint off, so it is no lint ejection
            lint_red=bool(named), rs=rust_files(d["commit"]),
            ejected=ej["batch"] if ej else None, ejected_lint=bool(ej_lint)))

    n = len(rows)
    lint_rows = [r for r in rows if r["linted"]]
    red_rows = [r for r in lint_rows if r["lint_red"]]
    fix_rows = [r for r in red_rows if r["fixable"]]
    nolint = [r for r in rows if not r["linted"]]
    print("## 2. builder hand-ins (builder-pool.log `done` with a commit; repairs and fix-ups included)")
    print(f"- hand-ins: {n}; linted in the builder: {len(lint_rows)}; not linted: {len(nolint)}")
    print(f"- red lint lines inside linted spans set aside as inherited base debt: {sum(r['inherited'] for r in lint_rows)} "
          f"(in {sum(1 for r in lint_rows if r['inherited'])} hand-ins)")
    print(f"- of the linted, a red lint line of its OWN at some point (what the tier would have ejected): {len(red_rows)} "
          f"({100*len(red_rows)/max(1,len(lint_rows)):.0f}%)")
    print(f"- of those, every lint machine-applicable (clippy --fix clears it at the tier): {len(fix_rows)}; "
          f"left red after --fix (an ejection): {len(red_rows)-len(fix_rows)}")
    nl_rs = [r for r in nolint if r["rs"]]
    print(f"- of the not linted, touching rust/**/*.rs: {len(nl_rs)}; of the linted: {sum(1 for r in lint_rows if r['rs'])}")
    print(f"- of the not linted, ejected at the tier on lint: {sum(1 for r in nolint if r['ejected_lint'])} "
          f"({', '.join(r['task'] for r in nolint if r['ejected_lint'])})")
    print(f"- of the linted, ejected at the tier on lint anyway: {sum(1 for r in lint_rows if r['ejected_lint'])}")
    mins = sum(r["lint_s"] for r in lint_rows) / 60
    print(f"- lint machine minutes inside hand-in spans: {mins:.1f} over {sum(r['lint_runs'] for r in lint_rows)} runs\n")
    print("| hand-in | tree | kind | repair of | span min | lint runs | lint min | inherited reds | own red runs | lints its reds named | --fix clears | tier eject |")
    print("|---|---|---|---|---:|---:|---:|---:|---:|---|---|---|")
    for r in sorted(rows, key=lambda r: (-r["red_runs"], r["task"])):
        if not (r["red_runs"] or r["inherited"] or r["ejected_lint"]):
            continue
        ln = ", ".join(f"{k} {'M' if app.get(k)=='MachineApplicable' else '-'}" for k in sorted(r["lints"]))
        if r["unnamed"]:
            ln += f"{', ' if ln else ''}(no lint named) x{r['unnamed']}"
        print(f"| {r['task']} | {r['tree']} | {r['kind']} | {r['repair'] or ''} | {r['minutes']:.1f} | {r['lint_runs']} | "
              f"{r['lint_s']/60:.1f} | {r['inherited']} | {r['red_runs']} | {ln} | {'yes' if r['fixable'] else ('no' if r['red_runs'] else '')} | "
              f"{(r['ejected'] or '') + (' (lint)' if r['ejected_lint'] else '')} |")
    print("\n(hand-ins with no red and no lint ejection not listed)\n")

    # --- every lint the builder trees' reds named, with clippy's applicability ---
    print("## 3. the lints builder trees' OWN reds named (inherited debt set aside) (red lines naming it), with clippy 1.87's declared Applicability")
    c = collections.Counter()
    for e in by["builder trees"]:
        if e["code"] and not inherited(e):
            for k in (e.get("lints") or {"(no lint named)": 1}):
                c[k] += 1
    print("| lint | red lines | applicability |")
    print("|---|---:|---|")
    for k, v in c.most_common():
        print(f"| {k} | {v} | {app.get(k, '-')} |")
    ma = sum(v for k, v in c.items() if app.get(k) == "MachineApplicable")
    print(f"\nmachine-applicable share of the lint names on builder reds: {ma}/{sum(c.values())}\n")

    # --- the tier's lint ejections and their repairs ---
    print("## 4. lint ejections at the tiers and what each cost (repairs.jsonl, builder-pool.log)")
    reps = [r for r in jl(os.path.join(a.common, "l7r-lane", "repairs.jsonl"))
            if lo <= ts(r["utc"]) <= hi and any(u.endswith(" lint") for u in r.get("units", []))]
    spans = {}
    for b, d in handins:
        if d.get("repair_of"):
            spans[d["repair_of"]] = (b, d)
    print("| repair | tasks | kind | units | repair builder min | eject to re-hand min |")
    print("|---|---|---|---|---:|---:|")
    tot_b = []
    for r in reps:
        b, d = spans.get(r["repair"], (None, None))
        bm_ = (ts(d["utc"]) - ts(b["utc"])) / 60 if d else float("nan")
        wall = (ts(d["utc"]) - ts(r["utc"])) / 60 if d else float("nan")
        if d:
            tot_b.append(bm_)
        print(f"| {r['repair']} | {' '.join(r['tasks'])} | {r['kind']} | {', '.join(r['units'])} | {bm_:.1f} | {wall:.1f} |")
    if tot_b:
        print(f"\nrepair builder minutes: sum {sum(tot_b):.1f}, median {statistics.median(tot_b):.1f}")
    runs = [e["minutes"] for e in jl(os.path.join(a.common, "l7r-lane", "lane.jsonl"))
            if e.get("event") == "run" and e.get("tier") == "check" and lo <= ts(e["utc"]) <= hi]
    tier_run = statistics.mean(runs) if runs else 0.0
    print(f"check-tier runs: {len(runs)}, mean {tier_run:.1f} min, median {statistics.median(runs) if runs else 0:.1f} min")

    # --- the two sides ---
    rep = statistics.median(tot_b) if tot_b else 0.0
    ej = len(red_rows) - len(fix_rows)
    own_fix = fix_s / 60 / max(1, len(red_rows))
    lint_fix_pass = 2 * statistics.mean([e["_t1"] - e["_t0"] for e in by.get("check tier", [])] or [0]) / 60
    print("\n## 5. the two sides over this window (machine minutes)")
    print(f"- ON (today): builder lint minutes in hand-in spans {mins:.1f} ({mins/max(1,len(lint_rows)):.2f} a linted hand-in)")
    print(f"- OFF, the task line's rule (each ejection costs a repair builder {rep:.1f} + one tier run {tier_run:.1f}; "
          f"each --fix-cleared red a fix pass ~{lint_fix_pass:.1f}): {ej} x {rep+tier_run:.1f} + {len(fix_rows)} x {lint_fix_pass:.1f} "
          f"= {ej*(rep+tier_run)+len(fix_rows)*lint_fix_pass:.1f}")
    print(f"- OFF, crediting the fix the original builder no longer makes (its red-to-next minutes, {own_fix:.1f} a red hand-in): "
          f"{ej*(max(0.0, rep-own_fix)+tier_run)+len(fix_rows)*lint_fix_pass:.1f}")
    print(f"- OFF adds to each ejected change's landing the eject-to-re-hand wall (section 4), {ej} times")
    ck = [e for e in by.get("check tier", [])]
    if ck:
        per = collections.defaultdict(float)
        for e in ck:
            per[round(e["_t0"])] += 0
        s = [e["_t1"] - e["_t0"] for e in ck]
        print(f"check-tier lint: median {statistics.median(s):.1f} s a crate line, mean {statistics.mean(s):.1f} s")


if __name__ == "__main__":
    main()
