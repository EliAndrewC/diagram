#!/usr/bin/env bash
# 463-t136: prints "used line ok|past" from the sampler's last sample (mem_use.used against mem_use.line, the handout line)
tail -1 /diagram/.clones/diagram-backlog/.git/l7r-events/samples/mem-samples.jsonl | python3 -I -c '
import json,sys
d=json.load(sys.stdin); m=d.get("mem_use") or {}
u=m.get("used"); l=m.get("line")
print(d["utc"], u, l, "ok" if (u is not None and l is not None and u<=l) else "past")'
