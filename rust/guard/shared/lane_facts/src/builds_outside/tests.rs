// The external drive, played by a folder: which trees may have one, whether the drive is there, and a build folder moved out and back.

use std::os::unix::fs::{symlink, PermissionsExt as _};
use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;
use karo_os::testkit::knobs::recorded;
use serde_json::json;

use super::{
    away, drive, lost, outside, placed, removed, there, Share, LAPTOP, LOST, MARKER, WENT,
};

struct World {
    dir: TempDir,
    share: Share,
}

// A drive with its marker, a build cache with a warm `b1`, and a process table with nobody in it; b1 and the coordinator's tree are named.
fn world(name: &str) -> World {
    let dir = TempDir::new(name);
    let at = dir.path().join("ext/builds");
    for d in ["ext/builds", "l7r-cargo-target/b1/debug", "proc/7/fd", "b1"] {
        std::fs::create_dir_all(dir.path().join(d)).unwrap();
    }
    std::fs::write(at.join(MARKER), "").unwrap();
    symlink("/", dir.path().join("proc/7/cwd")).unwrap();
    let trees = ["b1", "coordinator"].map(str::to_owned).to_vec();
    World {
        share: Share { at, trees },
        dir,
    }
}

impl World {
    fn at(&self, path: &str) -> PathBuf {
        self.dir.path().join(path)
    }

    fn cache(&self) -> PathBuf {
        self.at("l7r-cargo-target/b1")
    }

    fn placed(&self, tree: &str) -> String {
        let (caches, proc) = (self.at("l7r-cargo-target"), self.at("proc"));
        placed(&self.share, &caches, &self.at(tree), &proc)
    }
}

fn empty(dir: &Path) -> bool {
    std::fs::read_dir(dir).unwrap().next().is_none()
}

// Would catch: a named tree left on the laptop, one moved again at each handout and so always cold, old builds taken over from a drive
// that was away, or the laptop's copy left to fill its disk.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn a_named_tree_is_moved_out_empty_once_and_back_when_the_setting_drops_it() {
    let mut w = world("outside-move");
    let out = w.at("ext/builds/b1");
    std::fs::create_dir_all(out.join("half-written")).unwrap();
    std::fs::create_dir_all(w.at("l7r-cargo-target/b1-going")).unwrap();
    let said = w.placed("b1");
    let held = said.contains("is on ") && said.contains("ext/builds now, empty");
    assert!(held, "{said}");
    assert_eq!(std::fs::read_link(w.cache()).unwrap(), out);
    assert!(empty(&out) && !w.at("l7r-cargo-target/b1-going").exists());
    // built in: the next handout leaves it warm and says nothing
    std::fs::create_dir_all(w.cache().join("debug")).unwrap();
    assert_eq!(w.placed("b1"), "");
    assert!(out.join("debug").is_dir());
    // its folder gone from the drive, the link standing: made again, so a build finds one
    std::fs::remove_dir_all(&out).unwrap();
    assert_eq!(w.placed("b1"), "");
    assert!(out.is_dir());
    // the cache removed and made again as a plain folder: the link comes back
    removed(&w.cache()).unwrap();
    std::fs::create_dir_all(w.cache()).unwrap();
    assert!(w.placed("b1").contains("now, empty"));
    // the setting moves the drive's folder: the link follows, and nothing is left behind
    let other = w.at("ext/other");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(other.join(MARKER), "").unwrap();
    let first = std::mem::replace(&mut w.share.at, other.clone());
    assert!(w.placed("b1").contains("ext/other now"));
    assert!(!first.join("b1").exists() && other.join("b1").is_dir());
    // dropped by the setting: a plain folder, the drive's copy gone
    w.share.trees = vec!["none".to_owned()];
    assert!(w.placed("b1").contains("no longer names it"));
    assert!(!w.cache().is_symlink() && empty(&w.cache()) && !other.join("b1").exists());
    assert_eq!(w.placed("b1"), "");
}

// Would catch: a builder sent into a dead drive's folder, a build folder emptied under a running build, or a dead drive waited on while
// something still holds it.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn a_drive_away_gives_a_plain_folder_at_once_and_a_folder_in_use_is_not_moved() {
    let mut w = world("outside-away");
    let marker = w.share.at.join(MARKER);
    std::fs::remove_file(&marker).unwrap();
    assert!(w.placed("b1").contains("stays on the laptop's drive"));
    assert!(w.at("l7r-cargo-target/b1/debug").is_dir());
    std::fs::write(&marker, "").unwrap();
    for held in ["l7r-cargo-target/b1/debug/x", "b1/rust"] {
        symlink(w.at(held), w.at("proc/7/fd/3")).unwrap();
        assert!(w.placed("b1").contains("a process uses it"), "{held}");
        std::fs::remove_file(w.at("proc/7/fd/3")).unwrap();
    }
    assert!(w.placed("b1").contains("now, empty"));
    // held on the drive by its real path, as /proc names it, when the setting drops it
    symlink(w.at("ext/builds/b1/debug"), w.at("proc/7/exe")).unwrap();
    let named = std::mem::take(&mut w.share.trees);
    assert!(w.placed("b1").contains("a process uses it"));
    w.share.trees = named;
    // the drive away: the holder does not matter
    std::fs::remove_file(&marker).unwrap();
    let said = w.placed("b1");
    let held_2 =
        said.contains("on the laptop's drive again") && said.contains("no .karo-drive-present");
    assert!(held_2, "{said}");
    assert!(!w.cache().is_symlink() && empty(&w.cache()));
}

// Would catch: the coordinator's folder moved because the setting was edited by hand to name it, or a tree moved that nothing names.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn the_coordinators_tree_and_an_unnamed_one_never_move() {
    let w = world("outside-roles");
    for tree in ["coordinator", "b7", "land"] {
        std::fs::create_dir_all(w.at("l7r-cargo-target").join(tree)).unwrap();
        assert_eq!(w.placed(tree), "");
        assert!(!w.at("l7r-cargo-target").join(tree).is_symlink());
    }
}

// Would catch: a drive taken as there by its marker alone, though it takes no write, and a move that fails said to have been made.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn a_drive_that_takes_no_write_is_not_there_and_a_failed_move_is_said() {
    let w = world("outside-deaf");
    let mode = |path: &Path, m: u32| {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(m)).unwrap();
    };
    assert_eq!(there(&w.share.at), Ok(()));
    mode(&w.share.at, 0o555);
    assert!(there(&w.share.at)
        .unwrap_err()
        .contains("Permission denied"));
    mode(&w.share.at, 0o755);
    // a file where the tree's folder would be: neither the move nor, through a link, the folder made
    std::fs::write(w.at("ext/builds/b1"), "").unwrap();
    assert!(w.placed("b1").contains("could not be moved"));
    assert!(w.at("l7r-cargo-target/b1/debug").is_dir());
    std::fs::remove_dir_all(w.cache()).unwrap();
    symlink(w.at("ext/builds/b1"), w.cache()).unwrap();
    assert!(w.placed("b1").contains("cannot be made"));
    // no cache folder at all: the link cannot be made
    std::fs::remove_file(w.at("ext/builds/b1")).unwrap();
    std::fs::remove_dir_all(w.at("l7r-cargo-target")).unwrap();
    assert!(w.placed("b1").contains("could not be moved"));
    // the laptop's side takes no link: the build folder stands as it stood
    std::fs::create_dir_all(w.cache().join("debug")).unwrap();
    mode(&w.at("l7r-cargo-target"), 0o555);
    assert!(w.placed("b1").contains("could not be moved"));
    mode(&w.at("l7r-cargo-target"), 0o755);
    assert!(w.cache().join("debug").is_dir());
}

// Would catch: the builds of a dropped tree left on the drive, or a folder emptied that a hand-made link led to.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn a_folder_taken_away_takes_what_its_link_leads_to_only_where_that_bears_its_name() {
    let w = world("outside-removed");
    assert!(w.placed("b1").contains("now, empty"));
    removed(&w.cache()).unwrap();
    assert!(!w.cache().is_symlink() && !w.at("ext/builds/b1").exists());
    symlink(w.at("proc"), w.cache()).unwrap();
    removed(&w.cache()).unwrap();
    assert!(!w.cache().is_symlink() && w.at("proc/7").is_dir());
    assert!(removed(&w.cache()).is_err());
}

// Would catch: a build's line that names the drive the setting asks for and not the one written to.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.build_names_drive.
#[test]
fn a_build_names_the_drive_its_folder_is_on() {
    let w = world("outside-drive");
    let deep = w.cache().join("tool/deps/x.rlib");
    assert_eq!(
        (drive(&w.cache()), drive(&deep)),
        (LAPTOP.to_owned(), LAPTOP.to_owned())
    );
    assert!(w.placed("b1").contains("now, empty"));
    let out = w.share.at.display().to_string();
    assert_eq!((drive(&w.cache()), drive(&deep)), (out.clone(), out));
    assert_eq!(drive(Path::new("/scratch/target")), LAPTOP);
}

// Would catch: the settings not read from the record, or a repository without them given a drive.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn the_share_is_the_records() {
    let set = json!({"builds-outside": {"state": "b3 b4"}, "builds-outside-at": {"state": "/x"}});
    let (t, common) = recorded("outside-share", &set);
    assert_eq!(Share::of(&common), None);
    let rows = json!({
        "builds-outside": {"takes": "trees", "default": "none"},
        "builds-outside-at": {"takes": "folder", "default": "/ext"},
    });
    std::fs::write(t.path().join(crate::knobs::list::LIST), rows.to_string()).unwrap();
    let trees = ["b3", "b4"].map(str::to_owned).to_vec();
    let at = PathBuf::from("/x");
    assert_eq!(Share::of(&common), Some(Share { at, trees }));
}

// A tool build's line that called the drive the laptop would hide what the tools' targets write there.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.build_names_drive.
#[test]
fn a_tool_build_names_the_drive_its_target_leads_to() {
    let d = TempDir::new("tools-drive");
    let (tools, out) = (d.path().join("cache/l7r-tools"), d.path().join("ext"));
    let made = out.join("l7r-tools/side/target");
    std::fs::create_dir_all(&made).unwrap();
    std::fs::create_dir_all(tools.join("side")).unwrap();
    std::fs::create_dir(tools.join("target")).unwrap();
    std::os::unix::fs::symlink(&made, tools.join("side/target")).unwrap();
    let on = |t: &str| drive(&tools.join(t).join("tool/deps/x.rlib"));
    assert_eq!(on("side/target"), out.display().to_string());
    assert_eq!(on("target"), LAPTOP);
}

// Would catch: a red run on a drive that went away read as a red, its folder left on the dead drive, or the tree sent out again at once.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.lost_drive_is_no_red.
#[test]
fn a_drive_gone_under_a_run_leaves_the_folder_at_home_for_an_hour() {
    let w = world("outside-lost");
    assert_eq!(outside(&w.cache()), None);
    assert!(w.placed("b1").contains("now, empty"));
    let was = outside(&w.cache()).unwrap();
    // the drive there and nothing said of a disk: the red is the run's own
    assert_eq!(lost(&w.cache(), &was, "error[E0308]"), None);
    assert!(!away(&w.cache()));
    std::fs::remove_file(w.share.at.join(MARKER)).unwrap();
    assert!(away(&w.cache()));
    let said = lost(&w.cache(), &was, "").unwrap();
    assert!(said.contains(WENT), "{said}");
    assert!(!w.cache().is_symlink() && !away(&w.cache()));
    // a second run that began beside the first is told the same
    assert!(lost(&w.cache(), &was, "").is_some());
    // back again: it stays home, and goes out once the hour is over
    std::fs::write(w.share.at.join(MARKER), "").unwrap();
    assert!(w.placed("b1").contains("less than an hour ago"));
    let mut stamp = std::fs::File::options();
    let stamp = stamp.write(true).open(w.cache().join(LOST)).unwrap();
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3700);
    stamp.set_modified(old).unwrap();
    assert!(w.placed("b1").contains("now, empty"));
}

// Would catch: a drive that was gone for a moment, back by the time it is looked for, its builds' errors taken for the change's.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.lost_drive_is_no_red.
#[test]
fn a_drive_back_already_is_known_by_what_the_run_said() {
    let w = world("outside-back");
    assert!(w.placed("b1").contains("now, empty"));
    let was = outside(&w.cache()).unwrap();
    let said = "ok\n  error: could not write: Input/output error (os error 5)\n";
    let line = lost(&w.cache(), &was, said).unwrap();
    assert!(line.contains("(error: could not write"), "{line}");
    assert!(!w.cache().is_symlink());
    // where the laptop takes no folder either, the red stands
    std::fs::remove_dir_all(w.at("l7r-cargo-target")).unwrap();
    assert_eq!(lost(&w.cache(), &was, said), None);
}

// Would catch: a runner's folder that the setting names and that is not moved, though the drive is there.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn a_runners_tree_is_moved_where_the_setting_names_it() {
    let mut w = world("outside-runners");
    w.share.trees = super::RUNNERS.map(str::to_owned).to_vec();
    for tree in super::RUNNERS {
        assert!(w.placed(tree).contains("now, empty"), "{tree}");
        assert!(w.at("ext/builds").join(tree).is_dir());
    }
}
