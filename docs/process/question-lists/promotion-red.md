# The question list for a mend of a red promotion

Load this file when: promotion's batches are red or `develop` stands still, and you are about to call something the mend.

Written on 2026-12-28 at the GM's word (S2497); he has not gone through it. No task carries it: it is for the helper or the session that has
the standstill.

<!-- PROCESS: COORDINATOR_KEPT_AWAKE.mend_owed_till_passed -->

`make promotion-mend C=<the mend's commit on staging>` prints these beside what the lane's log knows. Read each answer from a log or the
code, never from what the mend was meant to do.

1. **Which check is red, and with which build and which list does it judge?**
   - **SETTLED BY**: the red line of the batch's own output, the commit the tool that ran it was built of, and the list it read (from its own
     build, or from the batch).
   - **DEEPER WHEN**: more than one check or test is red. Then each has its own answer, and a mend of one is no mend of the batch.
2. **Does the mend act there, in that build and on that list?** The checks run by the tools as `develop` has them. A mend of a tool, or of a
   list built into one, does nothing for the next batch while it waits on `staging`.
   - **SETTLED BY**: the file the mend changes, and whether the red check reads it from the batch or carries it in its own build.
   - **DEEPER WHEN**: it is carried in the build. Then the mend cannot pass by waiting: it goes by `make develop-fix`.
3. **What must the next batch show?** The check that turns green, and the line its output then holds.
   - **DEEPER WHEN**: the next batch is cut before the mend. Then name the batch that will hold it.
4. **Is `make develop-fix` the quicker way?** It runs the mend's own tests and every check of promotion's on the mend alone, and moves
   `develop` at once.
   - **SETTLED BY**: the minutes of the last batches and of the search under way, beside those of the mend's tests.

Then write the answers, a line each opening with its number, and keep them:

    make promotion-mend C=<commit> BATCH="<check-n>" ANSWERS=<file>

The mend stands on the owed list until a batch that holds it has passed; promotion's runner closes it. Until then nobody, the GM least of
all, is told that it is fixed: say what was found, and what the next batch must show.
