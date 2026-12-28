# prompt.py <the list as it stands> <rows.json> <the commit the pages are read at>: the prompt the runner writes for these rows (`step_readers.rs`); a step judged here and out since is not told as out
import json, sys
steps = json.load(open(sys.argv[1]))["steps"]
rows = json.load(open(sys.argv[2]))["steps"]
kept = [json.dumps({k: r[k] for k in ("step", "does", "catches", "faults")}, separators=(",", ":")) for r in rows]
out = [f"- {r['step']}: {r['does']}" for r in steps if r.get("state") == "out" and r["step"] not in {j["step"] for j in rows}]
stand = [f"- {r['step']}: {r['does']}" for r in steps if r.get("state") != "out" and r["step"] not in {j["step"] for j in rows}]
print("Judge each of these steps, as your instructions say:\n" + "\n".join(f"- {r['step']}" for r in rows)
      + "\nWhat their rows say:\n" + "\n".join(kept) + "\nThe steps that are out:\n" + "\n".join(out) + "\nThe steps that stand:\n" + "\n".join(stand)
      + f"\nRead a file by `git show {sys.argv[3]}:<path>`: this tree may be older.")
