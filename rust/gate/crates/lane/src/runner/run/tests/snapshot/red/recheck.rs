// A RED STAGING'S TIP NO LONGER HAS (feature 465 T20): lane-55's shape. Its snapshot 554ad8403c held 465 T16 (493c6f32fd), red in
// three crates' lint; `staging`'s tip by then held T18's re-hand 3739c26c53, which carried the fix-up r94 that mended that lint. The
// lane filed integrate repair r96 for T16 anyway, and its builder found nothing to do (`cherry-pick -n` of r94 an empty delta, lint
// clean, `make builder-done` refused "nothing to commit"). Now, before a red owes a repair or an eject, its check alone runs again
// over its crates on `staging`'s tip: green there, the repair is dropped in one line, nothing ejected, and the batch's changes wait
// for `develop`'s next snapshot; red there, the red goes on as before.

use super::*;

// The gate's red `test` and `lint` of the crate `lib/two`, as `make done` writes them in the lane's tree.
const TEST: &str = concat!(
    r#"{"ev":"Phase","src":"rust","step":"test","t0":"@T@","t1":"@T@","code":101,"clone":"@TREE@","crates":["lib/two"]}"#,
    "\n"
);
const LINT: &str = concat!(
    r#"{"ev":"Phase","src":"rust","step":"lint","t0":"@T@","t1":"@T@","code":101,"clone":"@TREE@","crates":["lib/two"]}"#,
    "\n"
);
// The gate's red `cover-build` of the crate family `lib/two` and `lib/three` (465 T22).
const COVER_BUILD: &str = concat!(
    r#"{"ev":"Phase","src":"rust","step":"cover-build","t0":"@T@","t1":"@T@","code":101,"clone":"@TREE@","crates":["lib/two","lib/three"]}"#,
    "\n"
);

// The re-check's stand-in (`make rust-recheck`): its words kept in the common directory's `rechecked` file, green where the tree
// holds `lib/two/fixed.rs` - the fix a later hand-in carries.
const RECHECK: &str = concat!(
    "rust-recheck:\n\t",
    r#"@echo "STEP=$(STEP) CRATE=$(CRATE)" >> "$$(git rev-parse --path-format=absolute --git-common-dir)/rechecked"; test -f lib/two/fixed.rs"#,
    "\n"
);

// A staged world whose Makefile has the re-check's stand-in, on `origin/main` before `staging` and `develop` are made there; T01
// and T02 (`lib/two`) on `develop`, T02 red in `phase`'s step; and, where `fixed`, a later hand-in T03 on `staging` alone that
// mends it with the crate `lib/three` beside it (`develop` left at T02, as the correctness tier had not yet moved it). The world, T01's commit, T02's, `staging`'s tip.
fn lane55(tag: &str, phase: &str, fixed: bool) -> (World, String, String, String) {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    put(&w.clone, "Makefile", &format!("{makefile}{RECHECK}"));
    git(&w.clone, &["commit", "-qam", "the re-check's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.staged();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "lib/two/x.rs", "x\n");
    std::fs::write(w.common.join("phase-T02"), phase).unwrap();
    if fixed {
        // the fix, and the crate `lib/three` a family's red names beside `lib/two` (465 T22)
        w.on_develop_all(
            "T03",
            &[("lib/two/fixed.rs", "fixed\n"), ("lib/three/y.rs", "y\n")],
        );
    } else {
        w.on_develop("T03", "c.txt", "fixed\n");
    }
    git(&w.clone, &["update-ref", "refs/heads/develop", &two]);
    let staging = git(&w.clone, &["rev-parse", "refs/heads/staging"]);
    (w, one, two, staging)
}

// lane-57's shape (465 T22, the tier review's f94): a red the attempt's OUTPUT names by a file - `said`, T02's refusal-free red text -
// T02 adding `rust/two/src/a.rs` to the crate `rust/two`, and a later hand-in T03 on `staging` alone that mends it. The world and
// `staging`'s tip.
fn by_file(tag: &str, said: &str) -> (World, String) {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    put(&w.clone, "Makefile", &format!("{makefile}{RECHECK}{SAID}"));
    put(&w.clone, "rust/Cargo.toml", "[workspace]\n");
    put(
        &w.clone,
        "rust/two/Cargo.toml",
        "[package]\nname = \"two\"\n",
    );
    git(&w.clone, &["add", "-A"]);
    git(
        &w.clone,
        &[
            "commit",
            "-qm",
            "the re-check's stand-in, the crate rust/two",
        ],
    );
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.staged();
    w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "rust/two/src/a.rs", "x\n");
    std::fs::write(w.common.join("refuse-T02"), said).unwrap();
    w.on_develop("T03", "lib/two/fixed.rs", "fixed\n");
    git(&w.clone, &["update-ref", "refs/heads/develop", &two]);
    let staging = git(&w.clone, &["rev-parse", "refs/heads/staging"]);
    (w, staging)
}

fn of(w: &World, event: &str) -> Vec<Value> {
    w.lane()
        .into_iter()
        .filter(|x| x["event"] == event)
        .collect()
}

#[test]
fn lane_55_a_placed_red_green_on_staging_s_tip_drops_its_repair_and_ejects_nothing() {
    let (w, _, two, staging) = lane55("lane-recheck-placed", TEST, true);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert!(of(&w, "eject").is_empty(), "{:?}", of(&w, "eject"));
    assert!(repairs::read(&w.common).is_empty());
    let rechecks = of(&w, "recheck");
    assert_eq!(rechecks.len(), 1, "{rechecks:?}");
    assert_eq!(rechecks[0]["staging"], json!(staging));
    assert_eq!(rechecks[0]["code"], 0);
    assert_eq!(rechecks[0]["units"], json!(["lib/two test"]));
    let asked = std::fs::read_to_string(w.common.join("rechecked")).unwrap();
    assert_eq!(asked, "STEP=test CRATE=lib/two\n", "one run, its crates");
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([]));
    assert_eq!(landed[0]["ejected"], json!([]));
    let said = w.owed().join("\n");
    assert!(
        said.contains("repair dropped") && said.contains(&staging[..10]),
        "{said}"
    );
    // its staging untouched: no revert there
    assert_eq!(git(&w.clone, &["rev-parse", "refs/heads/staging"]), staging);
    // develop unmoved: no batch formed again on the same snapshot
    assert_eq!(step(&l), Ok(false));
    assert_eq!(of(&w, "batch").len(), 1);
    // develop moved to staging's tip (the correctness tier): the changes land with the fix
    std::fs::remove_file(w.common.join("phase-T02")).unwrap();
    git(&w.clone, &["update-ref", "refs/heads/develop", &staging]);
    assert_eq!(step(&l), Ok(true));
    let landed = of(&w, "landed");
    assert_eq!(landed.len(), 2);
    assert!(
        landed[1]["landed"]
            .as_array()
            .unwrap()
            .contains(&json!(two)),
        "{landed:?}"
    );
}

#[test]
fn no_re_check_where_staging_s_tip_is_the_snapshot() {
    let w = world("lane-recheck-same-tip");
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    put(&w.clone, "Makefile", &format!("{makefile}{RECHECK}"));
    git(&w.clone, &["commit", "-qam", "the re-check's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.staged();
    w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "lib/two/x.rs", "x\n");
    std::fs::write(w.common.join("phase-T02"), TEST).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert!(of(&w, "recheck").is_empty());
    assert!(!w.common.join("rechecked").exists());
    assert_eq!(of(&w, "eject")[0]["change"], json!(two));
}

// The gate's red `cover-run` of the crate `rust/two`, a failing test under coverage (465 T22's f97).
const COVER_RUN: &str = concat!(
    r#"{"ev":"Phase","src":"rust","step":"cover-run","t0":"@T@","t1":"@T@","code":1,"clone":"@TREE@","crates":["rust/two"]}"#,
    "\n"
);

// The landing's output ahead of its checks, outside its first pass: the common directory's `said` file where there is one, printed
// by a prerequisite.
const SAID: &str = concat!(
    "ifndef L7R_LAND_FIRST_PASS\nland: said\nendif\nsaid:\n\t",
    r#"@c=$$(git rev-parse --git-common-dir); if [ -f "$$c/said" ]; then cat "$$c/said"; fi"#,
    "\n"
);
