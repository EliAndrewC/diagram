// The files that keep the coordinator's tree behind `staging`.

// Which files git itself counts as changed, ignored or moved is the question, so the real git is asked.
mod e2e {
    use std::path::Path;
    use std::process::Command;

    use karo_os::tempdir::TempDir;

    use super::super::{command, stopping};

    fn git(dir: &Path, args: &[&str]) {
        let ran = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&ran.stderr);
        assert!(ran.status.success(), "{args:?}: {err}");
    }

    fn write(d: &Path, rel: &str, text: &str) {
        let at = d.join(rel);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }

    // Two files stop the checkout: a queue file that the tip holds and the tree has an uncommitted copy of, and a rulings file that both
    // change. An edit of a file the tip does not change, an ignored file and an unrelated untracked one stop nothing.
    #[test]
    fn the_files_a_checkout_of_the_tip_would_overwrite_are_named_and_no_other() {
        let t = TempDir::new("lane-behind");
        let d = t.path();
        git(d, &["init", "-q", "-b", "main"]);
        write(d, ".gitignore", "*.log\n");
        write(d, "specs/open/features/491-x/arbiter.jsonl", "{}\n");
        write(d, "specs/open/features/491-x/tasks/F491.T01.md", "one\n");
        git(d, &["add", "-A"]);
        git(d, &["commit", "-q", "-m", "base"]);
        git(d, &["checkout", "-q", "-b", "staging"]);
        write(
            d,
            "specs/open/features/491-x/arbiter.jsonl",
            "{}\n{\"ruling\": \"continue\"}\n",
        );
        write(d, "specs/open/features/500-y/request.md", "the words\n");
        git(d, &["add", "-A"]);
        git(d, &["commit", "-q", "-m", "on staging"]);
        git(d, &["checkout", "-q", "main"]);
        assert!(stopping(d, "staging").is_empty());
        write(
            d,
            "specs/open/features/491-x/arbiter.jsonl",
            "{}\n{\"ruling\": \"accept\"}\n",
        );
        write(d, "specs/open/features/500-y/request.md", "the words\n");
        write(
            d,
            "specs/open/features/491-x/tasks/F491.T01.md",
            "one, edited\n",
        );
        write(d, "run.log", "x\n");
        write(d, "notes.md", "x\n");
        let got = stopping(d, "staging");
        assert_eq!(
            got,
            [
                "specs/open/features/491-x/arbiter.jsonl",
                "specs/open/features/500-y/request.md"
            ]
        );
        assert_eq!(
            command(&got),
            "make file-staged MSG=\"<subject>\" FILES=\"specs/open/features/491-x/arbiter.jsonl specs/open/features/500-y/request.md\""
        );
    }
}
