use std::path::Path;

use serde_json::json;

use super::{last_title, title_line, Found, Session, BLOCK};

fn scratch(tag: &str) -> crate::tempdir::TempDir {
    let d = crate::tempdir::TempDir::new(&format!("guard-session-{tag}"));
    d
}

fn session(main: &Path, sessions: &Path, transcript: &str, id: &str) -> Session {
    let mut s = Session::from_input(
        &json!({"session_id": id, "cwd": "/nowhere", "transcript_path": transcript}),
    );
    s.main_seam = Some(main.to_string_lossy().into_owned());
    s.sessions_dir = sessions.to_path_buf();
    s
}

#[test]
fn the_claim_map_answers_first_and_is_read_once() {
    let d = scratch("map");
    std::fs::create_dir_all(d.join(".tooling/session-claims")).unwrap();
    std::fs::write(
        d.join(".tooling/session-claims/sid-1"),
        format!("{}/.clones/my-work\n", d.display()),
    )
    .unwrap();
    let s = session(&d, &d.join("none"), "", "sid-1");
    assert_eq!(s.name(), "my-work");
    assert_eq!(s.name(), "my-work");
    assert_eq!(s.reads.get(), 1, "the map read once a process");
    assert_eq!(s.clone_dir(), Some(d.join(".clones/my-work").as_path()));
}

#[test]
fn a_rename_in_the_transcript_names_an_unclaimed_session_in_kebab_case() {
    let d = scratch("title");
    let tp = d.join("t.jsonl");
    std::fs::write(&tp, "{\"type\": \"custom-title\", \"customTitle\": \"Old Name\"}\nnot json custom-title\n{\"type\": \"custom-title\", \"customTitle\": \"Diagram Backlog!\"}\n").unwrap();
    let s = session(&d, &d.join("none"), &tp.to_string_lossy(), "sid-2");
    assert_eq!(
        s.clone_dir(),
        Some(d.join(".clones/diagram-backlog").as_path())
    );
}

#[test]
fn the_sessions_json_names_it_else_and_a_derived_name_is_the_mirrors() {
    let d = scratch("json");
    let sd = d.join("sessions");
    std::fs::create_dir_all(&sd).unwrap();
    std::fs::write(
        sd.join("a.json"),
        r#"{"sessionId": "sid-3", "name": "Map work", "nameSource": "user"}"#,
    )
    .unwrap();
    std::fs::write(
        sd.join("b.json"),
        r#"{"id": "sid-4", "name": "whatever", "nameSource": "derived"}"#,
    )
    .unwrap();
    std::fs::write(sd.join("c.txt"), "ignored").unwrap();
    std::fs::write(sd.join("d.json"), "not json").unwrap();
    assert_eq!(session(&d, &sd, "", "sid-3").name(), "map-work");
    let mirror = d.file_name().unwrap().to_string_lossy().into_owned();
    assert_eq!(
        session(&d, &sd, "", "sid-4").name(),
        mirror
            .to_lowercase()
            .replace(|c: char| !c.is_ascii_alphanumeric() && c != '-', "")
    );
    assert_eq!(session(&d, &sd, "", "sid-5").name(), "", "unresolvable");
    assert_eq!(session(&d, &sd, "", "").name(), "", "no session id");
    assert!(session(&d, &d.join("missing"), "", "sid-6")
        .clone_dir()
        .is_none());
}

// The mirror is the main checkout, from the checkout itself and from any of its trees under `.worktrees/`; with no work tree, the
// tree the guard runs from.
#[test]
fn the_mirror_is_the_checkout_from_any_tree_of_it() {
    let checkout = crate::testkit::new_layout("guard-session-main", true);
    let b1 = checkout.join(".worktrees/b1/sub");
    std::fs::create_dir_all(&b1).unwrap();
    for cwd in [
        checkout.to_path_buf(),
        b1,
        checkout.join(".worktrees/coordinator"),
    ] {
        let mut s = Session::from_input(&json!({"cwd": cwd.to_string_lossy()}));
        s.main_seam = None;
        assert_eq!(s.main(), checkout.as_path(), "{}", cwd.display());
    }
    let mut none = Session::from_input(&json!({"cwd": "/"}));
    none.main_seam = None;
    assert_eq!(none.main(), std::path::Path::new("/diagram"));
}

#[test]
fn the_sessions_dir_defaults_under_home() {
    let env = |k: &str| (k == "HOME").then(|| "/h".to_owned());
    let s = Session::with_env(&json!({}), env);
    assert_eq!(s.sessions_dir, Path::new("/h/.claude/sessions"));
    assert!(s.main_seam.is_none());
    // `${CLONE_SESSIONS_DIR:-${HOME:-/home/agent}/.claude/sessions}`: an empty seam or home is none
    let empty = |_: &str| Some(String::new());
    let s = Session::with_env(&json!({}), empty);
    assert_eq!(s.sessions_dir, Path::new("/home/agent/.claude/sessions"));
    assert!(s.main_seam.is_none());
}

#[test]
fn the_seams_come_from_the_environment() {
    let env = |k: &str| match k {
        "CLONE_SESSIONS_DIR" => Some("/s".to_owned()),
        "CLONE_MAIN" => Some("/m".to_owned()),
        _ => None,
    };
    let s = Session::with_env(&json!({}), env);
    assert_eq!(
        (s.sessions_dir.as_path(), s.main()),
        (Path::new("/s"), Path::new("/m"))
    );
}

#[test]
fn the_gms_messages_are_read_once_and_the_rename_a_line_at_a_time() {
    let d = scratch("messages");
    let tp = d.join("t.jsonl");
    std::fs::write(&tp, "{\"type\": \"custom-title\", \"customTitle\": \"named\"}\n{\"type\": \"user\", \"message\": {\"content\": \"go\"}}\n").unwrap();
    let s = session(&d, &d.join("none"), &tp.to_string_lossy(), "sid-7");
    assert_eq!(s.name(), "named");
    assert_eq!(s.gm_messages(), ["go".to_owned()]);
    assert_eq!(s.gm_messages().len(), 1);
    // the rename and the transcript; a claim map that is not there is no read
    assert_eq!(s.reads.get(), 2);
    assert!(session(&d, &d, "/no/such", "x").gm_messages().is_empty());
}

// The guard log's name: the claim map's last line after its last `/`, a NUL dropped and a byte that is not UTF-8 one character,
// Python's surrogate.
#[test]
fn the_logs_name_is_the_last_line_of_the_claim_maps_text() {
    let d = scratch("map-text");
    let map = d.join(".tooling/session-claims");
    std::fs::create_dir_all(&map).unwrap();
    let named = |text: &[u8]| {
        std::fs::write(map.join("sid"), text).unwrap();
        session(&d, &d.join("none"), "", "sid").name()
    };
    assert_eq!(named(b"/m/.clones/one\n/m/.clones/two\n"), "two");
    assert_eq!(named(b"/m/.clones/one\n\n"), "", "the last line empty");
    assert_eq!(named(b"/m/.clones/trailing/"), "");
    assert_eq!(named(b"bare"), "bare");
    assert_eq!(named(b"/m/n\0ul"), "nul");
    assert_eq!(named(b"/m/caf\xff").chars().count(), 4);
    std::fs::write(map.join("sid"), b"/m/caf\xff").unwrap();
    let s = session(&d, &d.join("none"), "", "sid");
    assert!(
        s.clone_dir().is_none(),
        // a map that is not UTF-8 is no clone: the session's name is asked next, and here there is none
    );
    std::fs::remove_file(map.join("sid")).unwrap();
    std::fs::create_dir(map.join("sid")).unwrap();
    assert_eq!(
        session(&d, &d.join("none"), "", "sid").name(),
        "",
        // a directory is no map: the name source next, here none
    );
}

#[test]
fn a_map_that_cannot_be_read_names_nothing() {
    use std::os::unix::fs::PermissionsExt as _;
    let d = scratch("map-locked");
    let map = d.join(".tooling/session-claims");
    std::fs::create_dir_all(&map).unwrap();
    std::fs::write(map.join("sid"), "/m/.clones/x\n").unwrap();
    std::fs::set_permissions(map.join("sid"), std::fs::Permissions::from_mode(0o000)).unwrap();
    let s = session(&d, &d.join("none"), "", "sid");
    // a root run reads it anyway; either way the name is what the text or the failure gives
    let readable = std::fs::read(map.join("sid")).is_ok();
    assert_eq!(s.name(), if readable { "x" } else { "" });
    std::fs::set_permissions(map.join("sid"), std::fs::Permissions::from_mode(0o644)).unwrap();
}

// The odd records, read as Python reads them: a title or name that is not a string named by its `str()`, a dot file not globbed,
// `\r` a line's end, Python's whitespace in the kebab case, and a record that is no object ending the lookup.
#[test]
fn the_name_sources_read_as_the_python_read_them() {
    let d = scratch("odd-names");
    let sd = d.join("sessions");
    std::fs::create_dir_all(&sd).unwrap();
    let tp = d.join("t.jsonl");
    let titled = |text: &str| {
        std::fs::write(&tp, text).unwrap();
        session(&d, &sd, &tp.to_string_lossy(), "sid-t").name()
    };
    assert_eq!(
        titled("{\"type\": \"custom-title\", \"customTitle\": 42}\n"),
        "42"
    );
    assert_eq!(
        titled("{\"type\": \"custom-title\", \"customTitle\": \"a\"}\r{\"type\": \"custom-title\", \"customTitle\": \"b\"}\n"),
        "b",
        // a \r ends a line
    );
    assert_eq!(
        titled("{\"type\": \"custom-title\", \"customTitle\": \"x\\u001fy\"}\n"),
        "x-y"
    );
    assert_eq!(
        titled("{\"type\": \"custom-title\", \"customTitle\": \"   \"}\n"),
        "",
        // blank: the sessions json, here none
    );
    assert_eq!(
        titled("{\"type\": \"custom-title\", \"customTitle\": \"a\"}\n[\"custom-title\"]\n"),
        "",
        // a record that is no dict
    );
    std::fs::write(
        sd.join(".hidden.json"),
        r#"{"id": "sid-j", "name": "hidden"}"#,
    )
    .unwrap();
    std::fs::write(sd.join("n.json"), r#"{"id": "sid-n", "name": 7}"#).unwrap();
    assert_eq!(
        session(&d, &sd, "", "sid-j").name(),
        "",
        // a dot file is not globbed
    );
    assert_eq!(session(&d, &sd, "", "sid-n").name(), "7");
    // a name that is false (`0`) is no name: the mirror's own, as `str(name or "")` is blank
    std::fs::write(sd.join("m.json"), r#"{"id": "sid-zero", "name": 0}"#).unwrap();
    assert_eq!(
        session(&d, &sd, "", "sid-zero").name(),
        session(&d, &sd, "", "sid-derived-like")
            .main()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_lowercase()
            .replace(|c: char| !c.is_ascii_alphanumeric() && c != '-', "")
    );
    std::fs::write(sd.join("z.json"), "[1]").unwrap();
    assert_eq!(
        session(&d, &sd, "", "sid-nobody").name(),
        "",
        // a list ends the lookup
    );
    // the list removed before the next lookup: the files are read in the directory's order, which differs from one filesystem to
    // another, and where `z.json` comes before `n.json` it would end the lookup
    std::fs::remove_file(sd.join("z.json")).unwrap();
    std::fs::create_dir(d.join("dir.jsonl")).unwrap();
    assert_eq!(
        session(&d, &sd, &d.join("dir.jsonl").to_string_lossy(), "sid-n").name(),
        "7",
        // a directory is no transcript
    );
}

#[test]
fn a_transcript_that_cannot_be_opened_names_nothing() {
    use std::os::unix::fs::PermissionsExt as _;
    let d = scratch("locked-transcript");
    let sd = d.join("sessions");
    std::fs::create_dir_all(&sd).unwrap();
    std::fs::write(sd.join("a.json"), r#"{"id": "sid", "name": "listed"}"#).unwrap();
    let tp = d.join("t.jsonl");
    std::fs::write(&tp, "").unwrap();
    std::fs::set_permissions(&tp, std::fs::Permissions::from_mode(0o000)).unwrap();
    let readable = std::fs::File::open(&tp).is_ok();
    let name = session(&d, &sd, &tp.to_string_lossy(), "sid").name();
    assert_eq!(name, if readable { "listed" } else { "" });
    std::fs::set_permissions(&tp, std::fs::Permissions::from_mode(0o644)).unwrap();
}

#[test]
fn a_cwd_that_is_no_directory_has_no_top() {
    let d = scratch("no-top");
    std::fs::create_dir_all(d.join("repo/.git")).unwrap();
    std::fs::write(d.join("repo/file"), "").unwrap();
    for cwd in [
        String::new(),
        d.join("repo/missing").to_string_lossy().into_owned(),
        d.join("repo/file").to_string_lossy().into_owned(),
    ] {
        let mut s = Session::from_input(&json!({ "cwd": cwd }));
        s.main_seam = None;
        assert_ne!(s.main(), d.join("repo").as_path(), "{cwd}");
    }
}

// The transcript is read from its end, so a line that is no JSON object ends the lookup only where it stands after the last good
// record.
#[test]
fn a_line_that_is_no_object_ends_the_lookup_only_after_the_last_good_record() {
    let d = scratch("no-object-before");
    let tp = d.join("t.jsonl");
    let good =
        |name: &str| format!("{{\"type\": \"custom-title\", \"customTitle\": \"{name}\"}}\n");
    let named = |text: &str| {
        std::fs::write(&tp, text).unwrap();
        session(&d, &d.join("none"), &tp.to_string_lossy(), "sid-n").name()
    };
    assert_eq!(
        named(&format!("[\"custom-title\"]\n{}", good("after it"))),
        "after-it"
    );
    assert_eq!(
        named(&format!("{}\"custom-title\"\n{}", good("old"), good("new"))),
        "new"
    );
    assert_eq!(
        named(&format!("{}[\"custom-title\"]\n", good("before it"))),
        ""
    );
    assert_eq!(named("[\"custom-title\"]\n"), "");
}

// What a lookup found, as text a test can compare.
fn said(f: &Found) -> String {
    match f {
        Found::Name((n, _)) => format!("name:{n}"),
        Found::Nothing => "nothing".to_owned(),
        Found::Ended => "ended".to_owned(),
    }
}

// The test's oracle, a plain read forward: every line from the transcript's start, the last record winning and a line that is no
// object ending the lookup wherever it stands.
fn forward(text: &[u8]) -> String {
    let mut last = "nothing".to_owned();
    for part in text.split(|b| matches!(*b, b'\n' | b'\r')) {
        match title_line(part) {
            Some(Found::Ended) => return "ended".to_owned(),
            Some(f) => last = said(&f),
            None => {}
        }
    }
    last
}

// Read backward at every block size from one byte to past the file's length, the name is the forward read's: a record split across
// a block's edge at each of its bytes, a character split, a transcript shorter than a block, one with no record, an empty one, and
// a last line with no newline - whole, or still being written.
#[test]
fn the_title_read_backward_is_the_forward_reads_at_every_block_size() {
    let d = scratch("backward");
    let tp = d.join("t.jsonl");
    let rec = |name: &str| format!("{{\"type\": \"custom-title\", \"customTitle\": \"{name}\"}}");
    let user = "{\"type\": \"user\", \"message\": {\"content\": \"caf\u{e9} \u{5c71} custom-title in a message\"}}";
    let long = format!("{{\"type\": \"user\", \"text\": \"{}\"}}", "x".repeat(90));
    let cases = [
        (String::new(), "nothing"),
        (format!("{user}\n{long}\n"), "nothing"),
        (format!("{}\n", rec("only")), "name:only"),
        (rec("no newline"), "name:no newline"),
        (
            format!(
                "{}\n{user}\n{}\n{long}\n{user}\n",
                rec("old"),
                rec("n\u{e9}w")
            ),
            "name:n\u{e9}w",
        ),
        (format!("{}\r{}\r\n{long}", rec("a"), rec("b")), "name:b"),
        (
            format!(
                "{}\n{long}\n{{\"type\": \"custom-title\", \"customTit",
                rec("whole")
            ),
            "name:whole",
        ),
        (
            format!("{}\n{}\n{long}\n", rec("named"), rec("  ")),
            "name:named",
        ),
        (
            format!("{}\n{long}\n[\"custom-title\"]\n{user}\n", rec("before")),
            "ended",
        ),
        (format!("{long}\n\"custom-title\"\n{long}\n"), "ended"),
        (
            format!("not json custom-title\n{}\n\n\n", rec("after junk")),
            "name:after junk",
        ),
    ];
    for (text, want) in cases {
        std::fs::write(&tp, &text).unwrap();
        assert_eq!(forward(text.as_bytes()), want);
        for block in 1..=u64::try_from(text.len()).unwrap() + 2 {
            let got = last_title(&mut std::fs::File::open(&tp).unwrap(), block).unwrap();
            assert_eq!(said(&got), want, "block {block} of {text:?}");
        }
    }
    // the session's own read, at its own block: a transcript shorter than a block, and one of several blocks whose record is cut by an edge
    let named = |text: &str| {
        std::fs::write(&tp, text).unwrap();
        let s = session(&d, &d.join("none"), &tp.to_string_lossy(), "sid-b");
        (s.name(), s.reads.get())
    };
    assert_eq!(
        named(&format!("{}\n", rec("Short One"))),
        ("short-one".to_owned(), 1)
    );
    let pad = "y".repeat(usize::try_from(BLOCK).unwrap() - 20);
    let big = format!(
        "{}\n{pad}\n{}\n{pad}\n{}\n{pad}",
        rec("first"),
        rec("cut by the edge"),
        rec("Last One")
    );
    assert_eq!(named(&big), ("last-one".to_owned(), 1));
    assert_eq!(
        named(&format!("{}\n{pad}{pad}\n{user}\n", rec("far back"))).0,
        "far-back"
    );
}

// A transcript that stands and cannot be read gives no name, as one that cannot be opened: a directory opens and its read fails.
#[test]
fn a_transcript_that_cannot_be_read_ends_the_lookup() {
    let d = scratch("unreadable");
    assert!(last_title(&mut std::fs::File::open(&*d).unwrap(), 8).is_err());
}

// A worktree at `tree` of the repository whose common directory is `common` (`gitdir` and `commondir`, as git writes them).
fn worktree(common: &Path, tree: &Path, id: &str) {
    let gd = common.join("worktrees").join(id);
    std::fs::create_dir_all(&gd).unwrap();
    std::fs::create_dir_all(tree).unwrap();
    std::fs::write(gd.join("commondir"), "../..\n").unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
}

// In the develop branch layout a tree is `<checkout>/.worktrees/<role>`, so the mirror is the common directory's parent, never the
// tree's top; and once the registry names the coordinator's tree, that answers before the claim map.
#[test]
fn the_new_layout_s_mirror_is_the_checkout_and_its_clone_the_registry_s_coordinator() {
    let d = scratch("layout");
    let checkout = std::fs::canonicalize(&*d).unwrap().join("diagram");
    let common = checkout.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let coord = checkout.join(".worktrees/coordinator");
    worktree(&common, &coord, "coordinator");
    let b1 = checkout.join(".worktrees/b1");
    worktree(&common, &b1, "b1");
    std::fs::create_dir_all(b1.join("rust")).unwrap();
    let mut s = Session::from_input(&json!({"cwd": b1.join("rust").to_string_lossy()}));
    s.main_seam = None;
    // the checkout, not the tree's top
    assert_eq!(s.main(), checkout.as_path());
    // a `.git` naming no common directory that stands (gone, or of no form): the tree's own top, no checkout read from it
    for body in ["gitdir: /no/such/gitdir\n", "junk\n"] {
        let odd = checkout.join(".worktrees/odd");
        std::fs::create_dir_all(&odd).unwrap();
        std::fs::write(odd.join(".git"), body).unwrap();
        let mut o = Session::from_input(&json!({"cwd": odd.to_string_lossy()}));
        o.main_seam = None;
        assert_eq!(o.main(), odd.as_path(), "{body}");
    }

    // a claim map naming another clone: it answers while the registry names no coordinator
    std::fs::create_dir_all(checkout.join(".tooling/session-claims")).unwrap();
    std::fs::write(
        checkout.join(".tooling/session-claims/sid-l"),
        format!("{}/.clones/old-name\n", checkout.display()),
    )
    .unwrap();
    let before = session(&checkout, &d.join("none"), "", "sid-l");
    assert_eq!(
        before.clone_dir(),
        Some(checkout.join(".clones/old-name").as_path())
    );
    let entry = l7r_text::builder_pool::Tree {
        tree: coord.clone(),
        feature: String::new(),
        tasks: vec![l7r_text::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    l7r_text::builder_pool::write(&common, &[entry]).unwrap();
    let after = session(&checkout, &d.join("none"), "", "sid-l");
    // the registry first
    assert_eq!(after.clone_dir(), Some(coord.as_path()));
    // a session with no name at all: still the coordinator's tree
    let unnamed = session(&checkout, &d.join("none"), "", "sid-unnamed");
    assert_eq!(unnamed.clone_dir(), Some(coord.as_path()));
    // no session id
    let none = session(&checkout, &d.join("none"), "", "");
    assert!(none.clone_dir().is_none());
}

// The guard log's name follows `clone_dir`: the claim map's (or the name's) clone while the registry names no coordinator, the
// coordinator's tree's own name once it does, for a claimed session and an unnamed one alike; no id, no name.
#[test]
fn the_new_layout_names_the_coordinator_s_tree_in_the_guard_log() {
    let d = scratch("layout-name");
    let checkout = std::fs::canonicalize(&*d).unwrap().join("diagram");
    let common = checkout.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let coord = checkout.join(".worktrees/coordinator");
    worktree(&common, &coord, "coordinator");
    std::fs::create_dir_all(checkout.join(".tooling/session-claims")).unwrap();
    std::fs::write(
        checkout.join(".tooling/session-claims/sid-l"),
        format!("{}/.clones/old-name\n", checkout.display()),
    )
    .unwrap();
    let sd = d.join("sessions");
    std::fs::create_dir_all(&sd).unwrap();
    std::fs::write(
        sd.join("1.json"),
        r#"{"sessionId": "sid-r", "name": "Renamed One"}"#,
    )
    .unwrap();
    assert_eq!(session(&checkout, &sd, "", "sid-l").name(), "old-name");
    assert_eq!(session(&checkout, &sd, "", "sid-r").name(), "renamed-one");
    assert_eq!(session(&checkout, &sd, "", "sid-unnamed").name(), "");

    let entry = l7r_text::builder_pool::Tree {
        tree: coord.clone(),
        feature: String::new(),
        tasks: vec![l7r_text::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    l7r_text::builder_pool::write(&common, &[entry]).unwrap();
    for id in ["sid-l", "sid-r", "sid-unnamed"] {
        let s = session(&checkout, &sd, "", id);
        assert_eq!(s.name(), "coordinator", "{id}: the registry first");
        assert_eq!(s.clone_dir(), Some(coord.as_path()), "{id}");
        assert_eq!(s.name(), "coordinator", "{id}: read once, the same");
    }
    assert_eq!(session(&checkout, &sd, "", "").name(), "", "no session id");
}

// Catches a session standing in a scratch repository inside a tree that is given that repository for its mirror, and so no tree.
#[test]
fn a_scratch_repository_inside_a_tree_keeps_the_project_s_mirror_and_tree() {
    let d = crate::testkit::new_layout("session-scratch", true);
    let scratch = d.join(".worktrees/b1/scratch");
    std::fs::create_dir_all(scratch.join(".git")).unwrap();
    let s = Session::from_input(&serde_json::json!({"session_id": "s", "cwd": scratch}));
    assert_eq!(s.main(), d.as_path());
    let coordinator = d.join(".worktrees/coordinator");
    assert_eq!(s.clone_dir(), Some(coordinator.as_path()));
}
