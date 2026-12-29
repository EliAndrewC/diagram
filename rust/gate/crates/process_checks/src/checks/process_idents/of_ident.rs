// `--of IDENT [ROOT]` and `--of-whole IDENT [ROOT]`: the check a close-out asks of the one ident it writes
// (`.claude/workflows/close-out.js`, `.claude/agents/verdict-apply.md`).
//
// A problem naming the ident - its directory, a citation of it, a test that states its rules - or a file of the tree's delta refuses.
// Every other is another task's: it is printed, said to be passed over, and refuses nothing. A close-out that stopped on any red of
// the tree stopped on faults `staging` already held, which nothing it may edit could mend.
//
// `--of` is asked after each edit of a few lines, so it leaves out what such an edit cannot move: the other idents' own judgments,
// what is owed, and, where the delta holds no file of settings, the tree's settings, of which it reads those the ident's values name.
// `--of-whole`, once before the filing, judges the whole tree, which can also find another ident's file that names a rule the
// close-out took out.
// PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.own_reds_stop

use std::path::Path;

use super::{format, judge_for, named, settings, Outcome, Reach, DIR};

// How much of the tree the judge reads for one ident.
pub(super) struct Only<'a> {
    pub name: &'a str,
    // whether every setting is judged, or those alone that the ident's values name
    pub settings: bool,
}

// The check over `root` for `name`, the whole tree judged where `whole`.
pub(super) fn run(root: &Path, name: &str, whole: bool) -> Outcome {
    if !root.join(DIR).join(name).is_dir() {
        return Outcome::usage(&format!(
            "check-process-idents: {name} has no directory {DIR}/{name}/ - name the ident the close-out writes\n"
        ));
    }
    let mut files = crate::checks::delta_files(root);
    let only = Only {
        name,
        settings: files.iter().any(|f| settings::judged_from(f)),
    };
    let today = karo_gate_core::record::bundle::today();
    let verdict = judge_for(
        root,
        &today,
        None,
        if whole {
            Reach::Tree
        } else {
            Reach::One(&only)
        },
    );
    let tests = karo_gate_comments::test_files::of(root, &files);
    let stated = format::rule("tested_behaviors_stated");
    // the ident is its own even where the delta holds none of its files: an earlier round's edits may be filed already
    files.push(format!("{DIR}/{name}/ident.json"));
    let (mine, rest): (Vec<&String>, Vec<&String>) = verdict
        .problems
        .iter()
        .partition(|p| named(p, &files) || (p.contains(&stated) && named(p, &tests)));
    let passed: String = rest
        .iter()
        .map(|p| format!("check-process-idents: passed over, another task's: {p}\n"))
        .collect();
    let counts = format!(
        "of {name} or in a file changed here; {} passed over",
        rest.len()
    );
    if mine.is_empty() {
        return Outcome::out(format!(
            "{passed}check-process-idents: no problem {counts}\n"
        ));
    }
    let refused: String = mine
        .iter()
        .map(|p| format!("check-process-idents: {p}\n"))
        .collect();
    Outcome {
        stdout: passed,
        stderr: format!(
            "{refused}check-process-idents: {} problem(s) {counts}\n",
            mine.len()
        ),
        code: 1,
    }
}
