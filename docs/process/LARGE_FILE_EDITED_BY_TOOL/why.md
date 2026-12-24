A file that only grows costs a session twice: once when it is opened, and again on every later turn that carries what was printed.
The research claims sheet showed it. Parallel research sessions sign up on it for the questions they work on, and it had reached
1,138 lines (170 KB) on 2026-10-10. A check of it by page name returned a median of 4,147 characters and up to 20,553, and over the
research groups measured those reads carried about 16 million tokens. A tool that knows the question answers in a few lines.

`edited_by_tool` covers any file a process edits that could grow large, and says "potentially" because the target is wanted before
the file is big. No size is set, and no source gives one: whether a file could grow is judged when its process is written. The guard
stops at the claims sheet because that was the file whose cost was measured; giving another file its tool is proposed to the GM, not
assumed. For such a file, write the target first and use it; until one stands, nothing refuses a hand edit.

`sheet_hand_refused` covers reads as well as writes, since the reads were the cost. A shell command acts on the sheet when the sheet's
file name, with its `.md`, is an operand of a program that reads or writes, the target of a redirect, or the file of `make lines` or
`make append`; the three file tools are judged by their path alone. It has no escape because no repair needs one: the tool reads
every old line, only appends, holds a lock that ends with its process, and can release any claim, so a wrong line is put right by
a later one. Instead of opening the sheet, ask with `make research-claims` and claim with `make research-claim`. The code does less
than the rule: it knows readers and writers by a list of program names, so `cut`, `sort`, `tac`, `dd` and `ln` on the sheet pass.
That is a fault of the code, filed.

`mention_passes` is there because the sheet's name turns up in task titles, commit messages and searches of the docs, which open
nothing. A quoted argument of several words is a mention; three quotes are still read, since each can open the file: a lone quoted
path, a script handed to a program such as `awk`, `python3` or `bash -c`, and a double quote that runs a command inside it. Git is
passed whole, however it is spelled, for the sake of its commit messages. A search passes when the sheet is its pattern and is
refused when the sheet is the file searched. The code refuses more than the rule here: a listing of the sheet with `2>&1` reads as a redirect
into it, and a script that edits another file and has the sheet's name in its text reads as a touch. That too is a fault, filed; until it
is mended, drop the redirect, or make the edit with the Edit tool.

`live_claims_printed` stops at the questions asked, so the answer stays a few lines however long the sheet grows. An old line that
names a question by its former page and section is matched too, since the sheet still holds lines from before questions were
numbered.

`claimed_under_lock` reads, checks and appends in one hold of the lock, so of two sessions claiming at the same moment one is refused.
The owner is the tree's directory name, which a session cannot choose, so none can claim as another. Another's stale claim is
released by its owner's name and with a reason, which the line keeps; without the reason the release is refused.

`latest_line_live` reads the whole line after the owner for `done`, `released`, `landed`, `complete` or `withdrawn`, because old lines
carry the word in the item or in a sixth field. A claim whose session ended without a word therefore stays live, and the refusal
shows its holder, feature and date so that a reader can tell it is stale.

`forgotten_swept` writes a line rather than having a read pass over a closed feature's claims, so the sheet itself says that the claim
ended. It covers a feature that `make open-features` reads as closed, or as done with a review pending, and leaves any whose state
cannot be read: a claim is released only on a sure answer. It runs when someone runs it.

`moved_under_lock` exists because the guard refuses a hand move, and because a plain one would lose a claim written while it ran. The
move takes the sheet's lock, waiting at most 2 s (`HOLD_WAIT_S`, a GUESS; with no wait at all, a free lock read as held in 2 of 52
parallel test runs), and past that refuses: a claim is being written, so run it again. It copies by a temporary file and a rename,
compares the copy byte for byte, runs the switch that points every reader at the new place while it still holds the lock, and
seals the old sheet read-only, so a late writer fails loudly instead of writing where nobody reads. A differing copy already at the new
place is refused, since it may hold claims made there. If the switch fails, the old sheet stays live and the same command can be run
again.

`owner_moved` is for a move in which the claiming tree also changes its name: its own claims would otherwise refuse it as
another tree's. It covers the live claims of the one owner named, a release line and a new claim line for each feature and status,
written before the copy so that both sheets agree. If a later step fails, the claims are given back, because the sheet still in use is
read by the old name. One failure still escapes that, the sheet unreadable straight after the lines are written: a fault of
the code, filed.
