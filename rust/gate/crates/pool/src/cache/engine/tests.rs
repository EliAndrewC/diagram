// The engines' identities and the launcher.
//
// Research: the engines' tests - NONE: fixtures and assertions, deciding nothing about a map

use std::path::Path;

use super::{gnu_build_id, identity, run, Binaries, Engine, Launcher};
use crate::walk::Kind;

// This test binary, linked as the engines are, carries a GNU build id; a file with none is hashed whole; one not there is an error;
// a file shaped like an ELF header that does not hold its notes is no build id.
#[test]
fn a_binary_is_its_build_id_and_any_other_file_its_hash() {
    let me = std::env::current_exe().unwrap();
    let (id, hashed) = identity(&me).unwrap();
    assert!(id.starts_with("gnu:") && id.len() > 20 && hashed == 0);
    let dir = karo_os::tempdir::TempDir::new("cache-engine");
    let script = dir.path().join("s");
    std::fs::write(&script, "#!/bin/sh\n").unwrap();
    assert_eq!(
        identity(&script).unwrap(),
        (
            format!("sha256:{}", karo_base::sha256::hex(b"#!/bin/sh\n")),
            10
        )
    );
    assert!(identity(&dir.path().join("none")).is_err());
    // an ELF64 header naming one program header past the file's end
    let mut head = vec![0u8; 64];
    head[..6].copy_from_slice(b"\x7fELF\x02\x01");
    head[0x20] = 64;
    head[0x36] = 56;
    head[0x38] = 1;
    let elf = dir.path().join("elf");
    std::fs::write(&elf, &head).unwrap();
    assert_eq!(gnu_build_id(&elf), None);
    // two program headers, a load segment and then the notes: notes that run past the file's end, a note of another kind, a whole GNU
    // note, and a GNU note cut short
    let note = |kind: u8, desc: &[u8], end: usize| {
        let mut b = head.clone();
        b[0x38] = 2;
        let mut load = vec![0u8; 56];
        load[0] = 1;
        b.extend(load);
        let mut ph = vec![0u8; 56];
        ph[0] = 4;
        ph[0x08] = 176;
        ph[0x20] = u8::try_from(end).unwrap();
        b.extend(ph);
        let mut n = vec![
            4,
            0,
            0,
            0,
            u8::try_from(desc.len()).unwrap(),
            0,
            0,
            0,
            kind,
            0,
            0,
            0,
        ];
        n.extend(b"GNU\0");
        n.extend(desc);
        b.extend(n);
        b
    };
    for (kind, desc, end, want) in [
        (3u8, &b"\xab\xcd"[..], 200usize, None),
        (1, b"\xab\xcd\x00\x00", 20, None),
        (3, b"\xab\xcd\x00\x00", 20, Some("abcd0000".to_owned())),
        (3, b"\xab\xcd\x00\x00", 18, None),
    ] {
        std::fs::write(&elf, note(kind, desc, end)).unwrap();
        assert_eq!(gnu_build_id(&elf), want, "{kind} {end}");
    }
    std::fs::write(&elf, b"\x7fELF\x01\x01").unwrap();
    assert_eq!(gnu_build_id(&elf), None);
}

// Each live kind's engine, and none for a frozen exhibit or an unclassified folder.
#[test]
fn each_live_kind_names_its_engine() {
    assert_eq!(Engine::of(Kind::Hamlet), Some(Engine::Hamlet));
    assert_eq!(Engine::of(Kind::Compound), Some(Engine::BuildingMaps));
    assert_eq!(Engine::of(Kind::HandSheet), Some(Engine::BuildingMaps));
    assert_eq!(Engine::of(Kind::Frozen), None);
    assert_eq!(Engine::of(Kind::Report), None);
    assert_eq!(
        (Engine::Hamlet.word(), Engine::BuildingMaps.word()),
        ("hamlet", "building-maps")
    );
}

// The launcher is asked for the fresh binary - building it, or with `STALE_OK` building none - and its refusals say which; a binary
// is run from the root with the tree named to it.
#[test]
fn the_launcher_names_a_fresh_binary_or_says_why_not() {
    let dir = karo_os::tempdir::TempDir::new("cache-launcher");
    let root = dir.path();
    let gates = root.join("scripts/gates");
    std::fs::create_dir_all(&gates).unwrap();
    let launcher = gates.join("karo-gate.sh");
    // written by `install`, never by this process: a script it wrote itself can fail with "Text file busy" when run
    karo_gate_core::write_executable(
        &launcher,
        "#!/bin/sh\n[ -n \"$KARO_GATE_STALE_OK\" ] && exit 1\n[ \"$1\" = hamlet ] && { echo 'it failed' >&2; exit 1; }\necho \"/bin/$1-$KARO_GATE_PRINT_FRESH\"\n",
    );
    let mut built = Launcher {
        root: root.to_path_buf(),
        build: true,
    };
    assert_eq!(
        built.binary(Engine::BuildingMaps).unwrap(),
        Path::new("/bin/building-maps-1")
    );
    assert!(built
        .binary(Engine::Hamlet)
        .unwrap_err()
        .contains("could not be built - fix what the build names: it failed"));
    let mut stale = Launcher {
        root: root.to_path_buf(),
        build: false,
    };
    assert!(stale
        .binary(Engine::BuildingMaps)
        .unwrap_err()
        .contains("older than its sources"));
    // a project that holds no launcher is served by the running build's (S2841)
    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    let project = root.join("project");
    std::fs::create_dir_all(&project).unwrap();
    karo_os::testkit::tools_elsewhere(root, &root.join("kept"));
    let mut served = Launcher {
        root: project,
        build: true,
    };
    let named = served.binary(Engine::BuildingMaps).unwrap();
    assert_eq!(named, Path::new("/bin/building-maps-1"));
    karo_text::env::unset("KARO_GATE_STARTED");
    let mut none = Launcher {
        root: root.join("nowhere"),
        build: true,
    };
    assert!(none
        .binary(Engine::BuildingMaps)
        .unwrap_err()
        .contains("did not start"));
    let ran = run(
        root,
        Path::new("/bin/sh"),
        &[
            "-c".into(),
            "pwd; echo \"$KARO_GATE_TREE\" >&2; exit 3".into(),
        ],
    )
    .unwrap();
    assert_eq!(
        (ran.code, ran.stdout.trim(), ran.stderr.trim()),
        (3, root.to_str().unwrap(), root.to_str().unwrap())
    );
    assert!(run(root, &root.join("none"), &[])
        .unwrap_err()
        .contains("did not start"));
}

// A tooling crate's change is no drawing's; an engine's source, the workspace's lock, a pool spec and the building types' declaration each
// are.
#[test]
fn a_drawing_is_drawn_from_its_engines_sources_and_specs_alone() {
    for p in [
        "rust/gate/crates/lane/src/lane.rs",
        "rust/maps/reviews/src/reviews/owed.rs",
        "rust/guard/src/guards/pool_idle_hooks.rs",
        "scripts/gates/review-gate.sh",
        "map-data/interactive/assets/choices.json",
        "pool/legacy/hamlets/h/h.json",
        "specs/open/features/462-efficiency-backlog/tasks.md",
    ] {
        assert!(!super::drawn_from(p), "{p}");
    }
    for p in [
        "rust/building_maps/src/compound/cli.rs",
        "rust/phases/src/lib.rs",
        "rust/gate/crates/pool/src/cache.rs",
        "rust/guard/shared/lane/src/tiers.rs",
        "rust/maps/record/src/lib.rs",
        "rust/Cargo.lock",
        "pool/hamlets/sawada/sawada.spec.json",
        "map-data/buildings/types.json",
    ] {
        assert!(super::drawn_from(p), "{p}");
    }
}

// The list holds what each engine is built from: every crate its manifests reach and every file those compile in from outside, asked of the
// walk the launcher itself asks (`tools_closure` and `tools_outside`). A crate that moves, or a new one an engine comes to build on, fails here
// until the list names it, where the review gate would redraw no map for an edit of it. In a project with no `scripts/hooks/lib` of its own the
// walk is the running build's; the crates it takes from that build's `source/` stand outside the tree, where no change of the tree's is, so
// `at_least` counts the crates that both keep.
#[test]
fn the_list_holds_every_source_an_engine_is_built_from() {
    let tree = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let tree = tree.canonicalize().unwrap();
    for (engine, at_least) in [("rust/building_maps", 5), ("rust/phases", 1)] {
        let walk = r#"at=$1; [ -d "$at/scripts/hooks/lib" ] || at=${KARO_TOOLS_DIR:-$HOME/.cache/l7r-tools}/running
            . "$at/scripts/hooks/lib/tool-command.sh"; tools_closure "$1" "$2"; tools_outside "$1"
            printf '%s/\n' "${TOOLS_PATHS[@]}"; printf '%s\n' "${TOOLS_OUTSIDE[@]}""#;
        let mut cmd = std::process::Command::new("bash");
        cmd.args(["-c", walk, "walk"]).arg(&tree).arg(engine);
        let said = String::from_utf8(karo_os::spawn::output(&mut cmd).unwrap().stdout).unwrap();
        let own = format!("{}/", tree.display());
        let sources: Vec<&str> = said.lines().filter_map(|l| l.strip_prefix(&own)).collect();
        assert!(sources.len() >= at_least, "{engine}: {said}");
        for source in sources {
            assert!(super::drawn_from(source), "{engine}: {source}");
        }
    }
}
