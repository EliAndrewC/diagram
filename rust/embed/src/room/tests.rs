// The room a model's load asks under the container's memory cap.

use std::cell::RefCell;
use std::path::Path;
use std::time::{Duration, SystemTime};

use karo_os::tempdir::TempDir;

use super::{wait_for, Room};
use crate::places::Wait;

const GIB: u64 = 1 << 30;

// A container in `dir` with a cap of 10 GiB and `mib` in use, its file cache as full as it goes.
fn using(dir: &Path, mib: u64) -> Room {
    let stat = format!(
        "anon {}\nfile {}\nkernel {}\nshmem {}\nanon_thp {}\ninactive_file 0\nslab_reclaimable {}\n",
        (mib - 200) << 20,
        9 * GIB,
        2200_u64 << 20,
        100_u64 << 20,
        9 * GIB,
        2100_u64 << 20,
    );
    std::fs::write(dir.join("memory.stat"), stat).unwrap();
    std::fs::write(dir.join("memory.max"), format!("{}\n", 10 * GIB)).unwrap();
    Room {
        cgroup: dir.to_path_buf(),
        limit: dir.join("mem-limit"),
    }
}

// Catches a model loaded into a full container, and one held back by file cache or by figures that do not read.
// Asserts MEMORY_BOUGHT_WITH_TIME.search_model_room.
#[test]
fn a_model_has_room_only_well_under_the_cap_and_while_memory_is_not_stalled() {
    let tmp = TempDir::new("embed-room");
    let at = tmp.path();
    let bare = Room {
        cgroup: at.join("none"),
        limit: at.join("none"),
    };
    assert_eq!(bare.short(), None);
    // 3,420 MiB of the 10,240 are asked
    assert_eq!(using(at, 6820).short(), None);
    let why = using(at, 6821).short().unwrap();
    assert!(why.starts_with("3419 MiB are free under"), "{why}");
    // the host's lowered cap, which the sampler writes, while it is fresh
    let room = using(at, 5000);
    std::fs::write(&room.limit, format!("{}\n", 8 * GIB)).unwrap();
    assert!(room.short().unwrap().starts_with("3192 MiB"));
    let file = std::fs::File::options().write(true).open(&room.limit);
    let old = SystemTime::now() - Duration::from_secs(90);
    file.unwrap().set_modified(old).unwrap();
    assert_eq!(room.short(), None);
    // no cap at all
    std::fs::write(at.join("memory.max"), "max\n").unwrap();
    assert_eq!(room.short(), None);
    let full = |pct: &str| {
        let text = format!("some avg10=90.00 avg60=90.00\nfull avg10=99.00 avg60={pct} total=1\n");
        std::fs::write(at.join("memory.pressure"), text).unwrap();
        room.short()
    };
    assert_eq!((full("10.00"), full("x")), (None, None));
    assert!(full("10.01").unwrap().contains("10.01% of the last minute"));
}

// Catches a wait that says nothing, says it at every look, or does not end.
// Asserts MEMORY_BOUGHT_WITH_TIME.search_model_room.
#[test]
fn a_load_waits_for_room_and_says_so_at_each_notice() {
    let tmp = TempDir::new("embed-room-wait");
    let said = |notice: Duration, ends_at: usize| {
        let room = using(tmp.path(), 9000);
        let said = RefCell::new(Vec::new());
        let wait = Wait {
            poll: Duration::from_millis(1),
            notice,
            say: &|s| {
                said.borrow_mut().push(s.to_owned());
                if said.borrow().len() == ends_at {
                    using(tmp.path(), 1000);
                }
            },
        };
        wait_for(&room, &wait);
        said.into_inner()
    };
    let three = said(Duration::ZERO, 3);
    assert_eq!(three.len(), 3);
    assert!(three[0].contains("waiting for memory") && three[0].contains("1240 MiB are free"));
    assert_eq!(said(Duration::from_secs(60), 1).len(), 1);
}

// Catches a load that reads another container's files, or a limit nobody writes.
// Asserts MEMORY_BOUGHT_WITH_TIME.search_model_room.
#[test]
fn the_environment_names_the_files_read() {
    let of = |cgroup: &str| {
        Room::of(&|k| match k {
            super::CGROUP => cgroup.to_owned(),
            _ => "/h".to_owned(),
        })
    };
    assert!(of("").is_none());
    let room = of("/cg").unwrap();
    assert_eq!(room.cgroup, Path::new("/cg"));
    let limit = Path::new("/h/.cache/karo-build-slots/mem-limit");
    assert_eq!(room.limit, limit);
}
