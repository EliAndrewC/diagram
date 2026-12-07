//! 467 T02 (found by 451 T33, 2026-11-20): a Python program run from a script file is read by `walk_scripts` as one run from stdin
//! is - the command's own `cat > P <<EOF` before the run, else the file at the call - and by no other walk.

use super::super::{walk_judged, walk_scripts};

/// The program each write of a script walk carries, standing in `here`.
fn programs(cmd: &str, here: &str) -> Vec<Option<String>> {
    walk_scripts(cmd, Some(here), "", "/home/x")
        .targets
        .into_iter()
        .filter(|t| t.how == "shell" && t.program.is_some())
        .map(|t| t.program)
        .collect()
}

#[test]
fn a_script_that_writes_is_a_write_where_the_shell_stands() {
    let d = crate::tempdir::TempDir::new("guard-tree-t02");
    let s = d.display().to_string();
    let edit = "open('a.py', 'w').write('x')";
    std::fs::write(d.join("edit.py"), edit).unwrap();
    std::fs::write(d.join("read.py"), "print(open('a.py').read())").unwrap();
    std::fs::write(d.join("big.py"), " ".repeat((1 << 20) + 1) + edit).unwrap();
    std::fs::create_dir_all(d.join("dir.py")).unwrap();
    let want = Some(edit.to_owned());
    for cmd in [
        format!("python3 {s}/edit.py"),
        format!("python3 -u -W ignore -Wd -I {s}/edit.py arg"),
        format!("cd {s} && python3 edit.py"),
        format!("/usr/bin/python3.12 {s}/edit.py"),
        // the command's own heredoc is the text run, before a file of that name
        format!("cat > {s}/read.py <<'EOF'\n{edit}\nEOF\npython3 {s}/read.py"),
        format!("cat <<'EOF' > {s}/new.py\n{edit}\nEOF\npython3 {s}/new.py"),
    ] {
        // a heredoc's body holds its last line's newline
        let got: Vec<Option<String>> = programs(&cmd, "/w")
            .into_iter()
            .map(|p| p.map(|b| b.trim_end().to_owned()))
            .collect();
        assert_eq!(got, vec![want.clone()], "{cmd}");
    }
    for cmd in [
        format!("python3 {s}/read.py"),
        format!("python3 {s}/absent.py"),
        format!("python3 {s}/big.py"),
        format!("python3 {s}/dir.py"),
        "python3 $S/edit.py".to_owned(),
        format!("python3 -m json.tool {s}/edit.py"),
        format!("python3 -c 'print(1)' {s}/edit.py"),
        format!("python3 --version {s}/edit.py"),
        "python3 -W".to_owned(),
        format!("node {s}/edit.py"),
        // a `cat` heredoc with no file writes no script
        format!("cat <<'EOF'\n{edit}\nEOF\npython3 {s}/t.py"),
        format!("cat > {s}/u.py\npython3 {s}/u.py"),
    ] {
        assert_eq!(programs(&cmd, "/w"), Vec::<Option<String>>::new(), "{cmd}");
    }
    // only the script walk reads it; a program from stdin is judged by both
    let run = format!("python3 {s}/edit.py");
    assert!(walk_judged(&run, Some("/w"), "", "/home/x")
        .targets
        .iter()
        .all(|t| t.program.is_none()));
    assert_eq!(
        programs(&format!("python3 - < {s}/edit.py"), "/w"),
        vec![want]
    );
}

/// The writes (path, how) and the program of each target of a script walk standing in `here`.
fn targets(cmd: &str, here: &str) -> Vec<(Option<String>, &'static str, Option<String>)> {
    walk_scripts(cmd, Some(here), "", "/home/x")
        .targets
        .into_iter()
        .map(|t| (t.path, t.how, t.program.map(|b| b.trim_end().to_owned())))
        .collect()
}

/// 467 T33 (found by T02): a script written by `tee P <<EOF` is read as `cat > P <<EOF`'s is, its every file and `-a` alike; one
/// appended to (`cat >> P <<EOF`, `tee -a P <<EOF`) is the text before it - the command's own earlier heredoc, else the file at the
/// call - and the body after.
#[test]
fn a_script_teed_or_appended_is_read_whole() {
    let d = crate::tempdir::TempDir::new("guard-tree-t33");
    let s = d.display().to_string();
    let edit = "open('a.py', 'w').write('x')";
    let read = "print(open('a.py').read())";
    std::fs::write(d.join("edit.py"), format!("{edit}\n")).unwrap();
    std::fs::write(d.join("read.py"), format!("{read}\n")).unwrap();
    let want = Some(edit.to_owned());
    for cmd in [
        format!("tee {s}/t.py <<'EOF'\n{edit}\nEOF\npython3 {s}/t.py"),
        format!("tee -a {s}/t.py <<'EOF' >/dev/null\n{edit}\nEOF\npython3 {s}/t.py"),
        format!("tee {s}/x.py {s}/t.py <<'EOF'\n{edit}\nEOF\npython3 {s}/t.py"),
        format!("tee {s}/read.py <<'EOF'\n{edit}\nEOF\npython3 {s}/read.py"),
    ] {
        let got: Vec<Option<String>> = programs(&cmd, "/w")
            .into_iter()
            .map(|p| p.map(|b| b.trim_end().to_owned()))
            .collect();
        assert_eq!(got, vec![want.clone()], "{cmd}");
    }
    // appended: the writer before a reading body is in the program run
    let whole = Some(format!("{edit}\n{read}"));
    for cmd in [
        format!("cat >> {s}/edit.py <<'EOF'\n{read}\nEOF\npython3 {s}/edit.py"),
        format!("cat <<'EOF' >> {s}/edit.py\n{read}\nEOF\npython3 {s}/edit.py"),
        format!("tee -a {s}/edit.py <<'EOF'\n{read}\nEOF\npython3 {s}/edit.py"),
        format!("cat > {s}/n.py <<'EOF'\n{edit}\nEOF\ncat >> {s}/n.py <<'EOF'\n{read}\nEOF\npython3 {s}/n.py"),
    ] {
        let got: Vec<Option<String>> = programs(&cmd, "/w")
            .into_iter()
            .map(|p| p.map(|b| b.trim_end().to_owned()))
            .collect();
        assert_eq!(got, vec![whole.clone()], "{cmd}");
    }
    // a reading script appended to a reading file, and one appended to nothing, stay reads
    for cmd in [
        format!("cat >> {s}/read.py <<'EOF'\n{read}\nEOF\npython3 {s}/read.py"),
        format!("cat >> {s}/none.py <<'EOF'\n{read}\nEOF\npython3 {s}/none.py"),
        // `tee` with no file writes no script
        format!("tee <<'EOF'\n{edit}\nEOF\npython3 {s}/t.py"),
    ] {
        assert_eq!(programs(&cmd, "/w"), Vec::<Option<String>>::new(), "{cmd}");
    }
}

/// 467 T33 (found by T02): a script that writes only through `sys.argv[N]` writes the command's N-th word after the script, placed as
/// 451 T89 places a `-c` program's; one that writes otherwise stays a write where the shell stands.
#[test]
fn a_script_writes_the_word_its_argv_names() {
    let d = crate::tempdir::TempDir::new("guard-tree-t33-argv");
    let s = d.display().to_string();
    let argv = "import sys; open(sys.argv[2],'w').write('x')";
    std::fs::write(d.join("argv.py"), argv).unwrap();
    let body = Some(argv.to_owned());
    for cmd in [
        format!("python3 {s}/argv.py a /tmp/q/a.txt"),
        format!("python3 -I {s}/argv.py a /tmp/q/a.txt"),
        format!("cat > {s}/new.py <<'EOF'\n{argv}\nEOF\npython3 {s}/new.py a /tmp/q/a.txt"),
    ] {
        let got: Vec<_> = targets(&cmd, "/w")
            .into_iter()
            .filter(|(_, how, p)| *how != "named" || p.is_none())
            .filter(|(p, _, _)| p.as_deref() != Some(&format!("{s}/new.py")))
            .collect();
        let want = vec![
            (Some("/w".to_owned()), "read", body.clone()),
            (Some("/tmp/q/a.txt".to_owned()), "named", None),
        ];
        assert_eq!(got, want, "{cmd}");
    }
    // a word it cannot bind keeps the write where the shell stands
    let short = format!("python3 {s}/argv.py a");
    assert_eq!(
        targets(&short, "/w"),
        vec![(Some("/w".to_owned()), "shell", body)],
        "{short}"
    );
}

/// 467 T34: a script file's program reads a root it binds from its own arguments as the word the command passes (467 T06's
/// reading, before it given only to a `-c` program and a stdin `-` one).
#[test]
fn a_script_reads_a_root_from_its_own_arguments() {
    let d = crate::tempdir::TempDir::new("guard-tree-t34");
    let s = d.display().to_string();
    let body = "import sys\nr = sys.argv[1]\nopen(r + '/a.rs', 'w').write('x')\n";
    std::fs::write(d.join("w.py"), body).unwrap();
    let want = |w: &str| vec![Some(body.replace("sys.argv[1]", &format!("'{w}'")))];
    assert_eq!(
        programs(&format!("python3 {s}/w.py /dest"), "/w"),
        want("/dest")
    );
    assert_eq!(
        programs(&format!("python3 -W x -I {s}/w.py dest"), "/w"),
        want("/w/dest")
    );
    // no word for it, or one the walk cannot bind, leaves the program as written
    assert_eq!(
        programs(&format!("python3 {s}/w.py"), "/w"),
        vec![Some(body.to_owned())]
    );
    assert_eq!(
        programs(&format!("python3 {s}/w.py $UNSET_X"), "/w"),
        vec![Some(body.to_owned())]
    );
}

/// 477 T46 (2026-12-07, four refusals): a script at rest in the home directory's `.claude/hooks/` - the GM's own installed hooks and
/// tools, `issue_watch.py` among them - is run, not read: its text names what its subcommands may write (`install` registering hooks
/// in `~/.claude/settings.json`), which a run of another subcommand never touches. The command's own heredoc into that place is
/// still the text run.
#[test]
fn a_script_installed_in_the_homes_claude_hooks_is_not_read() {
    let d = crate::tempdir::TempDir::new("guard-tree-t46");
    let home = d.display().to_string();
    std::fs::create_dir_all(d.join(".claude/hooks")).unwrap();
    let edit = "open('a.py', 'w').write('x')";
    std::fs::write(d.join(".claude/hooks/tool.py"), edit).unwrap();
    std::fs::write(d.join("edit.py"), edit).unwrap();
    let walk = |cmd: &str| -> Vec<Option<String>> {
        walk_scripts(cmd, Some("/w"), "", &home)
            .targets
            .into_iter()
            .filter(|t| t.how == "shell" && t.program.is_some())
            .map(|t| t.program.map(|b| b.trim_end().to_owned()))
            .collect()
    };
    for cmd in [
        "python3 ~/.claude/hooks/tool.py".to_owned(),
        format!("python3 {home}/.claude/hooks/tool.py post x#1"),
        format!("cd {home}/.claude/hooks && python3 tool.py"),
    ] {
        assert_eq!(walk(&cmd), Vec::<Option<String>>::new(), "{cmd}");
    }
    for cmd in [
        format!("python3 {home}/edit.py"),
        format!("python3 {home}/.claude/hooks/../../edit.py"),
        format!("cat > {home}/.claude/hooks/new.py <<'EOF'\n{edit}\nEOF\npython3 ~/.claude/hooks/new.py"),
    ] {
        assert_eq!(walk(&cmd), vec![Some(edit.to_owned())], "{cmd}");
    }
}

/// 477 T52 (T46's widening): an installed script run with a subcommand documented as writing the settings (`issue_watch.py
/// install` registers its hooks in `~/.claude/settings.json`) is read as before, so its write stays a write; its read and post
/// subcommands are run, not read.
#[test]
fn an_installed_script_run_with_a_writing_subcommand_is_read() {
    let d = crate::tempdir::TempDir::new("guard-tree-t52");
    let home = d.display().to_string();
    std::fs::create_dir_all(d.join(".claude/hooks")).unwrap();
    let edit = "open('a.py', 'w').write('x')";
    std::fs::write(d.join(".claude/hooks/tool.py"), edit).unwrap();
    let walk = |cmd: &str| -> Vec<Option<String>> {
        walk_scripts(cmd, Some("/w"), "", &home)
            .targets
            .into_iter()
            .filter(|t| t.how == "shell" && t.program.is_some())
            .map(|t| t.program.map(|b| b.trim_end().to_owned()))
            .collect()
    };
    for cmd in [
        "python3 ~/.claude/hooks/tool.py install".to_owned(),
        "python3 ~/.claude/hooks/tool.py 'install' --check".to_owned(),
        format!("python3 -u {home}/.claude/hooks/tool.py install"),
        format!("cd {home}/.claude/hooks && python3 tool.py uninstall"),
    ] {
        assert_eq!(walk(&cmd), vec![Some(edit.to_owned())], "{cmd}");
    }
    for sub in [
        "show x#1",
        "post x#1 < reply.md",
        "start x#1",
        "inbox",
        "status",
        "--help",
        "",
    ] {
        let cmd = format!("python3 ~/.claude/hooks/tool.py {sub}");
        assert_eq!(walk(&cmd), Vec::<Option<String>>::new(), "{cmd}");
    }
}
