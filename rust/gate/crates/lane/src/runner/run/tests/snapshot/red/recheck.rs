//! A RED STAGING'S TIP NO LONGER HAS (feature 465 T20): lane-55's shape. Its snapshot 554ad8403c held 465 T16 (493c6f32fd), red in
//! three crates' lint; `staging`'s tip by then held T18's re-hand 3739c26c53, which carried the fix-up r94 that mended that lint. The
//! lane filed integrate repair r96 for T16 anyway, and its builder found nothing to do (`cherry-pick -n` of r94 an empty delta, lint
//! clean, `make builder-done` refused "nothing to commit"). Now, before a red owes a repair or an eject, its check alone runs again
//! over its crates on `staging`'s tip: green there, the repair is dropped in one line, nothing ejected, and the batch's changes wait
//! for `develop`'s next snapshot; red there, the red goes on as before.

use super::*;

/// The gate's red `test` and `lint` of the crate `lib/two`, as `make done` writes them in the lane's tree.
const TEST: &str = concat!(
    r#"{"ev":"Phase","src":"rust","step":"test","t0":"@T@","t1":"@T@","code":101,"clone":"@TREE@","crates":["lib/two"]}"#,
    "\n"
);
const LINT: &str = concat!(
    r#"{"ev":"Phase","src":"rust","step":"lint","t0":"@T@","t1":"@T@","code":101,"clone":"@TREE@","crates":["lib/two"]}"#,
    "\n"
);

/// The re-check's stand-in (`make rust-recheck`): its words kept in the common directory's `rechecked` file, green where the tree
/// holds `lib/two/fixed.rs` - the fix a later hand-in carries.
const RECHECK: &str = concat!(
    "rust-recheck:\n\t",
    r#"@echo "STEP=$(STEP) CRATE=$(CRATE)" >> "$$(git rev-parse --path-format=absolute --git-common-dir)/rechecked"; test -f lib/two/fixed.rs"#,
    "\n"
);

/// A staged world whose Makefile has the re-check's stand-in, on `origin/main` before `staging` and `develop` are made there; T01
/// and T02 (`lib/two`) on `develop`, T02 red in `phase`'s step; and, where `fixed`, a later hand-in T03 on `staging` alone that
/// mends it (`develop` left at T02, as the correctness tier had not yet moved it). The world, T01's commit, T02's, `staging`'s tip.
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
    let file = if fixed { "lib/two/fixed.rs" } else { "c.txt" };
    w.on_develop("T03", file, "fixed\n");
    git(&w.clone, &["update-ref", "refs/heads/develop", &two]);
    let staging = git(&w.clone, &["rev-parse", "refs/heads/staging"]);
    (w, one, two, staging)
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
fn a_lint_red_green_on_staging_s_tip_owes_no_fix_up() {
    let (w, _, _, _) = lane55("lane-recheck-lint", LINT, true);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert!(of(&w, "fixup").is_empty(), "{:?}", of(&w, "fixup"));
    assert!(repairs::read(&w.common).is_empty());
    let asked = std::fs::read_to_string(w.common.join("rechecked")).unwrap();
    assert_eq!(asked, "STEP=lint CRATE=lib/two\n");
    assert!(w.owed().join("\n").contains("repair dropped"));
}

#[test]
fn a_red_staging_s_tip_still_has_goes_on_as_before() {
    let (w, _, two, staging) = lane55("lane-recheck-still-red", TEST, false);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let rechecks = of(&w, "recheck");
    assert_eq!(rechecks.len(), 1, "{rechecks:?}");
    assert_eq!(rechecks[0]["staging"], json!(staging));
    assert_ne!(rechecks[0]["code"], 0);
    let ejects = of(&w, "eject");
    assert_eq!(ejects.len(), 1);
    assert_eq!(ejects[0]["change"], json!(two));
    assert_eq!(repairs::read(&w.common).len(), 1);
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
