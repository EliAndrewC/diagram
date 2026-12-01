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
        // a heredoc not written by `cat`, and a `cat` heredoc with no file, write no script
        format!("tee {s}/t.py <<'EOF'\n{edit}\nEOF\npython3 {s}/t.py"),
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
