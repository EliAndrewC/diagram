# HOST_REPO_NO_GIT_WRITES: the GM's repository takes no git write from a session

## The decision

A session makes no git write against `/host-l7r-repo`, the GM's own repository. Editing its files stays legal, since the intake workflow needs it. The escape is `HOST_GIT_OK` with a reason.

## Its guards

| rule | mechanism |
|---|---|
| no git writes to `/host-l7r-repo` | same script; EDITS there stay legal, the intake workflow needs them. Escape `HOST_GIT_OK` with a reason |
