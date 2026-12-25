// The reader of a command's force pushes and rewrites, on the spellings git takes and on the harmless words beside them.

use super::broken;

// Every spelling git takes for a force push, wherever its command starts; a pattern over the text let each of these pass.
#[test]
fn a_force_push_is_refused_by_any_spelling_git_takes() {
    // Asserts HISTORY_NEVER_REWRITTEN.force_push_refused.
    // Asserts HISTORY_NEVER_REWRITTEN.git_however_spelled.
    for cmd in [
        "git push origin +main",
        "git push origin -- +HEAD:main",
        "git push -fu origin main",
        "git push -uf origin main",
        "git push --mirror",
        "git push --mir backup",
        "git push --force-w origin main",
        "git push --force-with-lease=main:abc origin main",
        "git -c remote.origin.mirror=true push",
        "git -c remote.origin.push=+main push origin",
        "git -c alias.x='push --force' x origin main",
        "git -c alias.x=push x -f",
        "git -c alias.x='!git push -f' x",
        "git push \"--force\" origin main",
        "git 'push' -f",
        "sleep 1 & git push -f",
        "(cd /x && git push -f)",
        "echo \"$(git push -f)\"",
        "if true; then git push -f; fi",
        "bash -c 'git push -f'",
        "bash <<'EOF'\ngit push -f\nEOF",
        "git rebase main; git push -f",
    ] {
        assert_eq!(broken(cmd), Some("force-push"), "{cmd}");
    }
    for cmd in [
        "git worktree remove --force /tmp/push",
        "git push -o force origin main",
        "git push -of origin main",
        "git push --push-option --force origin main",
        "git push --no-force-with-lease origin main",
        "git push --mirror --no-mirror origin main",
        "git -c remote.origin.mirror=false push",
        "git -c remote.origin.push=main push origin",
        "git -c user.name=+x push",
        "git -c alias.x=push x origin main",
        "git -c alias.x= push",
        "git -c alias.x=!git x push",
        "git push origin main:a+b",
        "git --version push-notes",
        "git --version && echo push",
        "echo git push -f",
        "git push origin main  # never git push -f",
    ] {
        assert_eq!(broken(cmd), None, "{cmd}");
    }
}

// Every spelling git takes for a rewrite, and the neighbors that rewrite nothing.
#[test]
fn a_rewrite_is_refused_by_any_spelling_git_takes() {
    // Asserts HISTORY_NEVER_REWRITTEN.rewrite_refused.
    // Asserts HISTORY_NEVER_REWRITTEN.git_however_spelled.
    for cmd in [
        "git pull -r origin main",
        "git pull -qr",
        "git pull -rmerges",
        "git pull --rebase=merges origin main",
        "git pull --reb",
        "git pull --no-rebase --rebase",
        "git pull --squash origin main",
        "git -c pull.rebase=true pull",
        "git -c pull.rebase pull",
        "git -c Pull.Rebase=merges pull origin main",
        "git -c branch.main.rebase=true pull",
        "git -c core.editor=true rebase main",
        "git --git-dir /x/.git rebase main",
        "git --git-dir=/x/.git --work-tree /x rebase main",
        "git -c alias.r=rebase r main",
        "git merge --sq x",
        "git commit --am",
        "git commit -S3AC --amend",
        "git commit -am \"x\" --amend",
        "git commit \"--amend\"",
        "sleep 1 & git rebase main",
        "git \"rebase\" main",
        "sh -c \"git rebase main\"",
    ] {
        assert_eq!(broken(cmd), Some("history-rewrite"), "{cmd}");
    }
    for cmd in [
        "git pull --rebase=false",
        "git pull --rebase=No origin main",
        "git pull -rfalse",
        "git pull --rebase --no-rebase",
        "git pull -X rebase origin main",
        "git -c pull.rebase=true pull --no-rebase",
        "git -c pull.rebase=false pull",
        "git -c rebase.autostash=true pull",
        "git merge --squash --no-squash x",
        "git merge -m --squash x",
        "git commit -m --amend",
        "git commit --amend --no-amend",
        "git commit --squash HEAD~1",
        "git rebase --abort 2>&1",
        "git log --grep rebase",
        "git checkout rebase",
        "git --version # rebase",
    ] {
        assert_eq!(broken(cmd), None, "{cmd}");
    }
}
