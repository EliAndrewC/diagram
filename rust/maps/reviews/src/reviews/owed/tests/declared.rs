// What a feature's `## Occasions` must say for a delta: a Rust stage's placement change refused undeclared, a declaration naming no
// element or no pool map refused with its form, a tweak's commit line never refused, and only a line naming the started task - or a
// commit's `Occasion:` line - answering the delta.

use super::*;
use karo_gate_core::ci::fixtures::{relist, task_files};

// A Rust stage outside the drawing code `redrawn` reads: the seat's gap, a test module beside it, and a compound's layout.
const SEAT: &str = "// the seat\nconst GAP_FT: f64 = 7.0;\n\npub fn seat(n: usize) -> f64 {\n    n as f64 * GAP_FT\n}\n\n\
                    #[cfg(test)]\nmod tests {\n    fn t() {\n        let _ = 1;\n    }\n}\n";

// `path`'s text with `from` replaced by `to`.
fn swap(root: &Path, path: &str, from: &str, to: &str) {
    let text = std::fs::read_to_string(root.join(path)).unwrap();
    assert!(text.contains(from), "{from:?} in {path}");
    put(root, path, &text.replacen(from, to, 1));
}

// A stage whose non-test code changed - placement code in `rust/phases/src/` outside the driver, or the compound's layout - is refused
// until the feature declares its occasions, the refusal naming the file; a comment, a test module, a test file or a file only moved is no
// change.
// Asserts REVIEW_OWED_ON_OCCASION.undeclared_refused.
#[test]
fn a_rust_stages_change_is_refused_until_an_occasion_is_declared() {
    let r = repo("stages");
    put(&r, "rust/phases/src/seat.rs", SEAT);
    put(&r, "rust/phases/src/seat/tests.rs", "fn t() {}\n");
    put(
        &r,
        "rust/building_maps/src/compound/layout.rs",
        "pub fn court(w: f64) -> f64 {\n    w / 2.0\n}\n",
    );
    put(
        &r,
        "rust/building_maps/src/compound/gen_tests.rs",
        "fn t() {}\n",
    );
    commit(&r, "stages");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    let reset = || {
        gits(
            &r,
            "git checkout -q -- rust && git clean -fdq rust specs .tooling",
        );
    };
    swap(
        &r,
        "rust/phases/src/seat.rs",
        "// the seat",
        "// the seat, its gap",
    );
    swap(&r, "rust/phases/src/seat.rs", "let _ = 1;", "let _ = 2;");
    put(
        &r,
        "rust/phases/src/seat/tests.rs",
        "fn t() { let _ = 3; }\n",
    );
    put(
        &r,
        "rust/building_maps/src/compound/gen_tests.rs",
        "fn t() { let _ = 3; }\n",
    );
    assert_eq!(check_declared(&r), None);
    swap(&r, "rust/phases/src/seat.rs", "7.0", "8.0");
    let refusal = check_declared(&r).unwrap();
    assert!(refusal.starts_with(
        "drawing or placement code moved (rust/phases/src/seat.rs) and no declaration answers"
    ));
    // it owes no unit by itself: the feature declares what it re-places
    assert!(owed_slugs(&r).is_empty());
    started(&r, "900-x", "T1");
    feature(
        &r,
        "900-x",
        "- [ ] T1\n\n## Occasions\n\n- none: T1 - the gap a guess moved\n",
    );
    assert_eq!(check_declared(&r), None);
    reset();
    swap(
        &r,
        "rust/building_maps/src/compound/layout.rs",
        "w / 2.0",
        "w / 3.0",
    );
    assert!(check_declared(&r)
        .unwrap()
        .contains("(rust/building_maps/src/compound/layout.rs)"));
    reset();
    gits(
        &r,
        "git mv rust/phases/src/seat.rs rust/phases/src/seats.rs",
    );
    assert_eq!(check_declared(&r), None);
}

// A declaration naming no element (`placement-changed: - on kuwabata`) would be a unit `glyph-check--` on no map, which nobody could run.
// It is refused with its form, owing nothing, with no code touched too; and so is a line naming nothing at all, an unknown occasion, and
// a line of another kind naming no map or sheet.
// Asserts REVIEW_OWED_ON_OCCASION.line_runnable.
#[test]
fn a_declaration_naming_no_element_is_refused_with_its_form() {
    let r = repo("no-element");
    hamlet(&r, "kuwabata", &["marsh"]);
    commit(&r, "map");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    feature(
        &r,
        "900-x",
        "- [ ] T1\n\n## Occasions\n\n- placement-changed: - on kuwabata\n",
    );
    let (_, units, problems) = all_owed(&r);
    assert!(units.is_empty(), "{:?}", slugs(&units));
    let line = "`- placement-changed: - on kuwabata` (specs/open/features/900-x) names no element";
    assert!(problems.iter().any(|p| p.contains(line)), "{problems:?}");
    let refusal = check_declared(&r).unwrap();
    assert!(refusal.contains(line), "{refusal}");
    assert!(refusal
        .contains("`- placement-changed: <element>` or `- placement-changed: <element> on <map>`"));
    feature(
        &r,
        "900-x",
        "- [ ] T1\n\n## Occasions\n\n- glyph-redrawn:\n- new-form: ?\n- new-program: granary\n- new-program: ? s\n- placement-change: marsh\n- none:\n",
    );
    assert!(all_owed(&r).1.is_empty());
    let refusal = check_declared(&r).unwrap();
    for part in [
        "`- glyph-redrawn:` (specs/open/features/900-x) names no element",
        "`- new-form: ?` (specs/open/features/900-x) names no map",
        "`- new-program: granary` (specs/open/features/900-x) names no sheet",
        "`- new-program: ? s` (specs/open/features/900-x) names no program",
        "`- none:` (specs/open/features/900-x) names no reason - write it `- none: <why>`",
        "`- placement-change: marsh` (specs/open/features/900-x) is no occasion (one of glyph-redrawn,",
    ] {
        assert!(refusal.contains(part), "{part} in {refusal}");
    }
    feature(
        &r,
        "900-x",
        "- [ ] T1\n\n## Occasions\n\n- placement-changed: marsh on kuwabata - T236\n",
    );
    assert_eq!(owed_slugs(&r), ["glyph-check--marsh--kuwabata"]);
    assert_eq!(check_declared(&r), None);
}

// A building sheet's placeholder marks (`data-kind="-"`, the compound's title) are no element: read as one, a sheet whose base drawing
// could not be read would owe `glyph-check----<sheet>` and `size-audit--`, units nobody can run. A sheet's kinds leave them out, as a
// hamlet's ink census does.
// Asserts REVIEW_OWED_ON_OCCASION.change_detected.
#[test]
fn a_sheets_placeholder_mark_is_no_element() {
    let r = repo("placeholder");
    sheet(&r, "pool", "s", &["gate", "-", "place"]);
    let owed = owed_slugs(&r);
    assert_eq!(
        owed,
        [
            "building-review--s",
            "glyph-check--gate--s",
            "size-audit--gate"
        ]
    );
}

// A tweak's `Occasion:` commit line is never refused with its form: a commit message cannot be rewritten, so the refusal could not be
// met. A line naming no element owes no unit and is a problem line; one with nothing after its colon declares nothing (`Occasion: none:`
// is no declaration), so undeclared code is still refused.
// Asserts REVIEW_OWED_ON_OCCASION.line_runnable.
#[test]
fn a_tweaks_commit_line_is_never_refused_with_its_form() {
    let r = repo("tweak-form");
    hamlet(&r, "kuwabata", &["marsh"]);
    put(&r, "rust/phases/src/seat.rs", SEAT);
    commit(&r, "map");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    gits(&r, "git commit -q --allow-empty -m tweak -m 'Occasion: placement-changed: - on kuwabata' -m 'Occasion: bogus: x'");
    let (_, units, problems) = all_owed(&r);
    assert!(units.is_empty());
    assert!(problems[0].starts_with(
        "`- placement-changed: - on kuwabata` (the delta's commit messages) names no element"
    ));
    assert_eq!(check_declared(&r), None);
    let r = repo("tweak-blank");
    put(&r, "rust/phases/src/seat.rs", SEAT);
    commit(&r, "stage");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    swap(&r, "rust/phases/src/seat.rs", "7.0", "8.0");
    commit(&r, "the gap");
    gits(
        &r,
        "git commit -q --allow-empty -m tweak -m 'Occasion: none:'",
    );
    assert!(check_declared(&r)
        .unwrap()
        .starts_with("drawing or placement code moved (rust/phases/src/seat.rs)"));
}

// A tweak's commit line that owes nothing anyone can run - an unknown occasion, a line naming no element, a map the pool does not hold -
// answers nothing, so undeclared placement code beside it is still refused; a later commit can carry a line that does answer.
// Asserts REVIEW_OWED_ON_OCCASION.line_runnable.
// Asserts REVIEW_OWED_ON_OCCASION.undeclared_refused.
#[test]
fn a_misformed_commit_line_answers_no_undeclared_code() {
    let r = repo("tweak-misformed");
    hamlet(&r, "kuwabata", &["marsh"]);
    put(&r, "rust/phases/src/seat.rs", SEAT);
    commit(&r, "stage");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    swap(&r, "rust/phases/src/seat.rs", "7.0", "8.0");
    commit(&r, "the gap");
    for line in [
        "Occasion: bogus: x",
        "Occasion: placement-changed: - on kuwabata",
        "Occasion: placement-changed: marsh on nowhere",
    ] {
        gits(
            &r,
            &format!("git commit -q --allow-empty -m tweak -m '{line}'"),
        );
        assert!(check_declared(&r)
            .unwrap()
            .starts_with("drawing or placement code moved (rust/phases/src/seat.rs)"));
    }
    gits(
        &r,
        "git commit -q --allow-empty -m tweak -m 'Occasion: placement-changed: marsh on kuwabata - the gap'",
    );
    assert_eq!(check_declared(&r), None);
}

// An `## Occasions` section answers the refusal only by a declaration that answers THIS delta: a line of an active feature's section
// naming the task the landing holds (`make task-start`'s mark, a task not ticked at the base), or a commit's `Occasion:` line. A section
// whose every line has landed, or whose lines name other tasks, would otherwise let any change through. The fixture is such a delta: a
// stage's code changed, a stage's comment, and three features' sections, none naming the started task.
// Asserts REVIEW_OWED_ON_OCCASION.undeclared_refused.
#[test]
fn only_a_line_naming_the_started_task_answers_the_delta() {
    let r = repo("t236");
    put(
        &r,
        "rust/phases/src/waterward.rs",
        "pub fn strip(w: f64) -> f64 {\n    w\n}\n",
    );
    put(
        &r,
        "rust/phases/src/field/dike.rs",
        "// the dike\npub fn dike() {}\n",
    );
    feature(
        &r,
        "444-w",
        "- [x] T16 the field\n- [ ] T17 next\n\n## Occasions\n\n- none: T01 - tooling\n",
    );
    feature(
        &r,
        "451-t",
        "- [ ] T26 the event log\n\n## Occasions\n\n- none: tooling only - no map feature, glyph or placement rule\n",
    );
    feature(
        &r,
        "449-r",
        "- [x] T234 the sluice\n- [ ] T236 the reed strip\n\n## Occasions\n\n- none: phase 1 moves the guards\n\
         - none: T234 - the sluice's frame, set aside\n",
    );
    commit(&r, "base");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    swap(
        &r,
        "rust/phases/src/waterward.rs",
        "    w\n",
        "    w - 1.0\n",
    );
    swap(
        &r,
        "rust/phases/src/field/dike.rs",
        "// the dike",
        "// the dike's face",
    );
    relist(
        &r.join("specs/open/features/444-w"),
        "- [ ] T17",
        "- [x] T17",
    );
    relist(
        &r.join("specs/open/features/451-t"),
        "- [ ] T26",
        "- [x] T26",
    );
    commit(&r, "449 T236 and 451 T26");
    started(&r, "449-r", "T236");
    let refusal = check_declared(&r).unwrap();
    assert!(
        refusal.starts_with("drawing or placement code moved (rust/phases/src/waterward.rs) and")
    );
    assert!(refusal.contains(
        "the started task, 449 T236 (`make task-start`), is named by no line of its `## Occasions`"
    ));
    assert!(refusal.contains("`- none: T236 - <why>`"), "{refusal}");
    // a line naming another task, or one whose id only begins with this one's, answers nothing
    swap(
        &r,
        "specs/open/features/449-r/tasks.md",
        "set aside\n",
        "set aside\n- none: T23 - and T2360, other tasks\n",
    );
    assert!(check_declared(&r).is_some());
    // with no task started, no feature's line answers the delta
    unstarted(&r);
    assert!(check_declared(&r).unwrap().contains(
        "no task of an active feature is started (`make task-start F=<feature> T=<task>`)"
    ));
    // a mark left by a task ticked at the base answers nothing, though its own line is there
    started(&r, "449-r", "T234");
    assert!(check_declared(&r)
        .unwrap()
        .contains("the started task, 449 T234, was ticked on main already"));
    // a mark on another feature's task its section does not name
    started(&r, "451-t", "T26");
    assert!(check_declared(&r)
        .unwrap()
        .contains("451 T26 (`make task-start`), is named by no line"));
    // the started task's line answers it, whatever its kind
    started(&r, "449-r", "T236");
    swap(
        &r,
        "specs/open/features/449-r/tasks.md",
        "- none: T23 -",
        "- placement-changed: - on x - T236\n- none: T236: the strip's ground, no element re-placed\n- none: T23 -",
    );
    assert!(check_declared(&r)
        .unwrap()
        .starts_with("an `## Occasions` declaration owes a review nobody can run"));
    swap(
        &r,
        "specs/open/features/449-r/tasks.md",
        "- placement-changed: - on x - T236\n",
        "",
    );
    assert_eq!(check_declared(&r), None);
    // and so does a line already on main (a declaration pushed with the spec, before the code)
    commit(&r, "declared");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    swap(&r, "rust/phases/src/waterward.rs", "w - 1.0", "w - 2.0");
    assert_eq!(check_declared(&r), None);
    // and a commit's `Occasion:` line, with no task started
    unstarted(&r);
    assert!(check_declared(&r).is_some());
    commit(
        &r,
        "tweak\n\nOccasion: none: the strip's width, no element re-placed",
    );
    assert_eq!(check_declared(&r), None);
}

// A started task closed at the base as a file of its own, answers nothing either (S1612). Catches a change
// that names a finished task as its own.
// Asserts REVIEW_OWED_ON_OCCASION.undeclared_refused.
#[test]
fn a_task_s_own_file_closed_at_the_base_answers_nothing() {
    let r = repo("s1612-closed");
    let code = "rust/phases/src/waterward.rs";
    put(&r, code, "pub fn strip(w: f64) -> f64 {\n    w\n}\n");
    feature(
        &r,
        "449-r",
        "- [ ] T236 the reed strip\n\n## Occasions\n\n- none: T234 - the sluice's frame\n",
    );
    put(
        &r,
        "specs/open/features/449-r/tasks/closed/F449.T234.md",
        "---\nid: F449.T234\ntitle: the sluice\ntype: Lane\n---\n",
    );
    commit(&r, "base");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    swap(&r, code, "    w\n", "    w - 1.0\n");
    started(&r, "449-r", "T234");
    let refusal = check_declared(&r).unwrap();
    assert!(refusal.contains("the started task, 449 T234, was ticked on main already"));
}

// A started task ticked at the base in the archive's parts (a feature split, with no `tasks-done.md`) answers nothing either.
// Asserts REVIEW_OWED_ON_OCCASION.undeclared_refused.
#[test]
fn a_task_ticked_in_a_split_archive_at_the_base_answers_nothing() {
    let r = repo("t537");
    put(
        &r,
        "rust/phases/src/waterward.rs",
        "pub fn strip(w: f64) -> f64 {\n    w\n}\n",
    );
    feature(
        &r,
        "449-r",
        "- [ ] T236 the reed strip\n\n## Occasions\n\n- none: T234 - the sluice's frame\n",
    );
    put(
        &r,
        "specs/open/features/449-r/tasks-done.md",
        "- [x] T234 the sluice\n",
    );
    karo_records::features::archive::fold(&r.join("specs/open/features/449-r"), true).unwrap();
    commit(&r, "base");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    swap(
        &r,
        "rust/phases/src/waterward.rs",
        "    w\n",
        "    w - 1.0\n",
    );
    started(&r, "449-r", "T234");
    let refusal = check_declared(&r).unwrap();
    assert!(
        refusal.contains("the started task, 449 T234, was ticked on main already"),
        "{refusal}"
    );
}

// A feature that the change moves to another folder brings none of its old declarations with it: its line naming a map that has left the
// pool, refused where it is new, is the base's at the old path. A line added with the move is still read.
// Asserts REVIEW_OWED_ON_OCCASION.occasion_declared.
#[test]
fn a_moved_feature_s_declarations_are_the_base_s() {
    let r = repo("t40-moved");
    let old = "- [ ] T236 the reed strip\n\n## Occasions\n\n- new-form: nowhere - T234: landed\n";
    feature(&r, "449-r", old);
    commit(&r, "base");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    std::fs::create_dir_all(r.join("specs/open/features")).unwrap();
    let new = "specs/open/features/449-r";
    std::fs::rename(r.join("specs/open/features/449-r"), r.join(new)).unwrap();
    gits(&r, "git add -A");
    assert_eq!(check_declared(&r), None);
    let more = format!("{old}- new-form: elsewhere - T236: new\n");
    task_files(&r.join(new), &more);
    let refusal = check_declared(&r).unwrap();
    assert!(refusal.contains("`elsewhere`"), "{refusal}");
    assert!(!refusal.contains("`nowhere`"), "{refusal}");
}

// Catches a feature's declarations read from its `tasks.md` alone, which an open feature no longer has: a section moved to `plan.md` declares
// nothing new, and a line added there answers for its task.
// Asserts REVIEW_OWED_ON_OCCASION.occasion_declared.
// Asserts REVIEW_OWED_ON_OCCASION.undeclared_refused.
#[test]
fn a_declaration_is_read_from_the_plan() {
    let r = repo("s1536-plan");
    let old = "## Occasions\n\n- new-form: nowhere - T234: landed\n";
    feature(&r, "449-r", &format!("- [ ] T236 the reed strip\n\n{old}"));
    put(&r, "rust/phases/src/seat.rs", SEAT);
    commit(&r, "base");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    let at = r.join("specs/open/features/449-r");
    std::fs::remove_file(at.join("tasks.md")).unwrap();
    std::fs::write(at.join("plan.md"), format!("# Plan\n\n{old}\n## Order\n")).unwrap();
    assert_eq!(check_declared(&r), None);
    swap(&r, "rust/phases/src/seat.rs", "7.0", "8.0");
    started(&r, "449-r", "T236");
    let refusal = check_declared(&r).unwrap();
    assert!(refusal.contains("is named by no line"), "{refusal}");
    let own = format!("# Plan\n\n{old}- none: T236 - the gap\n\n## Order\n");
    std::fs::write(at.join("plan.md"), own).unwrap();
    assert_eq!(check_declared(&r), None);
}

// A declaration naming a map that is no pool map or sheet (`well on nowhere`) would be a unit on no map. A map's NAME is checkable with
// no redraw (the pool walk alone), so it is refused with its form, naming the pool's closest maps, and owes no unit; a tweak's commit
// line so formed is a problem line, never refused. An element not drawn on a real map is not refused here: it may be new to the map, its
// drawing stale until the gate redraws it.
// Asserts REVIEW_OWED_ON_OCCASION.line_runnable.
#[test]
fn a_declaration_naming_no_pool_map_is_refused_naming_the_closest() {
    let r = repo("no-map");
    hamlet(&r, "kuwabata", &["marsh"]);
    hamlet(&r, "inashiro", &["paddy"]);
    sheet(&r, "pool", "ochiba", &["gate"]);
    commit(&r, "maps");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    feature(
        &r,
        "900-x",
        "- [ ] T1\n\n## Occasions\n\n- glyph-redrawn: well on kuwabta - T1\n",
    );
    let (_, units, problems) = all_owed(&r);
    assert!(units.is_empty(), "{:?}", slugs(&units));
    let line = "`- glyph-redrawn: well on kuwabta - T1` (specs/open/features/900-x) names `kuwabta`, no pool map or sheet - the closest: kuwabata, ";
    assert!(problems.iter().any(|p| p.starts_with(line)), "{problems:?}");
    let refusal = check_declared(&r).unwrap();
    assert!(refusal.contains(line), "{refusal}");
    feature(
        &r,
        "900-x",
        "- [ ] T1\n\n## Occasions\n\n- new-form: inashro\n- gm-fix: nowhere - the complaint\n- layout-revised: ochba\n\
         - new-program: granary ochba\n- placement-changed: well on nowhere\n",
    );
    assert!(all_owed(&r).1.is_empty());
    let refusal = check_declared(&r).unwrap();
    for part in [
        "`- new-form: inashro` (specs/open/features/900-x) names `inashro`, no pool map or sheet - the closest: inashiro, ",
        "`- gm-fix: nowhere - the complaint` (specs/open/features/900-x) names `nowhere`",
        "`- layout-revised: ochba` (specs/open/features/900-x) names `ochba`, no pool map or sheet - the closest: ochiba, ",
        "`- new-program: granary ochba` (specs/open/features/900-x) names `ochba`",
        "`- placement-changed: well on nowhere` (specs/open/features/900-x) names `nowhere`",
    ] {
        assert!(refusal.contains(part), "{part} in {refusal}");
    }
    // an element a real map's current drawing does not hold is no matter for `--check-declared`, which reads no drawing: it is
    // `--check-drawn`'s, after the gate's redraw (`a_declared_element_its_current_drawing_does_not_hold_is_refused`)
    feature(
        &r,
        "900-x",
        "- [ ] T1\n\n## Occasions\n\n- glyph-redrawn: well on kuwabata - T1\n",
    );
    assert!(all_owed(&r).1.is_empty());
    assert_eq!(check_declared(&r), None);
    assert!(check_drawn(&r).is_some());
    // a tweak's commit line naming no map owes no unit and is a problem line, never refused
    cleared(&r, &["specs", ".tooling"]);
    gits(
        &r,
        "git commit -q --allow-empty -m tweak -m 'Occasion: glyph-redrawn: well on nowhere'",
    );
    let (_, units, problems) = all_owed(&r);
    assert!(units.is_empty(), "{:?}", slugs(&units));
    assert!(problems.iter().any(|p| p.starts_with(
        "`- glyph-redrawn: well on nowhere` (the delta's commit messages) names `nowhere`, no pool map or sheet"
    )), "{problems:?}");
    assert_eq!(check_declared(&r), None);
    // a pool with no map names none
    let empty = repo("no-pool");
    feature(
        &empty,
        "900-x",
        "- [ ] T1\n\n## Occasions\n\n- new-form: m\n",
    );
    assert!(check_declared(&empty)
        .unwrap()
        .contains("names `m`, no pool map or sheet - the pool has none;"));
}

// A line that only MENTIONS the started task (`found by T236`, inside another task's line) does not answer the delta. A line answers only
// when the task is its own: a `none:` line's first word, a declaration's tag - the first word after its subject's ` - ` (`- T236: <why>`,
// the form the refusal prints) - or its trailing parenthetical (`(... T236 ...)`, read across a wrapped line).
// Asserts REVIEW_OWED_ON_OCCASION.undeclared_refused.
#[test]
fn a_line_answers_only_for_its_own_task() {
    let r = repo("own-task");
    hamlet(&r, "kuwabata", &["marsh", "sluice gate"]);
    hamlet(&r, "inashiro", &["paddy"]);
    put(&r, "rust/phases/src/seat.rs", SEAT);
    feature(
        &r,
        "449-r",
        "- [ ] T236 the strip\n- [ ] T239 the seat\n- [ ] T234 the sluice\n- [ ] T16 the field\n",
    );
    commit(&r, "base");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    swap(&r, "rust/phases/src/seat.rs", "7.0", "8.0");
    let with = |lines: &str| {
        feature(
            &r,
            "449-r",
            &format!("- [ ] T236 the strip\n- [ ] T239 the seat\n- [ ] T234 the sluice\n- [ ] T16 the field\n\n## Occasions\n\n{lines}"),
        );
        check_declared(&r)
    };
    started(&r, "449-r", "T236");
    // a feature with no section names it nowhere
    assert!(check_declared(&r).unwrap().contains("is named by no line"));
    // a mention answers nothing
    for line in [
        "- none: T239 - the seat's ring, found by T236\n",
        "- placement-changed: marsh on kuwabata - the strip T236 laid, re-placed\n",
        "- none: the strip (T236) re-laid by hand - a reason\n",
    ] {
        assert!(with(line).is_some(), "{line}");
    }
    // the task's own forms answer: a tag, a `none:` line's first word, a trailing parenthetical, one wrapped onto the next line
    for (task, line) in [
        ("T234", "- glyph-redrawn: sluice gate on kuwabata - T234: the polder's sluice redrawn; set aside at rust-only (444 FR-023)\n"),
        ("T236", "- placement-changed: marsh on kuwabata - T236: the waterside reed strip laid from the dike's outer face\n"),
        ("T239", "- none: T239 - the seat on a polder handed a ring off the dike's outer face\n"),
        ("T16", "- placement-changed: paddy on inashiro - T16 rebuilt the comb field's placement in Rust (the fan,\n  the brook and its weir)\n"),
        ("T236", "- none: the strip's ground, no element re-placed (449 T236)\n"),
        ("T236", "- placement-changed: marsh on kuwabata - the reed strip re-laid\n  from the dike's face (T236)\n"),
    ] {
        started(&r, "449-r", task);
        assert_eq!(with(line), None, "{line}");
    }
}

// A declared line naming an element its map's drawing does not hold (`sluice gat on kuwabata`) would be a unit on no map, which nobody
// can run. Where the map's drawing is current - after the review gate's redraw, when it asks what is owed - the legend is known, so
// `--check-drawn` refuses the line with its form, naming the map's closest drawn kinds, and it owes no unit; an element with no map named
// is refused once every live map's legend is known. Where the drawing is not current the line is not refused (the element may be new to
// it); a tweak's commit line so formed is a problem line, never refused.
// Asserts REVIEW_OWED_ON_OCCASION.line_runnable.
#[test]
fn a_declared_element_its_current_drawing_does_not_hold_is_refused() {
    let r = repo("undrawn-element");
    hamlet(&r, "kuwabata", &["marsh", "sluice gate"]);
    sheet(&r, "pool", "ochiba", &["gate"]);
    commit(&r, "maps");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    let drawn_check = |r: &Path| check_drawn(r);
    assert_eq!(drawn_check(&r), None);
    feature(
        &r,
        "900-x",
        "- [ ] T1\n\n## Occasions\n\n- glyph-redrawn: sluice gat on kuwabata - T1: the frame\n- placement-changed: gat - T1\n\
         - glyph-redrawn: marsh on kuwabata - T1\n- glyph-redrawn: qq on kuwabata - T1\n",
    );
    let (_, units, problems) = all_owed(&r);
    assert_eq!(slugs(&units), ["glyph-check--marsh--kuwabata"]);
    assert_eq!(cli_in(&r, &["--check-drawn"]).code, 1);
    let refusal = drawn_check(&r).unwrap();
    // kinds alike in their distance from the name are named in order
    assert!(refusal.contains("names `qq`, which kuwabata's drawing does not hold - its closest drawn kinds: marsh, sluice gate;"));
    for part in [
        "`- glyph-redrawn: sluice gat on kuwabata - T1: the frame` (specs/open/features/900-x) names `sluice gat`, which kuwabata's drawing does not \
         hold - its closest drawn kinds: sluice gate, ",
        "`- placement-changed: gat - T1` (specs/open/features/900-x) names `gat`, which no pool map or sheet draws - the closest drawn kinds: gate, ",
    ] {
        assert!(refusal.contains(part), "{part} in {refusal}");
        assert!(problems.iter().any(|p| part.starts_with(p.as_str()) || p.starts_with(part)), "{part} in {problems:?}");
    }
    // where the drawing is not current the line is a unit on no map and a problem line, refused nothing
    put(
        &r,
        "pool/hamlets/kuwabata/kuwabata.spec.json",
        "{\"seed\": 2}",
    );
    let (_, units, _) = all_owed(&r);
    assert!(
        slugs(&units).contains(&"glyph-check--sluice-gat".to_owned()),
        "{:?}",
        slugs(&units)
    );
    assert_eq!(drawn_check(&r), None);
    // a tweak's commit line is a problem line, never refused
    gits(&r, "git checkout -q -- pool");
    cleared(&r, &["specs", ".tooling"]);
    gits(&r, "git commit -q --allow-empty -m tweak -m 'Occasion: glyph-redrawn: sluice gat on kuwabata - the frame'");
    let (_, units, problems) = all_owed(&r);
    assert!(units.is_empty(), "{:?}", slugs(&units));
    assert!(
        problems
            .iter()
            .any(|p| p.contains("names `sluice gat`, which kuwabata's drawing does not hold")),
        "{problems:?}"
    );
    assert_eq!(drawn_check(&r), None);
}

// A commit `Occasion:` line naming an element its map's current drawing does not hold (`placement-changed: sluice gat on kuwabata`)
// passes `--check-declared`, which reads no drawing, and owes no unit, so the delta's placement code would ship unreviewed. At
// `--check-drawn`, where the drawing is current, such a line answers nothing: the undeclared placement code is refused there (the line
// itself is still never refused). Where the map is not current, the line still answers.
// Asserts REVIEW_OWED_ON_OCCASION.line_runnable.
#[test]
fn a_commit_line_naming_an_undrawn_element_answers_nothing_once_drawn() {
    let r = repo("tweak-undrawn");
    hamlet(&r, "kuwabata", &["marsh", "sluice gate"]);
    put(&r, "rust/phases/src/seat.rs", SEAT);
    commit(&r, "stage");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    swap(&r, "rust/phases/src/seat.rs", "7.0", "8.0");
    commit(
        &r,
        "the gap\n\nOccasion: placement-changed: sluice gat on kuwabata - the gap",
    );
    assert_eq!(check_declared(&r), None);
    assert!(all_owed(&r).1.is_empty());
    let refusal = check_drawn(&r).unwrap();
    assert!(
        refusal.starts_with("drawing or placement code moved (rust/phases/src/seat.rs) and no declaration answers this delta: the \
             delta's `Occasion:` commit lines name only elements their maps' current drawings do not hold"),
        "{refusal}"
    );
    // its drawing not current, the line still answers
    put(
        &r,
        "pool/hamlets/kuwabata/kuwabata.spec.json",
        "{\"seed\": 2}",
    );
    assert_eq!(check_drawn(&r), None);
    gits(&r, "git checkout -q -- pool");
    // a line of another kind answers it, as does one naming what the drawing holds
    gits(&r, "git commit -q --allow-empty -m tweak -m 'Occasion: none: the gap, nothing drawn re-placed'");
    assert_eq!(check_drawn(&r), None);
    gits(&r, "git reset -q --soft HEAD~1");
    assert!(check_drawn(&r).is_some());
    gits(&r, "git commit -q --allow-empty -m tweak -m 'Occasion: placement-changed: sluice gate on kuwabata - the gap'");
    assert_eq!(check_drawn(&r), None);
}

// A drawing made by an engine older than the one the tree builds now is not current, so a delta that adds an element and declares it is
// never refused for the old drawing's legend. The stand-in engine changed, its id moves, the drawing is not current, and the declared new
// element is a unit and a problem line until the redraw by the delta's own engine.
// Asserts REVIEW_OWED_ON_OCCASION.line_runnable.
#[test]
fn a_drawing_by_an_older_engine_refuses_no_declared_new_element() {
    let r = repo("older-engine");
    hamlet(&r, "kuwabata", &["marsh"]);
    commit(&r, "map");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    feature(
        &r,
        "900-x",
        "- [ ] T1\n\n## Occasions\n\n- glyph-redrawn: sluice frame on kuwabata - T1: new\n",
    );
    assert!(check_drawn(&r).is_some());
    put(
        &r,
        ".git/engine.bin",
        "the engine rebuilt from the delta's sources",
    );
    assert_eq!(check_drawn(&r), None);
    assert_eq!(owed_slugs(&r), ["glyph-check--sluice-frame"]);
    // redrawn by it, the drawing holds the new element, and it owes its glyph-check on the map
    drawn(&r, "kuwabata", &["marsh", "sluice frame"]);
    assert_eq!(check_drawn(&r), None);
    assert_eq!(owed_slugs(&r), ["glyph-check--sluice-frame--kuwabata"]);
}

// A commit glyph line naming NO map (`Occasion: placement-changed: sluice gat - the gap`) is decided at `--check-drawn` as a line of
// `tasks.md` is: it answers nothing once every live legend is known and none holds the element, it answers when some legend holds it, and
// while any live legend is unknown it still answers.
// Asserts REVIEW_OWED_ON_OCCASION.line_runnable.
#[test]
fn a_commit_line_naming_no_map_is_decided_by_every_legend() {
    let r = repo("tweak-no-map");
    hamlet(&r, "kuwabata", &["marsh", "sluice gate"]);
    put(&r, "rust/phases/src/seat.rs", SEAT);
    commit(&r, "stage");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    swap(&r, "rust/phases/src/seat.rs", "7.0", "8.0");
    commit(
        &r,
        "the gap\n\nOccasion: placement-changed: sluice gat - the gap",
    );
    assert_eq!(check_declared(&r), None);
    assert!(check_drawn(&r)
        .unwrap()
        .starts_with("drawing or placement code moved (rust/phases/src/seat.rs) and no declaration answers this delta"));
    // a live legend unknown: the line still answers
    put(
        &r,
        "pool/hamlets/kuwabata/kuwabata.spec.json",
        "{\"seed\": 2}",
    );
    assert_eq!(check_drawn(&r), None);
    gits(&r, "git checkout -q -- pool");
    // some legend holds the element: it answers
    gits(&r, "git commit -q --allow-empty -m tweak -m 'Occasion: placement-changed: sluice gate - the gap'");
    assert_eq!(check_drawn(&r), None);
}

// `make verify` judges the occasions in the review tree, whose `.tooling/feature.json` is gitignored and so absent, and where no task was
// started, so no mark names the bundle's. So verify carries its bundle in, `L7R_VERIFY_STARTED="<feature> <tasks>"`, read in place of the
// mark: its feature (a number, a directory or `specs/open/features/<dir>`) is active as the pointer's is, and its first task - the one `make
// task-start` marks - is the started one. A feature naming no directory leaves the mark's rule.
// Asserts REVIEW_OWED_ON_OCCASION.undeclared_refused.
#[test]
fn verify_judges_its_own_bundle_not_the_clones_shared_mark() {
    let r = repo("verify-started");
    hamlet(&r, "kuwabata", &["marsh", "sluice gate"]);
    put(&r, "rust/phases/src/seat.rs", SEAT);
    feature(&r, "449-r", "- [ ] T236 the strip\n- [ ] T239 the seat\n");
    std::fs::remove_file(r.join(".tooling/feature.json")).unwrap();
    commit(&r, "base");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    swap(&r, "rust/phases/src/seat.rs", "7.0", "8.0");
    task_files(&r.join("specs/open/features/449-r"), "- [ ] T236 the strip\n- [ ] T239 the seat\n\n## Occasions\n\n- none: T236 - the strip's gap\n");
    gits(&r, "git add specs/open/features/449-r");
    let verify = |bundle: &str| {
        let env = Rooted::with(&*r, &[("L7R_VERIFY_STARTED", bundle)]);
        let args = [
            "--root".to_owned(),
            r.display().to_string(),
            "--check-declared".to_owned(),
        ];
        let said = crate::reviews::owed::cli_in(&args, &env);
        (said.code, said.stdout)
    };
    let none = "no task of an active feature is started";
    // the mark names another feature's task, or there is none: refused without the bundle, answered with it
    started(&r, "451-t", "T90");
    assert!(verify("").1.contains(none));
    for bundle in [
        "449 T236",
        "449-r T236,T239",
        "specs/open/features/449-r/ T236 T239",
    ] {
        assert_eq!(verify(bundle), (0, String::new()), "{bundle}");
    }
    unstarted(&r);
    assert!(verify("").1.contains(none));
    assert_eq!(verify("449 T236"), (0, String::new()));
    // another active feature's tasks, the mark's or not, are passed over for the bundle's
    task_files(
        &r.join("specs/open/features/300-o"),
        "- [ ] T1 another builder's\n",
    );
    gits(&r, "git add specs/open/features/300-o");
    started(&r, "300-o", "T1");
    assert!(verify("").1.contains("the started task, 300 T1"));
    assert_eq!(verify("449 T236"), (0, String::new()));
    gits(&r, "git rm -q -r --cached specs/open/features/300-o");
    cleared(&r, &["specs/open/features/300-o"]);
    // the bundle's first task is the started one, as the mark's is: a line naming only another of its tasks answers nothing
    let (code, said) = verify("449 T239,T236");
    assert_eq!(code, 1);
    assert!(
        said.contains("the started task, 449 T239 (`make task-start`), is named by no line"),
        "{said}"
    );
    // a feature naming no directory, or no task, leaves the mark's rule
    started(&r, "449-r", "T236");
    assert_eq!(verify("999 T1"), (0, String::new()));
    assert_eq!(verify("449"), (0, String::new()));
    started(&r, "451-t", "T90");
    assert!(verify("999 T1").1.contains(none));
    // a task ticked at the base is refused as the mark's is
    task_files(
        &r.join("specs/open/features/449-r"),
        "- [x] T236 the strip\n- [ ] T239 the seat\n",
    );
    commit(&r, "ticked");
    gits(&r, "git update-ref refs/remotes/origin/main HEAD");
    swap(&r, "rust/phases/src/seat.rs", "8.0", "9.0");
    assert!(verify("449 T236")
        .1
        .contains("the started task, 449 T236, was ticked on main already"));
}
