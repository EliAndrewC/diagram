// A baseline on the real git and programs (moved here by 491 T58), where nothing stands in for them: the bench takes the guard out of
// `git archive` with `tar` and runs it, a Rust guard first built in the tree taken out.

use std::path::Path;
use std::process::Command;

use serde_json::json;

use super::{answer, base, strings, stub};
use l7r_base::log::quiet;

fn exe(path: &Path, body: &str) -> String {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    // written by `install`, never this process: a fake it wrote itself can be "Text file busy" when run (451 T160)
    l7r_base::testkit::write_executable(path, &format!("#!/bin/bash\n{body}\n"));
    path.to_string_lossy().into_owned()
}

fn git(root: &Path, args: &[&str]) {
    let done = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .output()
        .unwrap();
    assert!(done.status.success());
}

fn corpus(root: &Path, commands: &[&str]) {
    let frozen = json!({"commands": commands});
    std::fs::write(
        root.join("tests/hooks/fixtures/command-window-2026-01-01.json"),
        frozen.to_string(),
    )
    .unwrap();
}

#[test]
fn a_baseline_is_the_guard_as_it_stood_at_the_ref() {
    quiet();
    let dir = base("baseline");
    git(&dir, &["init", "-q"]);
    corpus(&dir, &["one", "two", "echo x > /tmp/a"]);
    exe(
        &dir.join("scripts/hooks/x-hooks.sh"),
        "read -r line; case $line in *two*) exit 2;; esac; echo '{\"updatedInput\": 1}'",
    );
    git(&dir, &["add", "scripts"]);
    git(&dir, &["commit", "-q", "-m", "shell"]);
    git(&dir, &["tag", "shell"]);
    refusing(&dir);
    git(&dir, &["add", "scripts"]);
    git(&dir, &["commit", "-q", "-m", "refuses"]);
    git(&dir, &["tag", "refuses"]);
    let all = [stub("x-hooks"), stub("gone-hooks")];
    let ask = |words: &[&str]| answer(&dir, &strings(words), &all, &dir.join("projects"), "false");
    let shell = ask(&["x", "--against", "shell"]).stdout;
    assert!(shell.contains("verdict diff against shell (its shell guard at that ref"));
    assert!(
        shell.contains("3 changed")
            && shell.contains("   2  corrected -> silent")
            && shell.contains("   1  blocked -> silent")
    );
    assert!(shell.contains("[corrected -> silent] targets=[] :: one"));
    assert!(shell.contains("targets=[Some(\"/tmp/a\")]"));
    let refuses = ask(&["x", "--against", "refuses"]).stdout;
    assert!(refuses.contains("blocked -> silent"));
    assert!(ask(&["gone", "--against", "shell"])
        .stderr
        .contains("did not exist at that ref"));
}

// The shell guard that refuses everything, the one the `refuses` and `rust` refs hold.
fn refusing(dir: &Path) {
    exe(
        &dir.join("scripts/hooks/x-hooks.sh"),
        "cat > /dev/null; exit 2",
    );
}

// A baseline built from a ref's Rust guard, and the refs and words that give none: split from `a_baseline_is_the_guard_as_it_stood_at_the_ref`
// onto a one-commit repository holding what its `rust` ref held, to keep each under FR-008's tenth of a second (feature 449 T167).
#[test]
fn a_rust_baseline_is_built_at_the_ref_and_a_ref_with_no_guard_says_why() {
    quiet();
    let dir = base("baseline-rust");
    git(&dir, &["init", "-q"]);
    corpus(&dir, &["one", "two", "echo x > /tmp/a"]);
    refusing(&dir);
    std::fs::create_dir_all(dir.join("rust/guard/src/guards")).unwrap();
    std::fs::write(
        dir.join("rust/guard/src/guards/x_hooks.rs"),
        "// the guard\n",
    )
    .unwrap();
    // a guard the gate reads: in the one shared crate of an older ref, and in a piece it was split into (494 T40)
    for (at, module) in [("", "y"), ("hooks/", "v"), ("queue/", "w")] {
        let guards = dir.join(format!("rust/guard/shared/{at}src/guards"));
        std::fs::create_dir_all(&guards).unwrap();
        std::fs::write(guards.join(format!("{module}_hooks.rs")), "// a guard\n").unwrap();
    }
    std::fs::write(dir.join("rust/Cargo.toml"), "[workspace]\n").unwrap();
    git(&dir, &["add", "scripts", "rust"]);
    git(&dir, &["commit", "-q", "-m", "rust"]);
    git(&dir, &["tag", "rust"]);
    let cargo = exe(&dir.join("fake-cargo"), "mkdir -p \"$CARGO_TARGET_DIR/release\"; printf '#!/bin/bash\\ncat >/dev/null; echo told\\n' > \"$CARGO_TARGET_DIR/release/l7r-guard\"; chmod +x \"$CARGO_TARGET_DIR/release/l7r-guard\"");
    let all = [
        stub("x-hooks"),
        stub("y-hooks"),
        stub("v-hooks"),
        stub("w-hooks"),
    ];
    let ask = |words: &[&str], cargo: &str| {
        answer(&dir, &strings(words), &all, &dir.join("projects"), cargo)
    };
    // the build's cargo takes the machine's build slot and tokens by the live tree's library, its line written (497 T54)
    let lib = dir.join("scripts/hooks/lib");
    std::fs::create_dir_all(&lib).unwrap();
    std::fs::write(
        lib.join("build-slot.sh"),
        "said=${BASH_SOURCE[0]%/*}/said; BUILD_SLOT_HOME=/h; _build_slot_s() { :; }\n\
         build_slot_cargo() { echo \"cargo ${1##*/}\" >> \"$said\"; BUILD_SLOT_REAL=1; }\n\
         build_slot_take() { echo \"take $HOME $4 $5\" >> \"$said\"; }; build_slot_drop() { echo drop >> \"$said\"; }\n\
         build_slot_phase() { echo \"phase $4 $5\" >> \"$said\"; }\n",
    )
    .unwrap();
    let rust = ask(&["x", "--against", "rust"], &cargo).stdout;
    assert!(
        rust.contains("its Rust guard built from that ref") && rust.contains("blocked -> silent")
    );
    assert_eq!(
        std::fs::read_to_string(lib.join("said")).unwrap(),
        "cargo fake-cargo\ntake /h l7r-guard tool-build\ndrop\nphase 0 l7r-guard\n"
    );
    std::fs::remove_dir_all(&lib).unwrap();
    for shared in ["y-hooks", "v-hooks", "w-hooks"] {
        let out = ask(&[shared, "--against", "rust"], &cargo).stdout;
        let built = out.contains("its Rust guard built from that ref");
        assert!(built, "{shared}");
    }
    assert!(ask(&["x", "--against", "rust"], "false")
        .stderr
        .contains("would not build"));
    assert!(ask(&["x", "--against", "no-such-ref"], "false")
        .stderr
        .contains("cannot read scripts/"));
    assert!(!ask(&["x", "--against"], "false")
        .stdout
        .contains("verdict diff"));
}
