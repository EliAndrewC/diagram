// A staged path the index holds stale, an earlier HEAD's copy with HEAD's own on disk, is put right and stops no filing; any other
// staged path is somebody's, and stops it as before. On the real git, whose index is the question.

use karo_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::super::{file, file_committed, stale};
use super::{World, UNSET};

const NOTE: &str = "specs/open/standalone-tasks/S5.md";
const NEW: &str = "specs/open/standalone-tasks/S6.md";
const TASK: &str = "---\nid: S5\ntitle: five\ntype: Lane\n---\n";

// A clone whose HEAD changed `NOTE` and added `NEW`, one commit past `staging`.
fn world(tag: &str) -> World {
    let w = World::on_git(tag, UNSET);
    put(&w.root, NOTE, TASK);
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the first note"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    put(&w.root, NOTE, &noted());
    put(&w.root, NEW, &TASK.replace("S5", "S6"));
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the second note"]);
    w
}

// `NOTE` as HEAD holds it.
fn noted() -> String {
    format!("{TASK}\nA note.\n")
}

// The index as a late write of an old copy leaves it: `NOTE` at its first text and `NEW` not there.
fn index_left_behind(w: &World) {
    git(&w.root, &["reset", "-q", "HEAD~1", "--", NOTE, NEW]);
    // `reset -- paths` moves no HEAD: both are staged against it
    let staged = git(&w.root, &["diff", "--cached", "--name-only"]);
    assert_eq!(staged, format!("{NOTE}\n{NEW}"));
}

// Catches the filing of 2026-12-26 refused as unfinished work over a note nobody had staged.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.filing_spares_tick.
#[test]
fn an_index_left_at_an_earlier_commit_s_copy_stops_no_filing() {
    let w = world("file-staged-stale");
    index_left_behind(&w);
    let said = file_committed(&w.root, None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(w.rev(STAGING), w.rev("HEAD"));
    assert_eq!(std::fs::read_to_string(w.root.join(NOTE)).unwrap(), noted());
    assert_eq!(git(&w.root, &["status", "--porcelain"]), "");
}

// Catches a sparing wider than that: a text no former HEAD held, an old text the file on disk holds too, a file no longer HEAD's own, a
// change of mode, and a name git quotes each stay staged and are refused.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.filing_spares_tick.
#[test]
fn a_path_somebody_staged_still_stops_the_filing() {
    let w = world("file-staged-not-stale");
    let staged_as = |text: &str, on_disk: &str| {
        put(&w.root, NOTE, text);
        git(&w.root, &["add", NOTE]);
        put(&w.root, NOTE, on_disk);
        assert_eq!(stale::put_right(&w.root), Ok(Vec::new()), "{text}");
        let said = file(&w.root, "a note", &[], None);
        assert_eq!(said.code, 2, "{}", said.stdout);
        let why = "1 staged path(s) stand uncommitted";
        assert!(said.stderr.contains(why), "{}", said.stderr);
        git(&w.root, &["reset", "-q", "--hard"]);
    };
    staged_as("somebody's\n", &noted());
    staged_as(TASK, TASK);
    staged_as(TASK, "somebody's\n");
    git(&w.root, &["update-index", "--chmod=+x", NOTE]);
    assert_eq!(stale::put_right(&w.root), Ok(Vec::new()));
    git(&w.root, &["reset", "-q", "--hard"]);
    put(&w.root, "docs/a\"b.md", "quoted\n");
    git(&w.root, &["add", "-A"]);
    assert_eq!(stale::put_right(&w.root), Ok(Vec::new()));
}
