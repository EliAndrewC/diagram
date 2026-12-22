`count.sh` in each run's directory counts the approval guard's refusals still kept in the guard log, by day, and the specs numbered 377 or
above by the approval line they carry: `quoted`, `overflow` or `no-line`. Run it from the repository's root; `commands.txt` has the line as
run. The log drops old rows, so a run's days are a floor. Whether a refusal was right is read by hand, from `make guard-log
GUARD=feature-approval`.
