// The real `make page-check`, run with a stub gate script that records each call's words: the page's stamp is written only after the page's
// tests ran green, and names the content they ran on.

use std::path::Path;

use karo_gate_core::ci::fixtures::git;
use karo_gate_core::write_executable;

// `make <words>` in `root`, whose gate stub fails the call that opens with `red`: its exit, and the stub's calls but for the Makefile's
// own goal logging.
fn made(root: &Path, words: &[&str], red: &str) -> (Option<i32>, Vec<String>) {
    let seen = root.join("seen");
    std::fs::write(&seen, "").unwrap();
    let ran = std::process::Command::new("make")
        .arg("--no-print-directory")
        .args(words)
        .current_dir(root)
        .env_remove("MAKEFLAGS")
        .env_remove("MFLAGS")
        .env_remove("MAKELEVEL")
        .env("STUB_RED", red)
        .output()
        .unwrap();
    let calls = std::fs::read_to_string(&seen).unwrap();
    let kept = calls.lines().filter(|l| !l.starts_with("log "));
    (ran.status.code(), kept.map(str::to_owned).collect())
}

// The test kept on the real programs.
mod e2e {
    use super::*;

    // Kept on real `make`, and the `git` its recipe asks for the tree: which call stops the recipe is the shell's own reading. It catches a
    // stamp written with no test run before it, after a red one, by a dry run, or without the key taken before the tests.
    // Asserts PUSH_NEEDS_GREEN_GATE.stamped_on_green.
    #[test]
    fn page_check_stamps_the_page_only_where_its_tests_ran_green() {
        let dir = karo_os::tempdir::TempDir::new("page-check-recipe");
        let root = dir.path();
        git(root, &["init", "-q", "."]);
        let tree = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
        karo_text::makefile::copy(&tree, root);
        std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
        let stub = format!(
            "#!/bin/sh\necho \"$*\" >> '{}'\nif [ -n \"$STUB_RED\" ]; then case \"$*\" in \"$STUB_RED\"*) exit 1;; esac; fi\n[ \"$1 $2\" != 'stamp --key' ] || echo the-key\n",
            root.join("seen").display()
        );
        write_executable(&root.join("scripts/gates/karo-gate.sh"), &stub);
        let calls = [
            "stamp --key page",
            "rust test --crate rust/building_maps",
            "stamp --write page the-key",
        ]
        .map(str::to_owned);
        assert_eq!(made(root, &["page-check"], ""), (Some(0), calls.to_vec()));
        // no key, or red tests: nothing after it runs
        for (n, red) in ["stamp --key", "rust test"].into_iter().enumerate() {
            let stopped = (Some(2), calls[..=n].to_vec());
            assert_eq!(made(root, &["page-check"], red), stopped);
        }
        // a dry run asks nothing and stamps nothing
        let dry = made(root, &["-n", "page-check"], "");
        assert_eq!(dry, (Some(0), vec![]));
    }
}
