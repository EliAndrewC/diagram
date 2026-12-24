- The entries of `~/.claude/guard-log/`: the live day is `*.json`, the older ones `archive/<date>.tar.gz`, about 30 days, read whole
  by `tar -xzO` and `jq`. `count.sh` of the last run counts them.
- The entries by event, and those whose rule is only their event's name (`rule_named`).
- The escape rate of each guard with 100 blocks and escapes or more; a guard at 100%, or with escapes and no block, is read for a
  refusal it does not log (`act_logged`).
- The entries whose session is `unknown` or whose detail is empty (`audit_fields`).
