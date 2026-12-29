The lane's runner starts a builder on the account a setting names: the login, or an API key with budget left

- `account_by_knob`: the setting `builder-account` (`inherit`, `julie` or `eli`; `make tiers SET=builder-account=<account> REASON=`) is read
  at each start of a run-list builder, a resume, a fix-up or a repair, before its brief takes a tree. `inherit`, the default
  where nothing is set, is the login; a name is that person's API key. The runner's other agents and its research sessions stay on the login.
- `named_start_own_account`: `make builders-start ACCOUNT=` puts the builders it starts, and their resumes, on that account, whatever the
  setting says; its key is held to its budget as the setting's is.
- `key_replaces_login`: on a key the builder is given the key and its workspace's header, and the login's token is taken out of its
  environment.
- `keys_in_one_file`: the keys, workspaces and budgets are read from `~/.config/l7r/builder-keys.env` alone, under the runner's `HOME`.
  They are never copied, and a key is never printed.
- `spent_key_passed_over`: a key whose spending this month has reached its budget less the margin ($30, a GUESS; `KARO_MARGIN` in the file
  sets another) is passed over for the other: a spent `julie` for `eli`, a spent `eli` for `julie`. So is that other one where it lacks its
  key, workspace or budget.
- `refused_not_login`: with every key passed over, the file or `HOME` missing, or the account named lacking its key, workspace or budget,
  no builder starts and the refusal says what to add. It never falls back to the login. Instead: mend the file, or set `inherit`.
- `spend_from_transcripts`: a key's spending is counted from the transcripts of the builders the runner started on it in this calendar
  month (UTC), each whole, and of their sub-agents, at API prices, plus the `KARO_SPENT_BEFORE_<ACCOUNT>` its file gives. A model version
  with no listed price is counted at its family's newest listed one, and a refused start names it.
- `soft_cap_not_for_keys`: while builders run on a key with budget left, the runner writes no pause when the login reaches its weekly soft
  cap, and a pause recorded as the soft cap's (the runner's, or `make pool-pause SOFT_CAP=1`) holds none of them. Any other pause does.

No escape: the setting is the one way to change the account, but for a start by name (`named_start_own_account`).
