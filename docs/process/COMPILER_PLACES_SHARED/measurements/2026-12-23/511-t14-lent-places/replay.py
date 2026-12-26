"""A day's compiling calls replayed under each rule for lending the kept places.

    python3 ../../2026-12-20/494-t22-slots-or-tokens/extract.py <out.json> <from UTC> <to UTC>
    python3 replay.py <out.json>

First, from the records alone: what ran beside each wait of the critical path. Then the replay. Places 0-1 are the critical path's, 2-3
the short lane's, 4-7 common. A build holds its first place to its end, and each further one too, since cargo starts its next crate on it
(497 T91 measured this on a real cargo). An ordinary build grows by common places, then the lane's, then the critical path's, while no
call entitled to them waits for its first and no critical build is short of one. The rules differ in what an ordinary build may borrow.
A `check` line that counts no crates is left out: the record's and the page sessions' checks compile nothing.
A build's work is its place-seconds as the memory sampler saw them. GUESSES: the most compilers a build can use (WIDTHS); no slowdown
charged for cores or memory. A tree's next call is asked as long after its last one ended as it was that day, so a build that waits puts
off the ones after it; one asked while the last still ran is asked as long after that one's asking.
"""
import bisect
import heapq
import json
import sys

DATA = json.load(open(sys.argv[1]))
SAMPLES = DATA["samples"]
TIMES = [s[0] for s in SAMPLES]
WIDTHS = (2, 4, 6)
CRIT, LANE, WIDE = "crit", "lane", "wide"
RULES = {
    "all lent (today)": (4, 0),
    "at most two a build": (2, 0),
    "the critical path's first never lent": (4, 1),
    "the critical two never lent": (4, 2),
    "none lent": (0, 4),
}
JOBS = []
for arrived, secs, kind, step, crates, waited, start, tree in DATA["jobs"]:
    if step == "check" and crates is None:
        continue
    if step == "tool-build" and tree == "diagram":
        kind = CRIT
    JOBS.append((arrived, secs, kind, crates, waited, start, tree))
JOBS.sort()
# each call's follower in its tree, and (the call it follows, from its end or not, seconds after)
NEXT, AFTER, LAST = {}, {}, {}
for n, job in enumerate(JOBS):
    if job[6] in LAST:
        before = JOBS[LAST[job[6]]]
        gap = job[0] - before[5] - before[1]
        AFTER[n] = (gap >= 0, gap if gap >= 0 else job[0] - before[0])
        NEXT[LAST[job[6]]] = n
    LAST[job[6]] = n


def observed():
    # the seconds a critical build waited, by how many other critical and how many ordinary builds ran beside it
    tally = {}
    for _, _, kind, _, waited, start, _ in JOBS:
        if kind != CRIT or waited < 1:
            continue
        for sec in range(int(waited)):
            now = start - waited + sec
            beside = [j for j in JOBS if j[5] <= now < j[5] + j[1]]
            crit = sum(j[2] == CRIT for j in beside)
            grown = sum(j[2] != CRIT and (j[3] is None or j[3] > 1) for j in beside)
            key = (min(crit, 2), min(grown, 2))
            tally[key] = tally.get(key, 0) + 1
    total = sum(tally.values())
    print(f"critical waits tied to a build: {total} s")
    for (crit, grown), secs in sorted(tally.items()):
        print(f"  beside {crit}{'+' if crit == 2 else ''} critical, {grown}{'+' if grown == 2 else ''} ordinary of more than one crate: {secs} s")


def width(crates, most):
    return most if crates is None or crates > 3 else min(most, max(crates, 1))


def works(most):
    live = [0] * len(SAMPLES)
    spans = [(bisect.bisect_left(TIMES, j[5]), bisect.bisect_right(TIMES, j[5] + j[1])) for j in JOBS]
    for a, b in spans:
        for i in range(a, b):
            live[i] += 1
    out = []
    for job, (a, b) in zip(JOBS, spans):
        rates = [max(1, min(width(job[3], most), SAMPLES[i][1] / live[i])) for i in range(a, b)]
        out.append(job[1] * (sum(rates) / len(rates) if rates else 1))
    return out


def first(kind, free):
    order = {CRIT: range(8), LANE: [4, 5, 6, 7, 2, 3], WIDE: [4, 5, 6, 7]}[kind]
    return next((p for p in order if p in free), None)


def replay(most, cap, floor):
    work, free, act, queue = works(most), set(range(8)), {}, []
    waits, ends, now = [0.0] * len(JOBS), [0.0] * len(JOBS), JOBS[0][0]
    asked = [j[0] for j in JOBS]
    due = [(JOBS[n][0], n) for n in range(len(JOBS)) if n not in AFTER]
    heapq.heapify(due)

    def follow(x, ended):
        n = NEXT.get(x)
        if n is not None and AFTER[n][0] == ended:
            asked[n] = now + AFTER[n][1]
            heapq.heappush(due, (asked[n], n))

    while due or queue or act:
        while due and due[0][0] <= now + 1e-9:
            x = heapq.heappop(due)[1]
            queue.append(x)
            follow(x, False)
        queue.sort(key=lambda x: ((CRIT, LANE, WIDE).index(JOBS[x][2]), asked[x]))
        for x in list(queue):
            place = first(JOBS[x][2], free)
            if place is not None:
                free.discard(place)
                act[x] = [work[x], [place]]
                waits[x] = now - asked[x]
                queue.remove(x)
        waiting = {JOBS[x][2] for x in queue}
        for critical in (True, False):
            grew = True
            while grew:
                grew = False
                for x, (_, held) in act.items():
                    if (JOBS[x][2] == CRIT) != critical or len(held) >= width(JOBS[x][3], most):
                        continue
                    lent = sum(p < 4 for p in held[1:])
                    reach = [p for p in (4, 5, 6, 7) if not waiting]
                    if critical or lent < cap:
                        reach += [p for p in (2, 3) if (critical or p >= floor) and not waiting & {LANE, CRIT}]
                        reach += [p for p in (0, 1) if (critical or p >= floor) and CRIT not in waiting]
                    place = next((p for p in reach if p in free), None)
                    if place is not None:
                        free.discard(place)
                        held.append(place)
                        grew = True
            if critical and any(JOBS[x][2] == CRIT and len(h) < width(JOBS[x][3], most) for x, (_, h) in act.items()):
                break
        until = min([now + w / len(h) for w, h in act.values()] + ([due[0][0]] if due else []))
        spent, now = until - now, until
        for x in list(act):
            act[x][0] -= len(act[x][1]) * spent
            if act[x][0] <= 1e-6:
                ends[x] = until
                free |= set(act.pop(x)[1])
                follow(x, True)
    line = []
    for kind in (CRIT, LANE, WIDE):
        mine = [x for x in range(len(JOBS)) if JOBS[x][2] == kind]
        line.append(f"{kind} {sum(waits[x] for x in mine) / 60:5.0f} {sum(ends[x] - asked[x] for x in mine) / 60:6.0f}")
    return " | ".join(line) + f" | last ended after {(max(ends) - JOBS[0][0]) / 3600:.1f} h"


print(f"{len(JOBS)} calls, {(JOBS[-1][0] - JOBS[0][0]) / 3600:.1f} h, {len(SAMPLES)} samples")
observed()
print("minutes waiting for a first place, then minutes from asked to done")
for most in WIDTHS:
    print(f"a build uses at most {most} compilers")
    for name, rule in RULES.items():
        print(f"  {name:38} {replay(most, *rule)}")
