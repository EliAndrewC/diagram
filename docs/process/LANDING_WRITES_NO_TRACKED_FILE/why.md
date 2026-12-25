Main used to gain commits that only the landing had made: ticks, ledger rows, regenerated files. `staging` and `develop` lacked them
until main was merged back, and there they met the same lines written by somebody else. Each such record had two writers, and the
conflicts were settled by hand. With one way in, main holds a record wherever it holds the work.

- `push_adds_nothing`: it reaches every record and not the ledger's rows alone, because the GM's words were about all state: any one
  record with two writers brings the same conflicts. Why `make land-tooling` keeps rows of its own: it is work arriving by another
  route, and it carries them as a hand-in does (`history.md`'s first entry).
- `compared_file_by_hand_in`: a file left to a later writer is stale until that writer comes, and the check that compares it is red for
  every session meanwhile. The change that moved the input is there to be asked, so only what it touches is written: a scan of every ident
  at each check would be slow.
  - The split by whether a check compares the file was the plan's choice, and it names no measurement.
  - The make-targets page is written only where the work changes the Makefile, so an unrelated task never carries it.
- `rest_filed_to_staging`: these come up only as the landing runs. A carry or a drift is found by the landing's own claims check, `pool/` is
  its gate's output, and an owed row is one the hand-in failed to write.
  - `pool/` can wait for the next batch, since no check compares it before the next gate writes it again. Its files are copied whole
    and never merged, being output.
  - The commit is made at `staging`'s tip so that a new task takes the next id there, not the next id in the landing's older tree.
  - The filing's own steps are used so that the ref has one mover, with its stops and its retries.
  - While the claims switch is at `report`, the gate only warns and no carry or drift is filed.
  - A hand-in makes a commit of its own that goes onto `staging`, so its carries and drifts ride there with the work and need no
    filing; it writes its own ledger rows into the same commit.
- `landing_tree_put_back`: a file left changed would ride in the push, or stop it as uncommitted work. It is put back after a stopped
  filing too, because main is the wrong place for it all the same, and nothing is lost: an unfiled
  carry, drift or ledger row is refused by its own check, and the next gate writes `pool/` again. The owed ledger rows are never written
  in the landing's own tree. A held part said as filed would leave nobody knowing it is still owed.
- `filed_claims_row_answers`: the landing asks the claims gate again after it files. Reading its own tree alone, it would refuse
  the carry it had just filed. A repository with no `staging` has nothing to read there.
  - A carry counts only while its task is open there, as in the landing's own tree: the open task is what holds the finding
    (`RESEARCH_CLAIMS_CHECKED.carried_filed`), and once it is closed nothing does.
