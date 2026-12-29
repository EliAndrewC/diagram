// The runner over seeded scans, and the readers over a small tree.

use super::*;

fn clean(_: &std::path::Path) -> Vec<String> {
    Vec::new()
}

fn red(_: &std::path::Path) -> Vec<String> {
    vec!["a dead link".to_owned(), "another".to_owned()]
}

fn falls(_: &std::path::Path) -> Vec<String> {
    panic!("seeded")
}

// Would catch a red scan passed over, or one that fell counted as clean.
#[test]
fn a_red_scan_and_one_that_panicked_are_named_and_the_clean_are_counted() {
    let at = std::path::Path::new("/none");
    let two: [Scan; 2] = [("a", clean), ("b", clean)];
    let green = run(&two, at);
    assert_eq!(
        (green.code, green.stdout.as_str()),
        (0, "tree-scans: all 2 scans clean\n")
    );
    let three: [Scan; 3] = [("a", clean), ("b", red), ("c", falls)];
    let Outcome { stderr, code, .. } = run(&three, at);
    assert_eq!(code, 1);
    assert_eq!(stderr, "tree-scans: b: a dead link\ntree-scans: b: another\ntree-scans: c: the scan panicked; its words are above\ntree-scans: 2 of 3 scans red: b, c\n");
}

#[test]
fn another_tool_s_refusal_is_a_problem_and_so_is_one_that_cannot_run() {
    assert!(told(Ok::<_, String>((0, "fine".to_owned()))).is_empty());
    assert_eq!(told(Ok::<_, String>((1, "stale\n".to_owned()))), ["stale"]);
    assert_eq!(told(Err("gone")), ["it cannot be asked: gone"]);
}

// Catches a walk that stops at the first level or enters a linked directory, and a file that is gone read as anything but nothing.
#[test]
fn the_readers_take_a_tree_as_it_stands() {
    let dir = crate::checks::scratch("scans-readers");
    std::fs::create_dir_all(dir.join("x/y")).unwrap();
    std::os::unix::fs::symlink(dir.join("x"), dir.join("linked")).unwrap();
    assert_eq!(
        dirs_under(&dir),
        [dir.to_path_buf(), dir.join("x"), dir.join("x/y")]
    );
    std::fs::write(dir.join("a"), "one\r\ntwo").unwrap();
    assert_eq!(read(&dir.join("a")), "one\ntwo");
    assert_eq!(read(&dir.join("absent")) + &makefile(&dir), "");
    assert!(re("^a$").is_match("a").unwrap());
}
