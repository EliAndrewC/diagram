// The process idents' tests kept on a repository on disk, by the real `git` (491 plan D4): the one whose recipe asks git itself, through
// `make` and a shell that no answer given in this process reaches.

use std::path::Path;

use crate::checks::tests::{put, repo};

// Catches the real Makefile's `process-format-bundle` given a parameter it does not take (`IDENT=` for `IDENTS=`) and bundling every
// owed ident: it is refused by name, the gate never run, and the parameters it takes pass.
#[test]
fn the_make_target_refuses_a_parameter_it_does_not_take() {
    let root = repo("pf-recipe");
    let makefile = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../Makefile");
    std::fs::copy(&makefile, root.join("Makefile")).unwrap();
    put(&root, "scripts/gates/x", "");
    l7r_gate_core::write_executable(
        &root.join("scripts/gates/l7r-gate.sh"),
        "#!/bin/sh\nprintf '[%s]' \"$@\"\n",
    );
    let make = |vars: &[&str]| {
        let ran = std::process::Command::new("make")
            .args(["--no-print-directory", "process-format-bundle"])
            .args(vars)
            .current_dir(&*root)
            .env_remove("MAKEFLAGS")
            .env_remove("MFLAGS")
            .env_remove("MAKELEVEL")
            .env_remove("CLAUDE_CODE_SESSION_ID")
            .output()
            .unwrap();
        let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
        (ran.status.code(), text(&ran.stdout), text(&ran.stderr))
    };
    let (code, out, err) = make(&["IDENT=A_RULE"]);
    assert_eq!(code, Some(2), "{out}{err}");
    assert!(!out.contains("--format-bundle"), "{out}");
    assert!(
        err.contains("process-format-bundle takes no IDENT= - name the idents with IDENTS="),
        "{err}"
    );
    let (code, out, err) = make(&["IDENTS=A_RULE B_RULE", "PREVIOUS=v.md"]);
    assert_eq!(code, Some(0), "{err}");
    assert!(
        out.contains("[--format-bundle][--idents][A_RULE B_RULE][--previous][v.md]"),
        "{out}"
    );
    // the closing run's flag is one it takes
    let (code, out, err) = make(&["IDENTS=A_RULE", "PREVIOUS=v.md", "CHANGED=1"]);
    assert_eq!(code, Some(0), "{err}");
    assert!(out.contains("[--previous][v.md][--changed]"), "{out}");
}
