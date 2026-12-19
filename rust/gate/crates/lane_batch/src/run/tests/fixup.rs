// A RED BATCH'S FIX-UP, end to end (feature 461 T120; US4, FR-004, FR-005 as amended 2026-11-28): the world its one kept real-git test
// (`e2e`) runs in. What the fix-up decides is tested on descriptions held in memory since 491 T06 (plan D1, D4): `run/fixup/`'s and
// `run/red.rs`'s own tests, each removed test's row in `specs/491-fast-tests/plan/map-runner-run.tsv`.

use super::super::fixup::{self, Fix};
use super::*;

mod e2e;

// The landing red with the common directory's `gap` file's text while the tree holds no `fixed.txt` - the file a fix-up adds: the
// text printed first, so a task's Phase line is written beside it, and the landing ended ([`GAP_ENDS`]) before its own `red` check.
const GAP: &str = "land:\n\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/gap\" ] && [ ! -f fixed.txt ]; then cat \"$$c/gap\"; fi\n";
const RED_CHECK: &str = "\t@if [ -f \"$$(git rev-parse --git-common-dir)/red\" ]";
const GAP_ENDS: &str = "\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/gap\" ] && [ ! -f fixed.txt ]; then exit 1; fi\n";

// A world whose `origin/main` holds that landing, its gate red with `gap`: the cover step's own lines.
fn gapped(tag: &str, gap: &str) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let makefile = makefile.replace("land:\n", GAP);
    assert!(makefile.contains(RED_CHECK));
    let ended = format!("{GAP_ENDS}{RED_CHECK}");
    put(&w.clone, "Makefile", &makefile.replace(RED_CHECK, &ended));
    git(&w.clone, &["commit", "-qam", "the gap's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    std::fs::write(w.common.join("gap"), gap).unwrap();
    w
}

// A fix-up builder's one commit on top of batch `id` as carried, adding `file`, kept at the batch's ref.
fn fix(w: &World, id: &str, file: &str) -> String {
    let name = format!("{}{id}", fixup::REF);
    let tree = w.dir.path().join(format!("fix-{id}-{file}"));
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, &name]);
    put(&tree, file, "fixed\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "the fix-up"]);
    let sha = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", &name, &sha]);
    sha
}

fn of(w: &World, event: &str) -> Vec<Value> {
    let own = |x: &Value| x["event"] == event;
    w.lane().into_iter().filter(own).collect()
}

// The landing's stand-in writes what each attempt was told to the common directory's `told`: its attempt, and what it keeps.
fn telling(w: &World) {
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let told = "land:\n\t@echo \"$$L7R_LANE_ATTEMPT|$$L7R_KEPT_ACROSS\" >> \"$$(git rev-parse --path-format=absolute --git-common-dir)/told\"\n";
    put(&w.clone, "Makefile", &makefile.replacen("land:\n", told, 1));
    git(&w.clone, &["commit", "-qam", "the told stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
}

fn told(w: &World) -> Vec<String> {
    let text = std::fs::read_to_string(w.common.join("told")).unwrap_or_default();
    text.lines().map(str::to_owned).collect()
}
