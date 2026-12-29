A filing of `specs/` files alone, or of agents' models and efforts, goes onto `develop` at once, not by promotion

It covers every filing `make file-staged` puts on `staging`.

- `specs_alone_laid_at_once`: a filing is laid onto `develop` as a commit of its own, with no run of the promotion's checks, where every
  file it adds or edits is under `specs/`, or is an agent's tier (`agent_tier_laid_at_once`), and its edits merge cleanly with `develop`'s copies. A filing with any other file, one taken
  away, or one of the grounds below waits whole for the promotion, but for the features it moves (`move_laid_whole`). A process decision's
  `refs.json`, written beside the filing by its door, holds nothing back: `develop` gets one written from its own tree. A filing that finds
  `develop` moved by another is laid on the tip that stands, up to four times.
- `agent_tier_laid_at_once`: what `make agent-model` files goes the same way, alone or beside files under `specs/`: `.settings/agent-models.json`
  and, in an agent's file, a change to the `model:` and `effort:` lines alone. Any other word of the file, a new agent's file, or a tier that
  differs from its row waits for the promotion.
- `move_laid_whole`: a feature closed or reopened, by a filing or by a hand-in, goes onto `develop` at once with its whole folder as `staging`
  has it, earlier commits of the folder included, and with each standalone task those commits filed. Each such move stands apart from the
  others and from the rest of the filing: one that waits holds nothing else back. It waits, and the reply says why, where:
  - a commit that `develop` lacks changed the folder, or such a task, together with a file that is neither under `specs/` nor of the
    record: the reply names the commit and the file;
  - `develop` has the feature in neither folder, or has changed it since `staging` last took `develop`;
  - `develop`'s size baseline names a file of the folder;
  - the landing's checks would refuse `develop` for it, or `staging` cannot take the commit, as in `waits_where_it_would_break`.
- `own_change_alone`: beside a feature that moves, only the filing's files are laid. A line a hand-in wrote on `staging` stays off `develop` until it is promoted
  with its code. `staging` takes the laid commit before `develop` moves.
- `waits_where_it_would_break`: a filing of files under `specs/` alone still waits where:
  - it edits a file `develop` lacks, or a `tasks.md` that `develop` holds with other text;
  - `develop` does not hold the task's feature at the same path, or holds a file it adds, or the task's id on a line;
  - a feature is new and `specs/` has another layout on `develop` than on `staging`;
  - it finishes a task, in the task's own file or as a tick in a list;
  - a check that `LANDING_TAKES_FINISHED_WORK.filing_holds_back` lists would refuse `develop` for it;
  - `staging` lacks `develop`'s tip or cannot take the laid commit.
- `green_promoted_over_filings`: a snapshot of `staging` that ran green is promoted although changes of the record alone moved `develop`
  while it ran: the two are merged, `staging` takes the merge and `develop` moves onto it. A feature that `develop` moved meanwhile stands
  in the merge as `develop` has it. The record is any file under `specs/` or
  `docs/process/audits/`, the review ledger, and a change of agents' models and efforts alone. Where the merge conflicts, the green is kept, the conflict named, and the promotion tried
  again once `develop` moves. Where anything else moved `develop`, the promotion stops and says so, and that green is not kept: the
  promotion, started again by the next filing or hand-in, checks a snapshot anew.

Nothing is refused, so there is no escape: a filing that waits is on `staging` already, its reply says why it waits, and the next
promotion brings it. To have a new task on `develop` at once, file it apart from what waits.
