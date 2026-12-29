// A run over a build folder on a drive played by a folder.

use std::cell::RefCell;
use std::path::Path;

use karo_lane_facts::builds_outside::MARKER;
use karo_os::tempdir::TempDir;

use super::{run, Reply};

// What `codes`' runs, one each, came to over a folder that is on the drive (`out`), whose marker goes before the first (`before`) or under
// it: the exit, how often it ran, the lines said, and whether the folder is on the drive still.
fn ran(name: &str, codes: &[i32], out: bool, gone: Option<&str>) -> (i32, usize, usize, bool) {
    let dir = TempDir::new(name);
    let (ext, cache) = (dir.path().join("ext"), dir.path().join("b1"));
    std::fs::create_dir_all(ext.join("b1")).unwrap();
    std::fs::write(ext.join(MARKER), "").unwrap();
    if out {
        std::os::unix::fs::symlink(ext.join("b1"), &cache).unwrap();
    }
    let go = |at: &Path| std::fs::remove_file(at.join(MARKER)).unwrap();
    if gone == Some("before") {
        go(&ext);
    }
    let (times, lines) = (RefCell::new(0), RefCell::new(0));
    let one = || {
        let n = times.replace_with(|n| *n + 1);
        if n == 0 && gone == Some("under") {
            go(&ext);
        }
        Reply {
            stdout: String::new(),
            stderr: String::new(),
            code: codes[n],
        }
    };
    let reply = run(&cache, &one, &|_| *lines.borrow_mut() += 1);
    (
        reply.code,
        times.into_inner(),
        lines.into_inner(),
        cache.is_symlink(),
    )
}

// Would catch: a builder at work whose every run fails once the drive is unplugged, a red of its own run twice, or a green one.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.lost_drive_is_no_red.
#[test]
fn a_run_goes_on_at_home_where_the_drive_went_away_and_any_other_red_stands() {
    assert_eq!(ran("drive-home", &[1], false, None), (1, 1, 0, false));
    assert_eq!(ran("drive-green", &[0], true, None), (0, 1, 0, true));
    assert_eq!(ran("drive-red", &[1], true, None), (1, 1, 0, true));
    assert_eq!(
        ran("drive-under", &[1, 0], true, Some("under")),
        (0, 2, 1, false)
    );
    assert_eq!(
        ran("drive-before", &[0], true, Some("before")),
        (0, 1, 1, false)
    );
}
