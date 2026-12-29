// A runner's `make` over a build folder on a drive that a folder plays (`karo_os::testkit::knobs::outside`).

use std::fs::File;
use std::process::Command;

use karo_os::testkit::knobs::{outside, Outside};

use super::{away, begun, once_more, refusal};
use crate::ask::{ended, settled};

fn world(name: &str) -> Outside {
    let w = outside(name, "land");
    karo_text::env::set("KARO_BUILDER_CACHE", &w.caches);
    w
}

// A shell's `script` in the runner's tree, `$MARKER` the drive's marker file.
fn sh(w: &Outside, script: &str) -> Command {
    let mut c = Command::new("sh");
    c.args(["-c", script]).current_dir(&w.tree);
    c.env("MARKER", &w.marker);
    c
}

// `run` with its output on one file: its exit, and what the file then holds.
fn over(w: &Outside, run: &dyn Fn((File, File)) -> i32) -> (i32, String) {
    let at = w.caches.join("said");
    let file = File::create(&at).unwrap();
    let code = run((file.try_clone().unwrap(), file));
    (code, std::fs::read_to_string(&at).unwrap())
}

// Would catch: a runner's folder never sent out, a tree of no registry given one, or a dead drive not seen while a run goes on.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn a_runners_folder_is_placed_as_its_run_begins() {
    let w = world("drive-begun");
    let (folder, said) = begun(&w.tree);
    assert!(folder.is_some() && said.contains("now, empty"), "{said}");
    assert!(!away(&w.tree));
    assert_eq!(begun(&w.tree).1, "");
    assert_eq!(begun(w.repo.path()), (None, String::new()));
    assert_eq!(begun(std::path::Path::new("/")), (None, String::new()));
    std::fs::remove_file(&w.marker).unwrap();
    assert!(away(&w.tree));
    let (folder, said) = begun(&w.tree);
    assert!(folder.is_none() && said.contains("is not there"), "{said}");
    assert!(!away(&w.tree) && !w.cache.is_symlink());
    karo_text::env::set("KARO_BUILDER_CACHE", "");
    karo_text::env::set("HOME", w.caches.join("home"));
    assert!(!away(&w.tree));
}

// Would catch: a gate that died with the drive read as a red, for want of the line, or that line on a red of the change's own.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.lost_drive_is_no_red.
#[test]
fn a_gate_that_the_drive_went_away_under_says_so_and_another_red_does_not() {
    let w = world("drive-gate");
    let gate = |script: &str| over(&w, &|kept| ended(sh(&w, script), kept));
    let (code, said) = gate("echo broke; exit 2");
    assert_eq!((code, refusal(&said)), (2, None));
    assert!(w.cache.is_symlink());
    let (code, said) = gate("rm $MARKER; exit 0");
    assert_eq!((code, refusal(&said)), (0, None));
    std::fs::write(&w.marker, "").unwrap();
    let (code, said) = gate("echo broke; rm $MARKER; exit 2");
    assert_eq!(code, 2);
    assert!(refusal(&said).is_some(), "{said}");
    assert!(!w.cache.is_symlink());
}

// Would catch: a rerun of a suite that died with the drive read as red again, a red of its own run twice, or the dead run's words kept.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.lost_drive_is_no_red.
#[test]
fn a_plain_run_is_made_again_on_the_laptop_once() {
    let w = world("drive-settled");
    let plain = |script: &str| over(&w, &|kept| settled(|| sh(&w, script), kept));
    assert_eq!(plain("echo own; exit 3").0, 3);
    let script = "if [ -e $MARKER ]; then rm $MARKER; echo dead; exit 2; fi; echo fine";
    let (code, said) = plain(script);
    let held = said.ends_with("fine\n") && !said.contains("dead");
    assert!(code == 0 && held, "{said}");
}

// Would catch: a fix-up that compiles thrown away because the drive went as it was checked, or a check of its own red made twice.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.lost_drive_is_no_red.
#[test]
fn a_run_known_by_its_outcome_alone_is_made_again_once() {
    let w = world("drive-once-more");
    let ran = |script: &str| {
        let mut times = 0;
        let run = || {
            times += 1;
            sh(&w, script).status().unwrap().success()
        };
        let green = once_more(&w.tree, run, |ok| (!ok).then(String::new));
        (green, times)
    };
    assert_eq!(ran("exit 1"), (false, 1));
    assert_eq!(ran("exit 0"), (true, 1));
    assert!(w.cache.is_symlink());
    assert_eq!(
        ran("[ ! -e $MARKER ] || { rm $MARKER; exit 1; }"),
        (true, 2)
    );
    assert!(!w.cache.is_symlink());
}
