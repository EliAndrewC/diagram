// A TREE GOES BACK TO THE CACHE'S COPY (`given_back.rs`): what promotion's fill notes, and what a task's tree gives up by the notes. No
// cargo and no cache runs: the units are files made here.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use karo_gate_rustc_base::why::SERVED;
use karo_os::tempdir::{Held, TempDir};

use super::phases::phases;
use super::{fakes, scratch, World};
use crate::rustc::given_back::{given_back, noted, ASKED, STEP};
use crate::rustc::kept::alone;

// A tree of `karo-a`, `karo_b` built on it and `karo_c` on that, with `karo_a` holding a crate of its own, `karo_in`; and the notes.
struct Place {
    root: TempDir,
    home: TempDir,
}

impl Place {
    fn new() -> Self {
        let root = scratch("given-back");
        std::fs::create_dir_all(root.join(".git")).unwrap();
        let place = Self {
            root,
            home: scratch("given-back-home"),
        };
        for (dir, name, on) in [
            ("a", "karo-a", ""),
            ("a/in", "karo_in", ""),
            ("b", "karo_b", "a"),
            ("c", "karo_c", "b"),
        ] {
            let on = match on {
                "" => String::new(),
                on => format!("\n[dependencies]\n{on} = {{ path = \"../{on}\" }}\n"),
            };
            let manifest = format!("[package]\nname = \"{name}\"\n{on}");
            place.write(&format!("rust/{dir}/Cargo.toml"), &manifest);
            place.write(&format!("rust/{dir}/src/lib.rs"), "");
        }
        place
    }

    fn write(&self, at: &str, text: &str) {
        let at = self.root.join(at);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }

    fn world(&self) -> Held<World> {
        fakes::world_of(&self.root, fakes::passes)
    }

    fn notes(&self) -> PathBuf {
        self.home.join("stands")
    }

    // The unit of `name` built in the tree's target directory, with each of `marks` left at its time against the unit's beginning.
    fn built(&self, world: &World, name: &str, marks: &[(&str, i32)]) -> String {
        let debug = world.target.join("debug");
        let print = debug.join(format!(".fingerprint/{name}-12"));
        std::fs::create_dir_all(&print).unwrap();
        std::fs::create_dir_all(debug.join("deps")).unwrap();
        let begun = SystemTime::UNIX_EPOCH + Duration::from_secs(1000);
        for (mark, after) in [("invoked.timestamp", 0)].iter().chain(marks) {
            let file = std::fs::File::create(print.join(mark)).unwrap();
            let after = Duration::from_secs(u64::from(after.unsigned_abs()));
            let time = if marks.iter().any(|m| m.0 == *mark && m.1 < 0) {
                begun - after
            } else {
                begun + after
            };
            file.set_modified(time).unwrap();
        }
        std::fs::write(debug.join(format!("deps/lib{name}-12.rmeta")), "").unwrap();
        let library = debug.join(format!("deps/lib{name}-12.rlib"));
        std::fs::write(&library, "").unwrap();
        library.display().to_string()
    }

    // The libraries that stand after a run whose task owns `own` began.
    fn after(&self, world: &World, own: &str) -> Vec<String> {
        given_back(world, &self.notes(), None, &|| own.to_owned());
        let deps = std::fs::read_dir(world.target.join("debug/deps")).unwrap();
        let names = deps.map(|e| e.unwrap().file_name().into_string().unwrap());
        let found: BTreeSet<String> = names.collect();
        found.into_iter().collect()
    }
}

// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
// Catches S2118's fault: a library an earlier task compiled past the cache kept once its text stands there, so that every crate built on it
// is missed; and one given up that the cache was asked for, that is the task's own, or that no note tells of, each of which compiles more.
#[test]
fn a_tree_gives_up_its_own_copy_of_a_library_the_cache_has_and_no_other() {
    let place = Place::new();
    let world = place.world();
    // nothing built, and then nothing noted
    given_back(&world, &place.notes(), None, &String::new);
    let all = [
        place.built(&world, "karo_a", &[]),
        place.built(&world, "karo_b", &[(ASKED, 1)]),
        place.built(&world, "karo_c", &[(SERVED, 0)]),
    ];
    let whole = place.after(&world, "");
    assert_eq!(whole.len(), 6, "{whole:?}");
    // with no note of any text of it, the task's change is not read for it (S2286)
    given_back(&world, &place.notes(), None, &|| unreachable!("asked"));
    noted(
        &place.notes(),
        &place.root,
        all.iter(),
        SystemTime::UNIX_EPOCH,
    );
    let keys = world.target.join(alone::DIR);
    std::fs::create_dir_all(&keys).unwrap();
    // the task's own crate stays its own
    assert_eq!(place.after(&world, "karo-a karo_x"), whole);
    // another text of it is one no note tells of
    place.write("rust/a/src/lib.rs", "// two\n");
    assert_eq!(place.after(&world, ""), whole);
    assert!(keys.exists() && phases(&place.root).iter().all(|l| l["step"] != STEP));
    // its text again, whatever its tests say: it alone goes, and the keys that say it stands
    place.write("rust/a/src/lib.rs", "");
    place.write("rust/a/src/tests.rs", "// a test\n");
    place.write("rust/a/src/tests/more.rs", "// a test\n");
    assert_eq!(place.after(&world, "karo_x"), whole[2..]);
    assert!(!keys.exists());
    let line = phases(&place.root).pop().unwrap();
    assert_eq!(
        (&line["step"], &line["libraries"]),
        (&STEP.into(), &1.into())
    );
    // a mark of a build before this one tells nothing: the library was compiled past the cache since
    place.built(&world, "karo_b", &[(ASKED, -1), (SERVED, -1)]);
    assert_eq!(place.after(&world, ""), whole[4..]);
}

// Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first, RUST_BUILD_SETTINGS.unchanged_from_cache.
// Catches the change and every crate's text read at each run of a task (S2373); and a library kept though a note of it has come since the
// last asking, or though the tree is another task's by now.
#[test]
fn a_task_s_runs_ask_again_only_where_a_note_or_the_task_is_new() {
    let place = Place::new();
    let world = place.world();
    let a = place.built(&world, "karo_a", &[]);
    let since = SystemTime::UNIX_EPOCH;
    let asked = |task: &str, own: &str| {
        let times = std::cell::Cell::new(0);
        given_back(&world, &place.notes(), Some(task), &|| {
            times.set(times.get() + 1);
            own.to_owned()
        });
        times.get()
    };
    place.write("rust/a/src/lib.rs", "// another text\n");
    noted(&place.notes(), &place.root, [&a].into_iter(), since);
    place.write("rust/a/src/lib.rs", "");
    assert_eq!([asked("one", ""), asked("one", "")], [1, 0]);
    let stands = || std::path::Path::new(&a).exists();
    assert!(stands());
    // the tree's own text is noted now: once more, and the library is the task's own
    noted(&place.notes(), &place.root, [&a].into_iter(), since);
    assert_eq!([asked("one", "karo_a"), asked("one", "karo_a")], [1, 0]);
    assert!(stands());
    assert_eq!(asked("two", ""), 1);
    assert!(!stands());
}

// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
// Catches a library noted by its own text alone, though one below it is another; a crate inside another's directory counted as its text; a
// file that is no unit's told as one; and a note that outlives what the cache keeps.
#[test]
fn a_note_holds_the_text_of_all_a_library_is_built_on_and_goes_with_the_cache_s_oldest_entry() {
    let place = Place::new();
    let world = place.world();
    let c = place.built(&world, "karo_c", &[]);
    let deps = world.target.join("debug/deps");
    for other in ["libkaro_c-34.rlib", "libplain.rlib", "libserde-12.rlib"] {
        std::fs::write(deps.join(other), "").unwrap();
    }
    place.built(&world, "outside", &[]);
    let other = [
        c,
        deps.join("libplain.rlib").display().to_string(),
        deps.join("liboutside-12.rlib").display().to_string(),
    ];
    let names = || {
        let notes = std::fs::read_dir(place.notes()).unwrap();
        let names: BTreeSet<String> = notes
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names
    };
    let since = SystemTime::UNIX_EPOCH;
    noted(&place.notes(), &place.root, other.iter(), since);
    let first = names();
    assert_eq!(first.len(), 1, "{first:?}");
    assert!(first.first().unwrap().starts_with("karo_c-12-"));
    place.write("rust/a/in/src/lib.rs", "// a crate of its own\n");
    noted(&place.notes(), &place.root, other.iter(), since);
    assert_eq!(names(), first);
    place.write("rust/a/src/lib.rs", "// below\n");
    noted(&place.notes(), &place.root, other.iter(), since);
    assert_eq!(names().len(), 2);
    // the first is older than the oldest entry
    let old = std::fs::File::open(place.notes().join(first.first().unwrap())).unwrap();
    old.set_modified(since + Duration::from_secs(9)).unwrap();
    let edge = since + Duration::from_secs(10);
    noted(&place.notes(), &place.root, other.iter(), edge);
    assert_eq!(names().len(), 1);
    assert_ne!(names(), first);
}
