// THE WORLD'S START, MADE ONCE. Every case begins at the same repository, and making it starts git fourteen times. So one is made in the
// test process and read into memory, and each case has its files written: as they stand, but that in git's own text files and the
// lane's registry each path of the made one is written over with the case's.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_os::tempdir::TempDir;
use l7r_text::builder_pool;

use super::{DEVELOP, FEATURE, PLAN, SPEC, SPEC_MD, STAGING, TASKS, TASKS_MD, TOOL};

// One file or, holding none, one directory of the made start, by its path there.
struct Piece {
    at: PathBuf,
    holds: Option<(Vec<u8>, u32)>,
}

struct Start {
    // where it was made, which its files name
    home: String,
    pieces: Vec<Piece>,
}

// The start written into `to`, an empty directory.
pub(super) fn write_to(to: &Path) {
    static MADE: OnceLock<Start> = OnceLock::new();
    let start = MADE.get_or_init(|| {
        let dir = made();
        let mut pieces = Vec::new();
        read(dir.path(), dir.path(), &mut pieces);
        Start {
            home: text_of(dir.path()),
            pieces,
        }
    });
    let here = text_of(to);
    for piece in &start.pieces {
        let at = to.join(&piece.at);
        let Some((bytes, mode)) = &piece.holds else {
            std::fs::create_dir_all(&at).unwrap();
            continue;
        };
        // an object or an index is no text, and names no path of the start's
        let named = std::str::from_utf8(bytes).map(|t| t.replace(&start.home, &here));
        std::fs::write(
            &at,
            named.map_or_else(|_| bytes.clone(), String::into_bytes),
        )
        .unwrap();
        std::fs::set_permissions(&at, std::fs::Permissions::from_mode(*mode)).unwrap();
    }
}

fn text_of(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

// Every directory and file under `dir`, each directory before what it holds, by its path from `top`.
fn read(top: &Path, dir: &Path, pieces: &mut Vec<Piece>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        let at = path.strip_prefix(top).unwrap().to_path_buf();
        let meta = entry.metadata().unwrap();
        if meta.is_dir() {
            pieces.push(Piece { at, holds: None });
            read(top, &path, pieces);
            continue;
        }
        let holds = Some((std::fs::read(&path).unwrap(), meta.permissions().mode()));
        pieces.push(Piece { at, holds });
    }
}

fn made() -> TempDir {
    let dir = TempDir::new("flow-start");
    let root = dir.join("clone");
    std::fs::create_dir_all(&root).unwrap();
    // no sample hooks to copy
    git(&root, &["init", "-q", "-b", "main", "--template="]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    put(&root, &format!("{SPEC}/tasks.md"), TASKS_MD);
    l7r_gate_core::ci::fixtures::tasks(&root, SPEC, &TASKS);
    put(&root, &format!("{SPEC}/plan.md"), PLAN);
    put(&root, &format!("{SPEC}/spec.md"), SPEC_MD);
    put(&root, "a.txt", "a\n");
    // the gate's tools a stand-in that passes
    std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
    l7r_gate_core::write_executable(&root.join(TOOL), "#!/bin/sh\nexit 0\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the flow's start"]);
    let bare = text_of(&dir.join("origin.git"));
    let init = ["init", "-q", "--bare", "-b", "main", "--template=", &bare];
    git(&root, &init);
    git(&root, &["remote", "add", "origin", &bare]);
    git(&root, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    git(&root, &["fetch", "-q", "origin", "main"]);
    for r in [STAGING, DEVELOP] {
        git(&root, &["update-ref", r, "HEAD"]);
    }
    let common = root.join(".git");
    let _ = l7r_gate_core::ci::layout_world::coordinator_tree(&root);
    let by = l7r_lane::tiers::By {
        why: "the flow test hands in onto staging",
        who: "t",
        utc: "2026-12-13T00:00:00Z",
    };
    let clone = l7r_lane_facts::knobs::clone_of(&common);
    l7r_lane::tiers::set(&clone, l7r_lane_facts::knobs::HAND_IN_BASE, "staged", by).unwrap();
    let tree: PathBuf = dir.join("t01");
    git(
        &root,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &text_of(&tree),
            STAGING,
        ],
    );
    let mut trees = builder_pool::read_all(&common);
    trees.push(builder_pool::Tree {
        tree,
        feature: FEATURE.to_owned(),
        tasks: vec!["T01".to_owned()],
        since: String::new(),
    });
    builder_pool::write(&common, &trees).unwrap();
    dir
}
