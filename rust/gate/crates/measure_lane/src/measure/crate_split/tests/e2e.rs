// The build with the real git, cargo and GNU time, which the other tests stand in for: the copy of a commit, and a rustc's peak logged by the
// wrapper cargo runs it under.

use std::process::Command;

use super::{ask, placed, workspace};

#[test]
fn a_real_build_of_a_commit_s_copy_logs_each_rustc_s_peak() {
    let repo = crate::checks::scratch("crate-split-build");
    placed(&repo, &workspace("rust"));
    let words = "init -q;add -A;-c user.name=t -c user.email=t@t commit -qm c";
    for args in words.split(';') {
        let mut git = Command::new("git");
        let done = git.arg("-C").arg(&*repo).args(args.split(' ')).status();
        assert!(done.unwrap().success(), "{args}");
    }
    // written after the commit: the copy does not hold it
    std::fs::write(repo.join("rust/late"), "").unwrap();
    let work = crate::checks::scratch("crate-split-real");
    std::fs::write(work.join("done"), "clean1\nclean2\n").unwrap();
    let cargo = option_env!("CARGO").unwrap_or("cargo");
    let (w, r) = (work.display().to_string(), repo.display().to_string());
    let built = ask(&[
        "build", "--work", &w, "--repo", &r, "--rev", "HEAD", "--crates", "a", "--cargo", cargo,
    ]);
    assert_eq!(built.code, 0, "{}", built.stderr);
    assert!(!work.join("src/rust/late").exists());
    let said = &built.stdout;
    let peak = said.lines().find_map(|l| l.strip_prefix("| a | test | "));
    let peak: f64 = peak.unwrap().trim_end_matches(" |").parse().unwrap();
    assert!(peak > 0.0, "{said}");
}
