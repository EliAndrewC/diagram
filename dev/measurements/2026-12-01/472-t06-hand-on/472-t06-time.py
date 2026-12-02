import resource, subprocess, sys, statistics
exe, path = sys.argv[1], sys.argv[2]
res = {m: [] for m in ("none", "stream", "keep", "map")}
for r in range(int(sys.argv[3])):
    for m in res:
        b = resource.getrusage(resource.RUSAGE_CHILDREN)
        subprocess.run([exe, m, path])
        e = resource.getrusage(resource.RUSAGE_CHILDREN)
        res[m].append(((e.ru_utime + e.ru_stime) - (b.ru_utime + b.ru_stime)) * 1000)
for m, v in res.items():
    print(m, "median ms %.3f" % statistics.median(v), "mean %.3f" % statistics.mean(v))
