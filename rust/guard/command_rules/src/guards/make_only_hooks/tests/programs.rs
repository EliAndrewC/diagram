// The programs the workspace builds, each refused where it is run by its path or its name.

use super::v;

// The binaries of the workspace's crates as they stand on disk, one moved and not yet committed read at its new path alone: each manifest's `[[bin]]` names, and each file of a crate's `src/bin/` by its stem.
fn built() -> Vec<String> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../..");
    let listed = std::process::Command::new("git")
        .args(["-C", root, "ls-files", "--cached", "--others"])
        .args(["--exclude-standard", "--"])
        .args(["rust/*Cargo.toml", "rust/*/src/bin/*.rs"])
        .output()
        .unwrap();
    let mut names = Vec::new();
    for path in String::from_utf8_lossy(&listed.stdout).lines() {
        if !std::path::Path::new(root).join(path).exists() {
            continue;
        }
        if let Some(stem) = path.strip_suffix(".rs") {
            names.extend(stem.rsplit('/').next().map(str::to_owned));
            continue;
        }
        let manifest = std::fs::read_to_string(format!("{root}/{path}")).unwrap();
        for table in manifest.split("\n[[bin]]\n").skip(1) {
            let name = table.lines().find_map(|l| l.strip_prefix("name = \""));
            names.push(name.unwrap().trim_end_matches('"').to_owned());
        }
    }
    names
}

// Would catch: a program added to the workspace, or one renamed, that the guard's list does not name, as the gate's area programs and
// `l7r-pool` were.
#[test]
fn every_program_the_workspace_builds_is_refused() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.binary_refused.
    let names = built();
    for known in ["l7r-gate", "l7r-gate-land", "l7r-pool", "hamlet"] {
        assert!(names.iter().any(|n| n == known), "{known}: {names:?}");
    }
    for name in names {
        for cmd in [
            format!("/x/tool/{name} a"),
            format!("{name} a"),
            format!("b=/x/tool/{name}; $b a"),
        ] {
            assert_eq!(v(&cmd), "bare-binary", "{cmd}");
        }
    }
}

// Would catch: the area's form read so widely that a path, a file named after a program or a mention of one is refused.
#[test]
fn an_area_program_named_and_not_run_is_let_through() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.mention_passes.
    for cmd in [
        "stat ~/.cache/x/tool/l7r-gate-land",
        "pgrep -a l7r-gate-lane",
        "b=~/.cache/x/tool/l7r-pool; stat $b",
        "/x/l7r-gate-land.sh a",
        "/x/l7r-gate-land-notes/run a",
        "scripts/gates/l7r-gate.sh pool counts x",
    ] {
        assert_eq!(v(cmd), "ok", "{cmd}");
    }
}
