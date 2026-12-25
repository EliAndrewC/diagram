At the containers' own memory limit a process is killed, anyone's, and the kill was the first its owner heard of it. A builder far past
what its work needs has usually not seen what its command costs the others on the machine. So it is told by name, before that.

- `warned_at_next_call`: most trees that pass the cap are compiling for their checks, which is their work; the builder can tell a
  compile from a script of its own, and the largest process is named to help it.
  - Nothing reaches a builder in the middle of a call. One whose foreground call runs away is told as that call ends, and the machine's
    memory guard may have ended it by then; a call ended so comes back as a failure, which is why a failed call prints the warning too.
  - Why Bash calls alone print it, and no other tool's, is unexplained, no source giving a reason.
- `once_a_crossing`: why once, and why a fall to the cap or under it opens the next, is unexplained, no source giving a reason.
  - The code falls short in one case: the sampler keeps in its own memory which trees it has warned, and starts itself again whenever
    its program is rebuilt. A tree past the cap across such a restart, its warning read, is warned a second time for one crossing.
- `own_builder_alone`: a tree passes from task to task, and a warning left behind would tell the next builder of memory it never took.
- `cap_is_a_setting`: 3 GiB was set from three days of samples, 668 tasks: a task's peak was 0.43 GiB at the median and 3.24 at
  the 99th percentile. Eight tasks passed 3 GiB, seven of them in wide compiles that were back under it within 6 samples; the
  eighth was one script holding 3.37 GiB by itself, the case the warning is for. Over the last 38 hours of the three days nobody
  passed 2.53. Why a light tree, where nothing compiles, has the same cap is unexplained, no source giving a reason.
- `tree_sum_judged`: shared pages are split so that the trees' sums add to no more than they hold together. The GM took an
  approximate figure as enough, since what is wanted is a threshold and not a byte count. The samples are kept so that the cap
  rests on figures. The 10 s is the interval the load sampler already had, taken as it stood and not measured for this rule. Why a
  process is told to a tree by its working directory is unexplained, no source giving a reason. What the sum misses:
  - a process started outside the tree, as in `/tmp`, is in no tree's sum;
  - a builder that runs inside the coordinating session's process has only its builds, tests and scripts counted, not itself;
  - a peak between two samples is not seen.
