// `l7r-gate check procedures` passes a tree whose procedure files are whole and refuses one naming each broken file.

use super::cli;

fn run(args: &[&str]) -> super::Outcome {
    cli(&args.iter().map(|a| (*a).to_owned()).collect::<Vec<_>>())
}

// Asserts PROCEDURE_BY_TASK_KIND.close_out_replaces_review.
#[test]
fn whole_files_pass_a_broken_one_is_refused_and_a_bad_form_is_usage() {
    let d = l7r_base::tempdir::TempDir::new("check-procedures");
    let root = d.path().to_string_lossy().into_owned();
    let said = run(&[&root]);
    assert_eq!(
        (said.code, said.stdout.as_str()),
        (0, "check-procedures: 0 procedure file(s) whole\n")
    );
    let dir = d.path().join("docs/process/procedures");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("a.md"),
        "## Opening check\n\nreplaces: nothing\n\n- a\n\n## Working checklist\n\n- b\n  - Pitfall: c\n\n## Close-out\n\n- d\n",
    )
    .unwrap();
    let said = run(&[&root]);
    assert_eq!(
        (said.code, said.stdout.as_str()),
        (0, "check-procedures: 1 procedure file(s) whole: a\n")
    );
    std::fs::write(dir.join("b.md"), "# nothing\n").unwrap();
    let said = run(&[&root]);
    assert_eq!(said.code, 1);
    assert_eq!(
        said.stderr,
        "check-procedures: docs/process/procedures/b.md: its `## ` headings are none, not the three parts in order: Opening check, Working checklist, Close-out\ncheck-procedures: 1 file(s) refused - each line above says the fix (485 T02, plan D2)\n"
    );
    assert_eq!(run(&["--all"]).code, 2);
    assert_eq!(run(&["a", "b"]).code, 2);
}
