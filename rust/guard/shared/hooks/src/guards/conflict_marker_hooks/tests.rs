// The decider over a repository held in memory, with its files on disk. `e2e.rs` holds the cases that need the real git, and
// `tests/hooks/test-conflict-marker-hooks.sh` tests the hook as a session runs it.

use serde_json::json;

use super::{
    asked, assigns, conflicted, decide, declares_exemption, exemption_reason, expand, has_conflict,
    judge, staged_by,
};
use crate::protocol::{Answer, Event};
use karo_os::session::Session;

mod e2e;

fn triple() -> String {
    format!(
        "{} HEAD\nmine\n{}\ntheirs\n{} other\n",
        "<".repeat(7),
        "=".repeat(7),
        ">".repeat(7)
    )
}

// The repository is held in memory: no process is started, and the guard's own questions to git are answered from it.
fn git(dir: &str, args: &[&str]) {
    assert!(karo_os::testkit::git::run(dir, args).ok(), "git {args:?}");
}

// A repository with a tracked file, committed clean.
fn repo(tag: &str) -> karo_os::tempdir::Held<String> {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-conflict-{tag}"));
    std::fs::create_dir_all(d.join("sub")).unwrap();
    let at = d.canonicalize().unwrap().to_string_lossy().into_owned();
    git(&at, &["init", "-q", "-b", "main"]);
    std::fs::write(d.join("a.md"), "base\n").unwrap();
    std::fs::write(d.join("sub/ok.md"), "clean\n").unwrap();
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "one"]);
    let held = at;
    d.hold(held)
}

fn run(cmd: &str, at: &str) -> Vec<Answer> {
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_input": {"command": cmd}}),
    };
    judge(&e, &Session::from_input(&e.input), at)
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

// Asserts CONFLICT_MARKERS_NEVER_STAGED.conflict_refused.
#[test]
fn only_the_triple_in_order_at_column_zero_is_a_conflict() {
    let t = triple();
    let (open, mid, close) = ("<".repeat(7), "=".repeat(7), ">".repeat(7));
    assert!(has_conflict(&t) && has_conflict(&format!("doc\n\n```\n{t}```\n")));
    assert!(
        !has_conflict(&format!("A heading\n{mid}\n\ntext\n"))
            && !has_conflict(&format!("{open} is what git writes\n"))
    );
    let indented = t
        .lines()
        .map(|l| format!("    {l}"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(!has_conflict(&indented) && !has_conflict(&format!("{close} x\n{mid}\n{open} y\n")));
}

// Asserts CONFLICT_MARKERS_NEVER_STAGED.file_declares.
#[test]
fn a_file_exempts_itself_only_with_a_real_declaration_near_its_top() {
    let t = triple();
    assert!(!has_conflict(&format!(
        "CONFLICT_MARKERS_OK: this doc must show one\n{t}"
    )));
    assert!(!has_conflict(&format!(
        "# CONFLICT_MARKERS_OK: a fixture that must hold one\n{t}"
    )));
    assert!(has_conflict(&format!("CONFLICT_MARKERS_OK: x\n{t}")));
    assert!(has_conflict(&format!(
        "a doc saying to put `CONFLICT_MARKERS_OK: <reason>` here\n{t}"
    )));
    assert!(has_conflict(&format!(
        "CONFLICT_MARKERS_OK: <reason> goes here\n{t}"
    )));
    assert!(has_conflict(&format!(
        "{}CONFLICT_MARKERS_OK: too far down to count\n{t}",
        "\n".repeat(40)
    )));
    assert!(!declares_exemption("nothing here"));
}

// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
#[test]
fn a_commands_assignments_expand_into_its_paths() {
    let words = |s: &str| s.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
    let vars = assigns(&words("then export -x CL=/z D=/y")).unwrap();
    assert_eq!(expand("$CL/a ${D}/b $E $DD", &vars), "/z/a /y/b $E $DD");
    let runs = ["D=x git", "2D=x", "=y", "a-b=c"];
    assert!(runs.iter().all(|cmd| assigns(&words(cmd)).is_none()));
}

// Asserts CONFLICT_MARKERS_NEVER_STAGED.conflict_refused.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
#[test]
fn git_is_asked_what_would_be_staged() {
    let at = repo("add");
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    assert!(refused(&run("git add -A", &at), "a.md"));
    assert!(refused(
        &run(&format!("CL={at}; git -C $CL add -A"), "/"),
        "still carries a merge conflict"
    ));
    assert!(refused(&run("cd sub; git -C .. add -A", &at), "a.md"));
    // git by its path or behind a `\\` is git; a name that only ends in git is not
    assert!(refused(&run("/usr/bin/git add -A", &at), "a.md"));
    assert!(refused(&run("command \\git add -A", &at), "a.md"));
    assert!(run("/tmp/mygit add -A", &at).is_empty());
    assert!(run("git add sub/ok.md", &at).is_empty());
    assert!(run("cd sub && git add .", &at).is_empty());
    // a commit of two files or more asks a `git grep`, which the git in memory does not know: `e2e.rs` holds that case
    git(&at, &["add", "a.md"]);
    let got = run("git commit -m \"b.md named here\" && echo done", &at);
    assert!(refused(&got, "a.md") && !refused(&got, "b.md"));
}

// Asserts CONFLICT_MARKERS_NEVER_STAGED.conflict_refused.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
#[test]
fn a_commit_is_judged_by_what_it_carries() {
    let at = repo("commit");
    assert!(run("git commit -m clean", &at).is_empty());
    assert!(staged_by("git commit -m 'a.md' --author 'x'", &at).is_empty());
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    assert!(run("git commit -m x", &at).is_empty());
    assert!(refused(&run("git commit -am wip", &at), "a.md"));
    assert!(refused(&run("git commit --all -m wip", &at), "a.md"));
    assert!(refused(&run("git commit -m wip -- a.md", &at), "a.md"));
    assert!(run("git commit -m wip -- sub/ok.md", &at).is_empty());
}

// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
#[test]
fn only_a_real_add_or_commit_is_read() {
    let at = repo("shapes");
    assert!(staged_by("git -C /somewhere", &at).is_empty());
    assert!(run("echo add; git add sub/ok.md", &at).is_empty());
    std::fs::remove_file(format!("{at}/sub/ok.md")).unwrap();
    assert!(run("git add -A", &at).is_empty());
    for cmd in [
        "",
        "ls",
        "echo git add",
        "git -C",
        "git status add",
        "echo 'git add",
    ] {
        assert!(run(cmd, &at).is_empty(), "{cmd}");
    }
    assert!(staged_by("git -c a=b add missing.md", &at).is_empty());
    assert!(staged_by("git -C /no/such/repo add -A", &at).is_empty());
    assert!(conflicted(
        &["/no/such/file".to_owned(), at.clone()]
            .into_iter()
            .collect()
    )
    .is_empty());
}

// Asserts CONFLICT_MARKERS_NEVER_STAGED.conflict_refused.
#[test]
fn the_escape_needs_a_reason_and_the_entry_reads_the_cwd() {
    let at = repo("esc");
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    assert!(run(
        "git add -A  # CONFLICT_MARKERS_OK: a fixture holding one",
        &at
    )
    .is_empty());
    assert!(refused(
        &run("git add -A  # CONFLICT_MARKERS_OK", &at),
        "with no reason"
    ));
    let one = run("git add a.md", &at);
    assert!(refused(&one, "BLOCKED: this would stage"));
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_input": {"command": "echo hi"}}),
    };
    assert!(decide(&e, &Session::from_input(&e.input)).is_empty());
}

// A resolution by hand that deleted the closer but left the opener and the middle is still a conflict, as is an opener and a
// closer with the middle gone. A lone marker is prose.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.conflict_refused.
#[test]
fn a_half_removed_conflict_is_still_one() {
    let (open, mid, close) = ("<".repeat(7), "=".repeat(7), ">".repeat(7));
    assert!(has_conflict(&format!(
        "parts\n\n{open} HEAD\n### T575\n{mid}\n### T576\n\nbody\n\n{open} HEAD\n### T572\n"
    )));
    assert!(has_conflict(&format!("{open} HEAD\nmine\n{close} other\n")));
    assert!(has_conflict(&format!("{mid}\ntheirs\n{close} other\n")));
    assert!(!has_conflict(&format!("{open} HEAD\nmine\n")));
    assert!(!has_conflict(&format!("{close} x\n{mid}\n{open} y\n")));
}

// A commit is judged by what its index holds: a conflict staged and then mended in the work tree alone is refused, by `-m` as by
// the `--no-edit` that ends a merge.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
#[test]
fn a_commit_reads_the_index() {
    let r = repo("index");
    let at = r.as_str();
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    git(at, &["add", "a.md"]);
    std::fs::write(format!("{at}/a.md"), "mended in the tree only\n").unwrap();
    assert!(refused(&run("git commit -m x", at), "a.md"));
    assert!(refused(&run("git commit --no-edit", at), "a.md"));
    // -a and a named path take the mended work-tree copy, not the staged one
    assert!(run("git commit -am x", at).is_empty());
    assert!(run("git commit -m x -- a.md", at).is_empty());
    git(at, &["add", "a.md"]);
    assert!(run("git commit -m x", at).is_empty());
    // a conflict in the work tree alone, committed by -a, is still refused
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    assert!(refused(&run("git commit -am x", at), "a.md"));
}

// A cluster of short flags that ends in `m` or `F` takes the next word as its message or file. Were the `x` of `-am x` read as a
// path, the commit's index would go unread.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
#[test]
fn a_clusters_message_is_not_a_path() {
    let words = |s: &str| s.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
    assert!(asked(&words("-am x")).paths.is_empty());
    assert!(asked(&words("-aF msg.txt")).paths.is_empty());
    assert!(asked(&words("--message x -a")).paths.is_empty());
    assert_eq!(asked(&words("-m x -- a.md")).paths, ["a.md"]);
    assert_eq!(asked(&words("-a a.md")).paths, ["a.md"]);
}

// The other spellings that stage a conflict - on a later line, `git stage`, an option before the verb, a subshell, a string a
// shell runs - and an add from a subdirectory, whose paths git names from the repository's top.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
#[test]
fn every_spelling_of_an_add_is_read() {
    let r = repo("spelled");
    let at = r.as_str();
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    let passed: Vec<&str> = [
        "git status\ngit add -A",
        "git status &\ngit add -A",
        "git stage -A",
        "git --no-pager add -A",
        "git --git-dir .git add -A",
        "git -C sub -C .. add -A",
        "(git add -A)",
        "(cd sub && ls); git add .",
        "{ git add -A; }",
        "echo $(git add -A)",
        "if true; then git add -A; fi",
        "bash -c 'git add -A'",
        "bash -c 'cd sub; ls'; git add .",
        "bash --norc -euo pipefail -c \"cd sub\ngit -C .. add -A\"",
        "bash --rcfile x -c 'git add -A'",
        "env X=1 /bin/sh -lc 'git status; git add -A'",
        "eval 'git add -A'",
        "eval cd sub; git add ..",
        "bash <<'E'\ngit add -A\nE",
        "bash -s <<E\ncd sub\ngit add ..\nE",
        "bash -s x <<E\ngit add -A\nE",
        "cat <<'E' | bash\ngit add -A\nE",
        "bash run.sh git add -A",
        "echo 'git add -A' | bash",
        "bash <<< 'git add -A'",
        "echo a.md | xargs git add",
        "echo a.md | xargs -I{} git add {}",
        "cat > /tmp/x.sh <<'E'\ngit add -A\nE\nbash /tmp/x.sh",
        "tee -a /tmp/x.sh <<'E'\ngit add -A\nE\n/tmp/x.sh",
        "echo ls >/tmp/x.sh; (echo 'git add -A' >> /tmp/x.sh); . /tmp/x.sh",
        "# don't stop\ngit add -A\n# that's all",
        "git add -A # don't",
        "git add -A > /tmp/log 2>&1",
        "cd sub && git add -A",
        "cd sub && git add ../a.md",
        "cd sub && git commit -am wip",
        "git commit -m \"#1\" -a",
        "git commit -m \"it's\" -a",
    ]
    .into_iter()
    .filter(|cmd| !refused(&run(cmd, at), "a.md"))
    .collect();
    assert!(passed.is_empty(), "{passed:#?}");
    git(at, &["add", "a.md"]);
    std::fs::write(format!("{at}/a.md"), "mended in the tree only\n").unwrap();
    // a redirect is no path the commit names, so its staged copies are read
    let heredoc = "cd sub && git commit -F - <<'E' > /tmp/log\nmsg\nE";
    assert!(refused(&run(heredoc, at), "a.md"));
}

// What stages nothing of the conflict passes: a heredoc's text that no shell runs, a quoted command, a clean path by each
// spelling, a `cd` that holds past a line's end. Strings nested past the reader's depth end the reading.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
#[test]
fn a_command_that_stages_no_conflict_passes_by_every_spelling() {
    let r = repo("clean-spelled");
    let at = r.as_str();
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    let deep = format!("{}git add -A", "eval ".repeat(20));
    let stopped: Vec<&str> = [
        "cat > /tmp/x <<'E'\ngit add -A\nE",
        "echo 'git status\ngit add -A'",
        "grep -c 'git add -A' f",
        "bash run.sh 'git add -A'",
        "echo 'git add -A' > /tmp/x.sh; echo ls > /tmp/x.sh; bash /tmp/x.sh",
        "echo 'git add -A' > /tmp/x.sh; bash /tmp/y.sh",
        "cat > /tmp/x.py <<'E'\n#!/usr/bin/python3\ngit add -A\nE\n/tmp/x.py",
        "bash -c",
        "bash # git add",
        "git --no-pager stage sub/ok.md",
        "git --no-pager # add",
        "cd sub\ngit add .",
        "(cd sub && git add .)",
        "bash -c 'cd sub && git add .'",
        "eval 'cd sub'; git add .",
        "git status\ngit add sub/ok.md",
        deep.as_str(),
    ]
    .into_iter()
    .filter(|cmd| !run(cmd, at).is_empty())
    .collect();
    assert!(stopped.is_empty(), "{stopped:#?}");
}

// The files are read before the command runs, so an add of a file that the same command resolves passes, where nothing in the
// command commits. The next commit reads the staged copy, whatever the resolution did.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.conflict_refused.
#[test]
fn an_add_of_a_file_the_command_resolves_passes() {
    let r = repo("resolves");
    let at = r.as_str();
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    let stopped: Vec<&str> = [
        "sed -i '/^<<<<<<< /d' a.md && git add a.md",
        "perl -0pi -e 's/x/y/' a.md; git add -A",
        "printf 'resolved\\n' > a.md && git add -- a.md",
        "python3 - <<'E'\np='a.md'\ns=open(p).read()\nopen(p,'w').write(s)\nE\ngit add a.md",
        "cd sub && sed -i d ../a.md && git add ..",
        "git checkout --ours a.md && git add a.md",
        "git checkout HEAD -- a.md && git add a.md",
        "sed -i d a.md && git add a.md && make builder-done T=T93",
    ]
    .into_iter()
    .filter(|cmd| !run(cmd, at).is_empty())
    .collect();
    assert!(stopped.is_empty(), "{stopped:#?}");
}

// What is still refused: a commit in the same command, by any verb that makes one, a write of another file, a read, and an
// append, which leaves the markers standing.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.conflict_refused.
#[test]
fn an_add_the_command_does_not_resolve_or_also_commits_is_refused() {
    let r = repo("unresolved");
    let at = r.as_str();
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    let passed: Vec<&str> = [
        "sed -i d a.md && git add a.md && git commit -m x",
        "sed -i d a.md && git commit -am x",
        "sed -i d a.md && git add a.md && git merge --continue",
        "sed -i d a.md && git add a.md && git cherry-pick --continue",
        "sed -i d sub/ok.md && git add -A",
        "sed -n 1,9p a.md; git add a.md",
        "echo more >> a.md && git add a.md",
    ]
    .into_iter()
    .filter(|cmd| !refused(&run(cmd, at), "a.md"))
    .collect();
    assert!(passed.is_empty(), "{passed:#?}");
}

// An add passed on a resolution that failed is caught at the commit, and at a `--continue`, which commits the index too.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
#[test]
fn a_continue_reads_the_index_as_a_commit_does() {
    let r = repo("continue");
    let at = r.as_str();
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    git(at, &["add", "a.md"]);
    let all = ["merge", "cherry-pick", "revert", "rebase", "am"];
    let passed: Vec<&str> = all
        .into_iter()
        .filter(|verb| !refused(&run(&format!("git {verb} --continue"), at), "a.md"))
        .collect();
    assert!(passed.is_empty(), "{passed:#?}");
    assert!(run("git merge --abort # add", at).is_empty());
    std::fs::write(format!("{at}/a.md"), "resolved\n").unwrap();
    git(at, &["add", "a.md"]);
    assert!(run("git merge --continue", at).is_empty());
}

// An option's value is no path the commit names. Were the `HEAD` of `-C HEAD` read as one, the commit's staged copies would go
// unread, and they are what catches an add passed on a failed resolution.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
#[test]
fn a_commits_option_value_is_not_a_path() {
    let r = repo("valued");
    let at = r.as_str();
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    git(at, &["add", "a.md"]);
    std::fs::write(format!("{at}/a.md"), "mended in the tree only\n").unwrap();
    let passed: Vec<&str> = [
        "git commit -C HEAD",
        "git commit -c HEAD",
        "git commit --reuse-message HEAD",
        "git commit --reedit-message HEAD",
        "git commit --fixup HEAD",
        "git commit --squash HEAD",
        "git commit -t msg.txt",
        "git commit --template msg.txt",
        "git commit -m x --trailer a:b",
        "git commit -m x --cleanup strip",
    ]
    .into_iter()
    .filter(|cmd| !refused(&run(cmd, at), "a.md"))
    .collect();
    assert!(passed.is_empty(), "{passed:#?}");
}

// Each of `cmds` run at `at` that is judged other than `refuse` says, so a red names every one.
fn misjudged<'a>(cmds: &[&'a str], at: &str, refuse: bool) -> Vec<&'a str> {
    let wrong = |cmd: &&&str| run(cmd, at).is_empty() == refuse;
    cmds.iter().filter(wrong).copied().collect()
}

// A Markdown, HTML, C or SQL file declares itself in its own comment form, and the comment's closer is no word of the reason.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.file_declares.
#[test]
fn a_file_declares_itself_in_its_own_comment_form() {
    let wrong: Vec<&str> = [
        ("<!-- CONFLICT_MARKERS_OK: one whole -->", Some("one whole")),
        ("  <!--CONFLICT_MARKERS_OK: shows one-->", Some("shows one")),
        ("/* CONFLICT_MARKERS_OK: shows one */", Some("shows one")),
        ("-- CONFLICT_MARKERS_OK: shows one", Some("shows one")),
        ("<!-- CONFLICT_MARKERS_OK: shows -->", None),
        // two words under eight characters are no reason
        ("<!-- CONFLICT_MARKERS_OK: a b -->", None),
        ("/* CONFLICT_MARKERS_OK: shows */", None),
        ("<!-- CONFLICT_MARKERS_OK: <reason> -->", None),
        ("<!-- say CONFLICT_MARKERS_OK: shows one -->", None),
    ]
    .into_iter()
    .filter_map(|(line, why)| (exemption_reason(line).as_deref() != why).then_some(line))
    .collect();
    assert_eq!(wrong, [""; 0]);
}

// An `a` in an attached message, or past a `--`, is no `-a`, so the staged copies are read. A path spelled like the message is a
// path all the same.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
#[test]
fn only_a_commits_own_a_flag_restages_the_tree() {
    let r = repo("all-flag");
    let at = r.as_str();
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    git(at, &["add", "a.md"]);
    std::fs::write(format!("{at}/a.md"), "mended in the tree only\n").unwrap();
    let refused = [
        "git commit -m\"a fix\"",
        "git commit -qm\"a fix\"",
        "git commit -Fa.txt",
        "git commit -Sabc -m x",
        "git commit -uall -m x",
        "git commit -m x --",
        "git commit -m -a",
        "git commit --message=-a",
    ];
    assert_eq!(misjudged(&refused, at, true), [""; 0]);
    let passed = [
        "git commit -am x",
        "git commit -qam\"fix\"",
        "git commit -vaF msg.txt",
        "git commit -m\"team\" a.md",
        "git commit -m a.md a.md",
    ];
    assert_eq!(misjudged(&passed, at, false), [""; 0]);
}

// Each assignment holds from where it stands to the next of its name, and a subshell's ends with it. A name is read whole.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
#[test]
fn assignments_are_followed_as_a_shell_follows_them() {
    let r = repo("assigned");
    let at = r.as_str();
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    let refused = [
        "D=sub; DIR=.; git -C $DIR add -A",
        "D=.; git -C $D add .; D=sub; git -C $D add .",
        "D=.; (D=sub; ls); git -C $D add -A",
        "D=.; bash -c 'D=sub'; git -C $D add -A",
        "A=.; B=$A/sub/..; git -C ${B} add -A",
        "export D=.; D=sub true; git -C $D add -A",
        "if true; then D=.; fi; git -C $D add -A",
        "eval D=.; git -C \"$D\" add -A",
        "D=sub; D=. bash -c 'git -C $D add -A'",
        "env D=. bash -c 'git -C $D add -A'",
    ];
    assert_eq!(misjudged(&refused, at, true), [""; 0]);
    let passed = [
        "D=.; DIR=sub; git -C $DIR add .",
        "D=sub; git -C $D add .; D=.; git -C $D status",
        "D=sub; (D=.; ls); git -C $D add .",
    ];
    assert_eq!(misjudged(&passed, at, false), [""; 0]);
}

// A change made after the add resolves nothing that the add staged. One between two adds of the file does.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.conflict_refused.
#[test]
fn a_change_after_the_add_is_no_resolution() {
    let r = repo("after-add");
    let at = r.as_str();
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    let refused = [
        "git add a.md && sed -i d a.md",
        "git add a.md; git checkout HEAD -- a.md",
        "git add a.md; sed -i d a.md; git add sub/ok.md",
        "git add -A; printf 'x\\n' > a.md",
    ];
    assert_eq!(misjudged(&refused, at, true), [""; 0]);
    let passed = [
        "git add a.md; sed -i d a.md; git add a.md",
        "sed -i d a.md; git add a.md; sed -i d a.md",
        "git add sub/ok.md; sed -i d a.md; git add a.md",
        "sed -i d a.md; bash -c 'git add a.md'",
        "D=sub; sed -i d a.md; git -C $D add ..",
    ];
    assert_eq!(misjudged(&passed, at, false), [""; 0]);
}

// A file that an earlier add of the same command stages again is judged by the copy on disk, which that add takes, and not by its
// old staged one. An add of another file, or one after the commit, mends nothing.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
#[test]
fn a_file_added_again_before_the_commit_is_judged_by_its_new_copy() {
    let r = repo("readded");
    let at = r.as_str();
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    git(at, &["add", "a.md"]);
    std::fs::write(format!("{at}/a.md"), "mended\n").unwrap();
    let passed = [
        "git add a.md && git commit -m x",
        "git add -A; git commit -m x",
        "cd sub && git add .. && git commit -m x",
        "git add a.md && git merge --continue",
    ];
    assert_eq!(misjudged(&passed, at, false), [""; 0]);
    let refused = [
        "git add sub/ok.md && git commit -m x",
        "git commit -m x; git add a.md",
        "git add --dry-run a.md && git commit -m x",
    ];
    assert_eq!(misjudged(&refused, at, true), [""; 0]);
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    assert_eq!(misjudged(&passed, at, true), [""; 0]);
}

// A commit naming paths takes those alone, `-i` the other staged files too, and a dry run stages and commits nothing.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
#[test]
fn only_what_the_command_takes_is_read() {
    let r = repo("taken");
    let at = r.as_str();
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    git(at, &["add", "a.md"]);
    std::fs::write(format!("{at}/sub/ok.md"), "clean still\n").unwrap();
    let passed = [
        "git commit sub/ok.md -m x",
        "git commit -m x -- sub/ok.md",
        "git commit --dry-run -m x",
        "git add --dry-run -A",
        "git add -n .",
        "git add -An",
    ];
    assert_eq!(misjudged(&passed, at, false), [""; 0]);
    let refused = [
        "git commit -i sub/ok.md -m x",
        "git commit --include sub/ok.md -m x",
        "git commit -m x a.md",
        "git commit -n -m x",
        "git commit -m --dry-run",
    ];
    assert_eq!(misjudged(&refused, at, true), [""; 0]);
}

// The refusal states the least each reason may be, which for the one in the command is the escape rule's.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.conflict_refused.
#[test]
fn the_refusal_states_each_reasons_floor() {
    let r = repo("floor");
    let at = r.as_str();
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    let got = run("git add a.md", at);
    assert!(refused(
        &got,
        "CONFLICT_MARKERS_OK: <reason: 2+ words, 8+ characters>`"
    ));
    assert!(refused(&got, "(same floor)"));
    assert!(!refused(&got, "Either reason"));
}

// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
// Catches a path read as the value of `-S` or `-u`, which take theirs in their own word alone.
#[test]
fn a_path_after_a_flag_whose_value_is_its_own_word_is_a_path() {
    let words = |s: &str| s.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
    assert_eq!(asked(&words("-S a.md")).paths, ["a.md"]);
    assert_eq!(asked(&words("-qu a.md")).paths, ["a.md"]);
}

// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
// Catches a staged removal, which has no staged copy to read, taken for a conflict, and a question asked where no directory stands.
#[test]
fn a_staged_removal_holds_no_conflict() {
    let r = repo("removed");
    let at = r.as_str();
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    git(at, &["add", "a.md"]);
    git(at, &["rm", "-q", "--cached", "a.md"]);
    std::fs::remove_file(format!("{at}/a.md")).unwrap();
    assert!(run("git commit -m x", at).is_empty());
    assert!(!super::in_repo("/no/such/tree", &["show", ":sub/ok.md"]).ok());
}

// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
// Catches a dry add read as one that stages again, a `1>>` read as a write over the script, a `)` that closes no subshell losing the
// rest of the command, and an `--init-file`'s value read as the script.
#[test]
fn a_dry_add_an_append_a_bare_close_and_an_init_file_are_read_as_the_shell_reads_them() {
    let r = repo("shell-forms");
    let at = r.as_str();
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    let stopped = [
        "git add a.md; sed -i d a.md; git add -n a.md",
        "case x in x) git add -A;; esac",
        "bash --init-file x -c 'git add -A'",
    ];
    assert_eq!(misjudged(&stopped, at, true), [""; 0]);
    let passed = ["echo 'cd sub' > /tmp/x.sh; echo 'git add .' 1>> /tmp/x.sh; . /tmp/x.sh"];
    assert_eq!(misjudged(&passed, at, false), [""; 0]);
}

// Asserts CONFLICT_MARKERS_NEVER_STAGED.conflict_refused.
// Catches a refusal that names only the first of two files in conflict.
#[test]
fn every_file_in_conflict_is_named() {
    let at = repo("two");
    for f in ["a.md", "sub/ok.md"] {
        std::fs::write(format!("{}/{f}", *at), triple()).unwrap();
    }
    let got = run("git add -A", &at);
    assert!(refused(&got, "a.md") && refused(&got, "sub/ok.md"));
}

// A commit takes a staged file as it is staged, whatever its copy on disk holds: one in conflict there alone is refused only by a
// command that takes that copy.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
#[test]
fn a_conflict_on_disk_alone_is_not_what_a_commit_takes() {
    let r = repo("disk-alone");
    let at = r.as_str();
    std::fs::write(format!("{at}/a.md"), "resolved\n").unwrap();
    git(at, &["add", "a.md"]);
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    std::fs::write(format!("{at}/sub/ok.md"), "clean still\n").unwrap();
    let passed = [
        "git commit -m x",
        "git merge --continue",
        "git add sub/ok.md && git commit -m x",
        "git commit -i sub/ok.md -m x",
    ];
    assert_eq!(misjudged(&passed, at, false), [""; 0]);
    let refused = [
        "git commit -am x",
        "git commit -m x a.md",
        "git commit -i a.md -m x",
        "git add a.md && git commit -m x",
        "git commit -m x; git add a.md",
    ];
    assert_eq!(misjudged(&refused, at, true), [""; 0]);
    // removed from the index and left on disk
    git(at, &["rm", "-q", "--cached", "-f", "a.md"]);
    let passed = ["git commit -m x", "git commit -am x"];
    assert_eq!(misjudged(&passed, at, false), [""; 0]);
    let refused = ["git commit -m x a.md", "git add a.md && git commit -am x"];
    assert_eq!(misjudged(&refused, at, true), [""; 0]);
}

// `-i` commits what is staged beside the paths it names, whose copies it takes from the disk.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
// Catches a file staged with its markers and mended on disk alone, committed by `-i` with nothing reading its staged copy.
#[test]
fn a_commit_with_include_reads_the_staged_copies_beside_its_paths() {
    let r = repo("include");
    let at = r.as_str();
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    git(at, &["add", "a.md"]);
    std::fs::write(format!("{at}/a.md"), "mended in the tree only\n").unwrap();
    std::fs::write(format!("{at}/sub/ok.md"), "clean still\n").unwrap();
    let refused = [
        "git commit -i sub/ok.md -m x",
        "git commit --include sub/ok.md -m x",
    ];
    assert_eq!(misjudged(&refused, at, true), [""; 0]);
    let passed = ["git commit -i a.md -m x", "git commit sub/ok.md -m x"];
    assert_eq!(misjudged(&passed, at, false), [""; 0]);
}

// Catches a variable built from itself growing without end (S1833).
// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
#[test]
fn a_variable_built_from_itself_is_put_in_within_bounds() {
    let mut vars = assigns(&["p=ab".to_owned(), "D=/y".to_owned()]).unwrap();
    for _ in 0..60 {
        let p = expand("$p$p", &vars);
        vars.insert("p".to_owned(), p);
    }
    assert!(vars["p"].len() <= 2 * karo_text::room::PUT_IN);
    assert_eq!(expand("$D/a", &vars), "/y/a");
}
