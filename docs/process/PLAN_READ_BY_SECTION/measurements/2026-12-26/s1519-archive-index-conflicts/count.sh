#!/bin/sh
# The hand-in conflicts that name a feature archive's INDEX.md or index.json, counted on the builder pool's log.
# Usage: sh count.sh <builder-pool.log> <since> <until>, ISO UTC. Prints the totals, then one row a conflict that names an index:
# time, task, paths named, index paths, index paths whose rule would resolve them, other paths no rule resolves, those of them in an archive.
grep '"hand-in-conflict"' "$1" | jq -cR 'fromjson? // empty' | jq -rs --arg a "$2" --arg b "$3" '
def index: test("archive/(INDEX\\.md|index\\.json)");
def ruled: test("its rule would resolve it");
def archived: test("/archive/|/(plan|tasks)-done\\.md");
[.[] | select(.utc >= $a and .utc < $b)] as $all
| [$all[] | select(any(.paths[]?; index)) | {utc, detail, n: (.paths | length),
    index: [.paths[] | select(index)] | length,
    ruled: [.paths[] | select(index and ruled)] | length,
    other: [.paths[] | select((index or ruled) | not)] | length,
    parts: [.paths[] | select(((index or ruled) | not) and archived)] | length}] as $with
| "conflicts \($all | length); naming an index \($with | length), of \([$with[].detail] | unique | length) tasks; stopped by an index \([$with[] | select(.ruled < .index)] | length); with no other blocker \([$with[] | select(.other == 0)] | length); every blocker an archive file \([$with[] | select(.other > 0 and .parts == .other)] | length)",
  ($with[] | [.utc, .detail, .n, .index, .ruled, .other, .parts] | @tsv)'
