Sessions saw work to be done, filed a feature for it on their own judgment and mentioned it, at most, somewhere in days of output, so
the GM learned of it only when the open list happened to show it. What he wants to know before it happens is that the number of features
with open work grows. So the rules ask at the two moments it grows: a new feature staged, and a closed one landed open.

- `approval_quoted`: the check is a hook in the session because only the session's transcript shows who wrote the words; a line a
  session typed proves nothing. A message of his is one he typed, one he sent mid-turn, or his answer to a question, quoted with the
  question. Not his are a headless session's prompt, a harness notice, another session's relay, a tool's result and a question he
  declined. The whole transcript is read, so a compaction loses none of his words. Spaces and curly quotes are evened out before the
  match and nothing else is.
  - Where a dispatched agent runs the `git add` or `git commit`, the transcript read is that of the session that dispatched it, the one
    the hook's payload names, so words he wrote there pass and the agent's own prompt counts for nothing. A headless session is a
    session of its own: its own transcript is read, and a quote forwarded into its prompt approves nothing. The dispatch of a new
    feature's first spec gives the agent the line verbatim; a drafter given none stops and reports it missing, and a spec cycle the
    guard refuses ends and names the refusal to the session that dispatched it. Why the session's transcript is read and not the
    agent's is unexplained.
  - It stands at the staging, not only at the push, because a feature he did not ask for should not be on a branch either.
  - Three words (a GUESS, no measurement) keep a bare "yes" from anywhere in the session from approving a feature. Under three, the
    refusal says so; quote his fuller reply, or the question with his answer.
  - The file is judged as it stands before the command runs, so a command that writes the line and stages it in one go is refused, and
    told to do them apart. A plain `git commit` is judged on the staged copy, `git add` and `git commit -a` on the working tree's.
  - It stops at what a session's command line shows: a commit made outside a session, or inside a `make` target or a script, is not
    seen, which is what `form_at_push` is for.
- `new_features_only`: 377 is the first feature filed after he asked, and he asked for new features going forward, so none below it is
  checked. Held already means in `HEAD` or in the other side of a merge in progress, which was approved where it was filed. A renumber
  is known by a staged rename, or by the same slug gone from its old number; a copy beside a spec still in place is new, and refused.
- `asked_is_approved`: his standing words of 2026-10-18 make the asking the approval. Where he asked in this session, quote that
  message. Where gm-assistant filed the request, no message of his is in the transcript, so the guard takes his standing words, and
  only beside a `request.md` that opens `# Request: EliAndrewC/diagram#<n>` and carries gm-assistant's `**[gm-assistant]**` mark. It
  stops there because only a session the inbox woke had no line the guard would take; one he speaks to can quote him.
- `overflow_line`: a feature at its task cap must send its next tasks to a successor, which adds no work he does not know of. The line
  passes only where the repository shows the overflow: the feature it names has filed at least 99 tasks, moved ones counted, and
  either `specs/task-map.tsv` moves a task from it to the new one or its `**Successors**:` line names the new one. The 99 is his own
  figure. Under it, or with neither trace, the refusal says which is missing: record the successor there, or ask him. The line
  approves no reopening. The cap itself is
  owned by no decision yet; `docs/process/audits/feature-task-cap.md` holds it until the process reviewer rules on it.
- `landed_open`: it covers a feature of any number, since an old one left open adds to the count as a new one does. It is judged on what
  lands, between `origin/main` and `HEAD`, because only that shows whether a reopened feature was closed again; one reopened,
  worked and closed within the push passes. His approval counts only as a line the push adds.
  - Open and closed are as `make open-features` reads them, so the guard and the list he reads agree. A feature whose one open box is
    his review counts as closed, no session work being left; where no finding waits on him, that holds only if its
    close check owes nothing. A close check that gives no answer within 20 seconds (a GUESS, as long as another guard waits on the
    same launcher) counts as passed, so that a silent launcher leaves the guard asking for his approval. There the refusal says to tick or remove the added task, his box being his.
  - It fires on a session's run of the script, never on a command that only mentions it. A push made by hand outside a session is not
    checked, because nothing there shows who wrote an added line.
- `hidden_task`: `make open-features` lists a feature by its status line, so a task added under `Done`, `Superseded by` or `Withdrawn`
  would never be seen. Tasks are compared by id, not counted, because a leftover box ticked as a new one is added leaves the count
  the same. The GM review box is let through: `make gm-review` tracks it. To land the task undone, his approval is added and the status
  line says open.
- `form_at_push`: it catches the commit no session hook saw. It reads the line's form alone, his or an overflow's, because no
  transcript is there at the push; whose words they are goes unchecked for such a commit. It starts at 377 for the reason
  `new_features_only` gives, so an edited spec below it is never asked. From 377 on it reads the spec of every feature directory the
  push touches. One not yet on main must have the line. One already on main is judged only on what the push adds, by
  `docs/process/SPEC_LINTED_BEFORE_REVIEW/`'s `landed_spec_delta`, so an edit is refused where it takes the line out or breaks it,
  and passes where main's copy already had the same fault. A line that is missing, or that quotes fewer than three words, is a
  finding, and any finding of the lint refuses the push. It is mended by adding the line he approved.
- `subject_judged`: a script can tell that the words are his, not what they approve. Words that state a rule, accept a feature after
  the fact or approve other work make the spec NOT FAITHFUL until the line quotes his approval of this feature. An overflow line quotes
  nothing, so it is not judged.
- `proposed_last`: a proposal made mid-stream is lost in the output, and he would sooner extend the feature the work came from than have
  a new one. A session that reopens a feature, does the work and closes it again needs no approval. It binds what a session writes, which
  no tool checks; a proposal is no reason to stop work.
