// Modal bundles and the prepass on the testkit's record: each check's parts, the order, the triage, the batch.

use std::path::Path;

use serde_json::json;

use super::*;
use crate::record::bundle::tests::{args, held as scratch, state};
use crate::record::testkit::{edit_everything, WELL};
use karo_gate_core::ci::fixtures::put;

fn ask<'a>(for_: &'a str, out: &'a str, reason: &'a str, order_ok: &'a str) -> Ask<'a> {
    Ask {
        for_,
        out,
        reason,
        order_ok,
    }
}

fn run_on(root: &Path) -> Run {
    Run::new(root)
}

// A root read with the test's own environment, never a session's exported `RECORD_CHECKS_DIR` or `CHECK_ORDER_OK`.
fn own(root: &Path) -> karo_text::env::Rooted {
    karo_text::env::Rooted::with(root, &[])
}

// [`super::bundle`] on [`own`].
fn bundle(run: &mut Run, root: &Path, kind: &str, ask: &Ask<'_>) -> Result<i32, Fail> {
    super::bundle(run, &own(root), kind, ask)
}

// [`super::bundles`] on [`own`].
fn bundles(run: &mut Run, root: &Path, kinds: &[&str], ask: &Ask<'_>) -> Result<i32, Fail> {
    super::bundles(run, &own(root), kinds, ask)
}

// [`super::cli`] on [`own`].
fn cli(args: &[String]) -> Reply {
    cli_in(args, &own(Path::new(".")))
}

#[test]
fn the_text_helpers() {
    assert_eq!(visible("<!-- c --><p>a &amp; <b>b</b></p>\n x"), "a & b x");
    assert_eq!(heading("<h2 id=\"x\">The <i>head</i></h2>"), "The head");
    assert_eq!(heading("none"), "");
    assert_eq!(
        subjects("<!-- tags: setting=x; subject=a, b ,; level=y -->"),
        vec!["a", "b"]
    );
    assert!(subjects("<!-- tags: setting=x -->").is_empty() && subjects("").is_empty());
    assert_eq!(
        conditions_shown("- [winter_crop=wheat|barley][role=x] grows\n[a=b]"),
        "- (only where winter_crop is wheat or barley and role is x) grows\n(only where a is b) "
    );
    assert_eq!(around("0123456789", 4, 5, 2), "23456");
    assert_eq!(band("particular"), (80, 400));
    assert_eq!(guide("particular"), PARTICULAR);
}

#[test]
fn the_prepass() {
    let root = scratch("modal-prepass");
    let r = root.to_string_lossy().into_owned();
    let p = cli(&args(&["hamlet/well", "--prepass", "--root", &r]));
    assert!(p.stdout.starts_with("prepass - ") && p.stdout.contains("<- OUTSIDE THE BAND"));
    assert_eq!(cli(&args(&["Nope", "--prepass", "--root", &r])).code, 2);
    assert_eq!(cli(&args(&[])).code, 2);
    // the process's wrapper, on a line that reads nothing
    assert_eq!(super::cli(&args(&[])).code, 2);
    assert_eq!(cli(&args(&["x", "--for", "bogus"])).code, 2);
    assert_eq!(cli(&args(&["x", "--bogus"])).code, 2);
    put(&root, WELL, &format!("Name: Well\nForm: particular\nAbout: {} this project. The record says so.\nGuesses: - One. Two. Three. Four.\nEntry: research/questions/0777-none.html\n", "word ".repeat(90)));
    let p = cli(&args(&["hamlet/well", "--prepass", "--root", &r]));
    assert!(
        p.stdout
            .contains("barred phrase in About (M11/M16): 'this project'")
            && p.stdout.contains("a guess past two sentences")
            && p.stdout
                .contains("Entry names no file: research/questions/0777-none.html")
    );
    put(
        &root,
        WELL,
        &format!("Name: Well\nAbout: {}\n", "word ".repeat(130)),
    );
    let p = cli(&args(&["hamlet/well", "--prepass", "--root", &r]));
    assert!(p.stdout.contains("- Entry names no question file"));
    // a modal file that cannot be read
    std::fs::write(
        root.join("map-data/interactive/assets/modals/hamlet/privy.md"),
        [0xff],
    )
    .unwrap();
    assert_eq!(
        cli(&args(&["hamlet/well", "--prepass", "--root", &r])).code,
        1
    );
    assert_eq!(cli(&args(&["hamlet/well", "--root", &r])).code, 1);
}

// The scratch record the modal bundles below are built on: the glossary's variants and three questions, two of them on water.
fn wells(tag: &str) -> karo_os::tempdir::TempDir {
    let root = scratch(tag);
    put(
        &root,
        "research/assets/glossary-variants.txt",
        "wells\twell\nother\tthing\n",
    );
    put(&root, "research/questions/0096-wells.html", "<h2 id=\"w\">Wells <b>below</b></h2>\n<!-- tags: subject=water -->\n<p>Every well and the wells.</p>\n");
    put(
        &root,
        "research/questions/0094-trade.html",
        "<h2 id=\"t\">Trade</h2>\n<!-- tags: subject=water -->\n<p>x</p>\n",
    );
    put(
        &root,
        "research/questions/0097-dry.html",
        "<h2>Dry</h2>\n<p>nothing</p>\n",
    );
    root
}

// A split's pointer on an Entry page puts the page it names in the research bundle, read as an Entry page.
#[test]
fn a_research_bundle_follows_a_splits_pointer() {
    let root = wells("modal-bundle-split");
    put(&root, "research/questions/0094-trade.html", "<h2 id=\"t\">Trade</h2>\n<p>Now at <a class=\"moved\" href=\"0097-dry.html\">Dry</a>.</p>\n");
    let o = root.join("out").to_string_lossy().into_owned();
    let mut run = run_on(&root);
    let to = format!("{o}/r");
    let asked = ask("modal-research", &to, "a backfill asked", "");
    assert_eq!(bundle(&mut run, &root, "hamlet/well", &asked).unwrap(), 0);
    assert!(root.join("out/r/entry/0097-dry.html").is_file());
    let text = std::fs::read_to_string(root.join("out/r/MANIFEST.md")).unwrap();
    assert!(text.contains("a page a split moved part of an Entry page to"));
}

// Each file of `made` was built for the check, so its row's origin is the command that built it, never a file that is not there, and the
// MANIFEST says which file a finding on it names.
fn made_rows_name_the_command(manifest: &str, made: &[&str]) {
    for name in made {
        assert!(manifest.contains(&format!("| `{name}` | `make modal-bundle` |")));
    }
    assert!(manifest.contains("a finding on it names the modal's own file, `map-data/interactive/assets/modals/hamlet/well.md`"));
}

// The modal-research bundle of a hamlet pop-up. The bundles of this file are spread over many tests, each on a scratch record of its own,
// because a test may take a tenth of a second at most and a few bundles together take longer.
#[test]
fn each_checks_bundle() {
    let root = wells("modal-bundle");
    let o = root.join("out").to_string_lossy().into_owned();
    let mut run = run_on(&root);
    assert_eq!(
        bundle(
            &mut run,
            &root,
            "hamlet/well",
            &ask("modal-research", &format!("{o}/r"), "a backfill asked", "")
        )
        .unwrap(),
        0
    );
    let cands = std::fs::read_to_string(root.join("out/r/candidates.md")).unwrap();
    assert!(cands.contains("1. `research/questions/0096-wells.html` - Wells below  [tags water; term hits 3; score 14]"));
    assert!(
        root.join("out/r/cand/0096-wells.html").is_file()
            && root.join("out/r/record/0097-dry.html").is_file()
            && root.join("out/r/entry/0094-trade.html").is_file()
    );
    let text = std::fs::read_to_string(root.join("out/r/MANIFEST.md")).unwrap();
    assert!(
        text.contains("Beside it, NOT inlined")
            && text.contains("owed-checks: modal-research\nunit: modal-accuracy:hamlet/well ")
            && text.contains("page: research/questions/0094-trade.html ")
    );
    made_rows_name_the_command(&text, &["candidates.md", "prepass.txt"]);
    let rules = std::fs::read_to_string(root.join("out/r/guidelines.txt")).unwrap();
    assert!(rules.starts_with("This modal is of the standard form") && !rules.contains("P-rules"));
}

#[test]
fn a_sheets_pop_up_has_its_research_bundle() {
    let root = wells("modal-bundle-sheet");
    let o = root.join("out").to_string_lossy().into_owned();
    let mut run = run_on(&root);
    assert_eq!(
        bundle(
            &mut run,
            &root,
            "sheet/well",
            &ask("modal-research", &format!("{o}/s"), "a backfill asked", "")
        )
        .unwrap(),
        0
    );
}

// The pop-up's research rounds, one with a reply fixing its wording, and a form round: the state the form bundles below are built on.
fn held_rounds(root: &Path) {
    let reply = root.join("held.md");
    put(root, "held.md", "EDIT map-data/interactive/assets/modals/hamlet/well.md\n<<<\nold\n===\nA well in the yard.\n>>>\nEDIT x\n<<<\nold\n===\n  \n>>>\n");
    state(
        root,
        &json!({"dispatches": {"a": {"check": "modal-research", "subjects": ["modal:hamlet/well"], "t": 1, "reply": reply.to_string_lossy()}, "b": {"check": "modal-research", "subjects": ["modal:hamlet/well"], "t": 2, "aid": "none-such"}, "c": {"check": "modal-form", "subjects": ["modal:hamlet/well"], "t": 3}}}),
    );
}

// A modal-form bundle keeps the wording the research rounds fixed.
#[test]
fn a_form_bundle_keeps_the_research_rounds_wording() {
    let root = wells("modal-bundle-form");
    let o = root.join("out").to_string_lossy().into_owned();
    held_rounds(&root);
    let mut run = run_on(&root);
    assert_eq!(
        bundle(
            &mut run,
            &root,
            "hamlet/well",
            &ask("modal-form", &format!("{o}/f"), "", "")
        )
        .unwrap(),
        0
    );
    assert_eq!(
        std::fs::read_to_string(root.join("out/f/research-held.md")).unwrap(),
        "# Wording the research rounds fixed - keep it\n\n- 'A well in the yard.'\n"
    );
    // a later round whose last round kept no snapshot says, under its title, that it judges the whole unit
    let top = std::fs::read_to_string(root.join("out/f/MANIFEST.md")).unwrap();
    let second = top.lines().nth(2).unwrap_or("");
    let scoped = second.starts_with("**Scope: the whole unit (451 T249).**")
        && second.contains("modal-form on modal:hamlet/well");
    assert!(scoped, "{top}");
    made_rows_name_the_command(&top, &["research-held.md", "prepass.txt"]);
    assert!(research_held(&root, "sheet/well", "x").is_empty());
}

// A pop-up that is not there, or an out directory that is not a bundle, is refused.
#[test]
fn a_missing_pop_up_or_a_busy_out_directory_is_refused() {
    let root = wells("modal-bundle-refused");
    let o = root.join("out").to_string_lossy().into_owned();
    let mut run = run_on(&root);
    assert_eq!(
        bundle(&mut run, &root, "Nope", &ask("modal-form", &o, "", "")).unwrap(),
        2
    );
    put(&root, "busy/x", "x");
    let busy = root.join("busy").to_string_lossy().into_owned();
    assert_eq!(
        bundle(
            &mut run_on(&root),
            &root,
            "hamlet/well",
            &ask("modal-form", &busy, "", "")
        )
        .unwrap(),
        2
    );
}

// Several pop-ups in one bundle for one agent.
#[test]
fn several_pop_ups_bundled_for_one_agent() {
    let root = wells("modal-bundle-several");
    let o = root.join("out").to_string_lossy().into_owned();
    // earlier rounds, so that the batch's own MANIFEST names its pop-ups' earlier rounds
    held_rounds(&root);
    let mut run = run_on(&root);
    assert_eq!(
        bundles(
            &mut run,
            &root,
            &["hamlet/well", "sheet/well"],
            &ask("modal-form", &format!("{o}/b"), "", "")
        )
        .unwrap(),
        0
    );
    let top = std::fs::read_to_string(root.join("out/b/MANIFEST.md")).unwrap();
    assert!(
        top.starts_with("# 2 pop-ups for modal-form, one agent")
            && top.contains("unit: modal-form:sheet/well ")
            && top.contains("Earlier rounds: `01-hamlet-well`")
    );
}

// A batch naming a pop-up that is not there is refused.
#[test]
fn a_batch_naming_a_pop_up_that_is_not_there_is_refused() {
    let root = wells("modal-bundle-several-nope");
    let o = root.join("out").to_string_lossy().into_owned();
    // an earlier batch where this one goes, which it replaces whole
    put(&root, "out/b/MANIFEST.md", "an earlier batch\n");
    assert_eq!(
        bundles(
            &mut run_on(&root),
            &root,
            &["hamlet/well", "Nope"],
            &ask("modal-form", &format!("{o}/b"), "", "")
        )
        .unwrap(),
        2
    );
    assert!(!root.join("out/b/MANIFEST.md").exists());
    // what a batch stopped part way leaves is no stranger's: the next takes its place
    let again = bundles(
        &mut run_on(&root),
        &root,
        &["hamlet/well", "sheet/well"],
        &ask("modal-form", &format!("{o}/b"), "", ""),
    );
    assert_eq!(again.unwrap(), 0);
}

// A batch whose OUT names a directory that is no bundle is refused, and the directory keeps its files; a directory of whole bundles, as
// the default root is, is no bundle either.
#[test]
fn a_batch_never_empties_a_directory_that_is_no_bundle() {
    let root = wells("modal-bundle-several-busy");
    put(&root, "busy/x", "x");
    put(&root, "root/q-0094/MANIFEST.md", "x");
    for (dir, file) in [("busy", "x"), ("root", "q-0094/MANIFEST.md")] {
        let out = root.join(dir).to_string_lossy().into_owned();
        let mut run = run_on(&root);
        let code = bundles(
            &mut run,
            &root,
            &["hamlet/well", "sheet/well"],
            &ask("modal-form", &out, "", ""),
        );
        assert_eq!(code.unwrap(), 2);
        assert!(run.err.contains("exists and is not a bundle"));
        assert!(root.join(dir).join(file).is_file());
    }
}

#[test]
fn the_command_line_bundles_the_pop_ups_it_is_given() {
    let root = wells("modal-bundle-cli");
    let o = root.join("out").to_string_lossy().into_owned();
    held_rounds(&root);
    let r = root.to_string_lossy().into_owned();
    let both = cli(&args(&[
        "hamlet/well sheet/well",
        "--root",
        &r,
        "--out",
        &format!("{o}/c"),
    ]));
    assert_eq!(both.code, 0);
}

#[test]
fn a_question_that_will_not_read_fails_the_bundle() {
    let root = wells("modal-bundle-unread");
    let o = root.join("out").to_string_lossy().into_owned();
    std::fs::write(root.join("research/questions/0097-dry.html"), [0xff]).unwrap();
    assert!(bundle(
        &mut run_on(&root),
        &root,
        "hamlet/well",
        &ask("modal-research", &format!("{o}/r"), "", "")
    )
    .is_err());
}

#[test]
fn the_order_and_the_triage_hold_a_bundle() {
    let root = scratch("modal-order");
    let o = root.join("out").to_string_lossy().into_owned();
    put(&root, WELL, "Name: Well\nAbout: A well in the yard, changed.\n\nIt is deep.\nEntry: research/questions/0094-trade.html\nDepiction: Drawn round.\nDrawing: research/questions/0094-trade.drawing.html\n");
    let mut run = run_on(&root);
    assert_eq!(
        bundle(
            &mut run,
            &root,
            "hamlet/well",
            &ask("modal-research", &o, "", "")
        )
        .unwrap(),
        3
    );
    assert!(
        run.err
            .contains("modal-form:hamlet/well is owed and unanswered")
            && run.err.contains("CHECK_ORDER_OK=\"<why>\"")
    );
    for short in ["x", "a b"] {
        let asked = ask("modal-research", &o, "", short);
        let code = bundle(&mut run_on(&root), &root, "hamlet/well", &asked).unwrap();
        assert_eq!(code, 3, "{short}");
    }
    let mut run = run_on(&root);
    assert_eq!(
        bundle(
            &mut run,
            &root,
            "hamlet/well",
            &ask("modal-research", &o, "", " an audit asked ")
        )
        .unwrap(),
        0
    );
    assert!(run
        .out
        .starts_with("modal-bundle: bundled out of order, because: an audit asked\n"));
    assert!(std::fs::read_to_string(root.join("out/MANIFEST.md"))
        .unwrap()
        .contains("check-order-escape: an audit asked\n"));
}

// The triage holds a bundle without a reason.
// Asserts MODAL_ENTRY_DRIFT_CHECKED.moved_page_triaged.
#[test]
fn the_triage_holds_a_bundle_without_a_reason() {
    let fresh = scratch("modal-triage-held");
    edit_everything(&fresh);
    let o = fresh.join("out").to_string_lossy().into_owned();
    let mut run = run_on(&fresh);
    let code = bundle(
        &mut run,
        &fresh,
        "hamlet/well",
        &ask("modal-depiction", &o, "a b", "an audit asked"),
    )
    .unwrap();
    assert_eq!(code, 3);
    assert!(run.err.contains(
        "A check the GM asked for, or a backfill: REASON=\"<why, two words and eight characters>\""
    ));
    let mut run = run_on(&fresh);
    assert_eq!(
        bundle(
            &mut run,
            &fresh,
            "hamlet/well",
            &ask("modal-depiction", &o, "a backfill asked", "an audit asked")
        )
        .unwrap(),
        0
    );
    assert!(run
        .out
        .starts_with("modal-bundle: bundled without its triage, because: a backfill asked\n"));
}

#[test]
fn the_rare_paths_of_a_modal_bundle() {
    let root = scratch("modal-rare");
    std::fs::remove_file(root.join("research/assets/glossary-variants.txt")).unwrap();
    put(&root, WELL, "Name: Well\nAbout: A well.\nEntry: research/questions/0777-gone.html research/questions/0094-trade.html\nDrawing: research/questions/0778-gone.drawing.html\n");
    put(
        &root,
        "research/questions/0096-a.html",
        "<h2>A</h2>\n<p>a well</p>\n",
    );
    put(
        &root,
        "research/questions/0097-b.html",
        "<h2>B</h2>\n<p>one well</p>\n",
    );
    let o = root.join("out").to_string_lossy().into_owned();
    let mut run = run_on(&root);
    assert_eq!(
        bundle(
            &mut run,
            &root,
            "hamlet/well",
            &ask("modal-research", &o, "a backfill asked", "an audit asked")
        )
        .unwrap(),
        0
    );
    let modal = std::fs::read_to_string(root.join("out/modal.md")).unwrap();
    assert!(modal.contains("- (MISSING FILE)  - `research/questions/0777-gone.html`"));
    let cands = std::fs::read_to_string(root.join("out/candidates.md")).unwrap();
    assert!(
        cands.contains("1. `research/questions/0096-a.html` - A  [tags -; term hits 1; score 3]")
    );
    put(
        &root,
        "research/assets/glossary-variants.txt",
        "pail\twell\nother\tthing\n",
    );
    let m = modals::find(&modals::modals_now(&root, true).unwrap(), "hamlet/well")
        .cloned()
        .unwrap();
    assert_eq!(terms_of(&root, &m).unwrap(), vec!["pail", "well"]);
}

// The scratch record of the rare paths below: two questions that name the kind, and a well of the particular form.
fn rare(tag: &str) -> karo_os::tempdir::TempDir {
    let root = scratch(tag);
    put(
        &root,
        "research/questions/0096-a.html",
        "<h2>A</h2>\n<p>a well</p>\n",
    );
    put(
        &root,
        "research/questions/0097-b.html",
        "<h2>B</h2>\n<p>one well</p>\n",
    );
    put(
        &root,
        "research/assets/glossary-variants.txt",
        "pail\twell\nother\tthing\n",
    );
    put(
        &root,
        WELL,
        "Name: Well\nForm: particular\nAbout: A well.\n",
    );
    put(
        &root,
        "map-data/interactive/modals-particular.md",
        "**P1. What is particular.**\n",
    );
    root
}

// A particular pop-up's research bundle, and the wording a research round fixed read from the round's transcript.
#[test]
fn a_particular_pop_up_and_the_wording_held_from_a_transcript() {
    let root = rare("modal-rare-particular");
    let o = root.join("out").to_string_lossy().into_owned();
    // an earlier bundle where this one goes, which it replaces
    put(&root, "out/MANIFEST.md", "an earlier bundle\n");
    put(&root, "out/stale.md", "x");
    assert_eq!(
        bundle(
            &mut run_on(&root),
            &root,
            "hamlet/well",
            &ask("modal-research", &o, "a backfill asked", "an audit asked")
        )
        .unwrap(),
        0
    );
    assert!(std::fs::read_to_string(root.join("out/candidates.md"))
        .unwrap()
        .contains(" - 0, best first"));
    assert!(!root.join("out/stale.md").exists());
    // its rules come with it, since no agent file carries them
    let rules = std::fs::read_to_string(root.join("out/guidelines.txt")).unwrap();
    assert!(
        rules.starts_with("This modal is of the particular form")
            && rules.contains("**P1. What is particular.**")
    );
    let plain = crate::checks::scratch("modal-held-plain");
    assert!(research_held(&plain, "hamlet/well", "x").is_empty());
    put(&root, "home/x/y/subagents/agent-a1.jsonl", "{\"message\": {\"content\": [{\"type\": \"text\", \"text\": \"EDIT x\\n<<<\\no\\n===\\nA well.\\n>>>\"}]}}\n");
    state(
        &root,
        &json!({"dispatches": {"a": {"check": "modal-research", "subjects": ["modal:hamlet/well"], "t": 1, "aid": "a1"}}}),
    );
    assert_eq!(
        research_held_in(
            &root,
            "hamlet/well",
            "A well.",
            &Transcripts::new(&root.join("home"))
        ),
        vec!["A well."]
    );
    // a kept reply that holds the request sent to the agent, as a workflow's can, does not hide the agent's own words
    let kept = root.join("request.md").to_string_lossy().into_owned();
    put(&root, "request.md", "Judge the pop-up in this bundle.\n");
    state(
        &root,
        &json!({"dispatches": {"a": {"check": "modal-research", "subjects": ["modal:hamlet/well"], "t": 1, "aid": "a1", "reply": kept}}}),
    );
    let at = Transcripts::new(&root.join("home"));
    assert_eq!(
        research_held_in(&root, "hamlet/well", "A well.", &at),
        vec!["A well."]
    );
}

// A bundle with no out directory is named for its pop-up and its check.
#[test]
fn a_bundle_with_no_out_directory_is_named_for_its_pop_ups() {
    let root = rare("modal-rare-names");
    let mut d = run_on(&root);
    assert_eq!(
        bundle(
            &mut d,
            &root,
            "hamlet/well",
            &ask("modal-form", "", "a backfill asked", "")
        )
        .unwrap(),
        0
    );
    assert!(d.out.contains("modal-hamlet-well-modal-form"));
}

#[test]
fn a_batch_with_no_out_directory_is_named_for_its_check() {
    let root = rare("modal-rare-batch-name");
    let mut b = run_on(&root);
    assert_eq!(
        bundles(
            &mut b,
            &root,
            &["hamlet/well", "sheet/well"],
            &ask("modal-form", "", "a backfill asked", "")
        )
        .unwrap(),
        0
    );
    assert!(b.out.contains("modal-batch-modal-form"));
}

#[test]
fn an_answered_check_holds_nothing() {
    let root = scratch("modal-answered");
    put(&root, WELL, "Name: Well\nAbout: A well in the yard, changed.\nEntry: research/questions/0094-trade.html\n");
    let m = modals::find(&modals::modals_now(&root, true).unwrap(), "hamlet/well")
        .cloned()
        .unwrap();
    let rows = owed_units(&root, None, None, &["modal"], &m.uid()).unwrap();
    let s = store_in(&own(&root));
    assert!(!order_hold(&s, &m, "modal-research", &rows).is_empty());
    let form = rows.iter().find(|u| u.check() == FORM_CHECK).unwrap();
    crate::record::owed::write_answer(&s, &form.slug, &form.fingerprint, "clean", None).unwrap();
    assert!(order_hold(&s, &m, "modal-research", &rows).is_empty());
}

// A Guesses reference reaches the agent as the reader meets it, filled from its item's tag; one no tag answers fails the bundle with its
// fix.
#[test]
fn a_guesses_reference_is_filled_from_its_tag() {
    let root = wells("modal-bundle-items");
    put(
        &root,
        "research/questions/0096-wells.drawing.html",
        r#"<li>Its depth is a GUESS.<span class="item" data-item="depth" data-label="GUESS" data-guess="The well's depth: no page gives it"></span></li>"#,
    );
    put(&root, WELL, "Name: Well\nAbout: A well.\n\nGuesses:\n- {0096#depth}\n\nCovers: `well`\nSources: not recorded\nEntry: research/questions/0096-wells.html\n");
    let o = root.join("out").to_string_lossy().into_owned();
    let mut run = run_on(&root);
    assert_eq!(
        bundle(
            &mut run,
            &root,
            "hamlet/well",
            &ask("modal-form", &format!("{o}/f"), "a backfill asked", "")
        )
        .unwrap(),
        0
    );
    let text = std::fs::read_to_string(root.join("out/f/modal.md")).unwrap();
    assert!(text.contains("## Guesses\n\n- The well's depth: no page gives it\n"),);
    put(&root, WELL, "Name: Well\nAbout: A well.\n\nGuesses:\n- {0096#gone}\n\nCovers: `well`\nSources: not recorded\nEntry: research/questions/0096-wells.html\n");
    let e = bundle(
        &mut run,
        &root,
        "hamlet/well",
        &ask("modal-form", &format!("{o}/g"), "a backfill asked", ""),
    )
    .unwrap_err();
    assert!(e.contains("{0096#gone} names no item"), "{e}");
    let r = root.to_string_lossy().into_owned();
    assert_eq!(
        cli(&args(&["hamlet/well", "--prepass", "--root", &r])).code,
        0,
    );
}

// A form bundle shows the labeled items new on the pop-up's drawing pages that its Guesses tab does not reference, and its unit line
// carries the fingerprint that owed it, so its answer is recorded where the owing looks.
#[test]
fn a_form_bundle_shows_its_drawing_pages_new_labeled_items() {
    let root = scratch("modal-bundle-items");
    put(&root, crate::record::testkit::DRAWING, "<h2>How drawn</h2>\n<p>No shaft is drawn deeper than 30 ft, a GUESS.<span class=\"item\" data-item=\"shaft-depth\" data-label=\"GUESS\" data-guess=\"Its depth, at most 30 ft: not found\"></span></p>\n");
    let o = root.join("out").to_string_lossy().into_owned();
    let mut run = run_on(&root);
    let code = bundle(
        &mut run,
        &root,
        "hamlet/well",
        &ask("modal-form", &o, "a test asked", "a test asked"),
    )
    .unwrap();
    assert_eq!(code, 0, "{}", run.err);
    let items = std::fs::read_to_string(root.join("out/drawing-items.md")).unwrap();
    assert!(items.contains("- `{0094#shaft-depth}` GUESS on research/questions/0094-trade.drawing.html\n  its block: No shaft is drawn deeper than 30 ft, a GUESS.\n  its bullet, as a reference fills it: Its depth, at most 30 ft: not found"), "{items}");
    let rows = owed_units(&own(&root), None, None, &["modal"], "hamlet/well").unwrap();
    let form = rows
        .iter()
        .find(|u| u.slug == "modal-form:hamlet/well")
        .unwrap();
    let manifest = std::fs::read_to_string(root.join("out/MANIFEST.md")).unwrap();
    let line = format!("unit: modal-form:hamlet/well {}\n", form.fingerprint);
    assert!(manifest.contains(&line));
    made_rows_name_the_command(&manifest, &["drawing-items.md"]);
    put(&root, crate::record::testkit::DRAWING, "<h2>How drawn</h2>\n<p>Drawn as a line, thin. A GUESS.<span class=\"item\" data-item=\"thin\" data-label=\"GUESS\"></span></p>\n");
    let mut run = run_on(&root);
    bundle(
        &mut run,
        &root,
        "hamlet/well",
        &ask("modal-form", &o, "a test asked", "a test asked"),
    )
    .unwrap();
    let items = std::fs::read_to_string(root.join("out/drawing-items.md")).unwrap();
    let ends = items.ends_with("  its block: Drawn as a line, thin. A GUESS.\n");
    assert!(ends);
    put(
        &root,
        crate::record::testkit::DRAWING,
        "<h2>How drawn</h2>\n<p>Drawn as a line.</p>\n",
    );
    let mut run = run_on(&root);
    bundle(
        &mut run,
        &root,
        "hamlet/well",
        &ask("modal-form", &o, "a test asked", "a test asked"),
    )
    .unwrap();
    assert!(!root.join("out/drawing-items.md").exists());
}
