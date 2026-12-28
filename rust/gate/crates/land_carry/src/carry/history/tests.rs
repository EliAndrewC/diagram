// A decision's history by entry: what each side added, changed and rolled over is kept once, and what cannot be told stops.

use super::by_entry;

fn entry(task: &str) -> String {
    format!("## An entry ({task})\n\n- **Taken**: {task}.")
}

fn file(tasks: &[&str]) -> String {
    let all: Vec<String> = tasks.iter().map(|t| entry(t) + "\n").collect();
    all.join("\n")
}

fn done(sides: [&[&str]; 3], rolled: &[&str], untaken: &[&str]) -> Result<String, String> {
    let [base, ours, theirs] = sides.map(file);
    let of = |tasks: &[&str]| -> Vec<String> { tasks.iter().map(|t| entry(t)).collect() };
    by_entry([&base, &ours, &theirs], &of(rolled), &of(untaken))
}

// Catches a hand-in that stops because `staging` rolled the history over, an entry the roll-over moved coming back, and an entry of a
// part that is not taken lost.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn entries_added_beside_a_roll_over_are_kept_once() {
    let base: &[&str] = &["S1", "S2", "S3"];
    let grown: &[&str] = &["S1", "S2", "S3", "S5"];
    // the clone rolled S1 and S2 over, and took S4 in
    let ours: &[&str] = &["S3", "S4"];
    let want = Ok(file(&["S3", "S4", "S5"]));
    assert_eq!(done([base, ours, grown], &["S1", "S2"], &[]), want);
    // the other side rolled them over, its part coming in
    assert_eq!(
        done([base, grown, ours], &[], &[]),
        Ok(file(&["S3", "S5", "S4"]))
    );
    // ...or not, the clone having a part of that number: they stay in the file
    assert_eq!(
        done([base, grown, ours], &["S0"], &["S1", "S2"]),
        Ok(file(&["S1", "S2", "S3", "S5", "S4"]))
    );
    // an entry both added, which the clone has rolled over since, does not come back
    assert_eq!(
        done([&["S1"], &["S3"], &["S1", "S2"]], &["S1", "S2"], &[]),
        Ok(file(&["S3"]))
    );
    // the newest first
    assert_eq!(
        done([&["S1"], &["S2", "S1"], &["S3", "S1"]], &[], &[]),
        Ok(file(&["S2", "S3", "S1"]))
    );
}

// Catches one side's words lost where both changed one entry, the lines above the entries, or a heading that names two entries.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn what_both_sides_changed_stops() {
    let (base, plain) = (file(&["S1"]), file(&["S1", "S2"]));
    let [a, b] = ["a", "b"].map(|w| base.replace("Taken", w));
    let by = |sides| by_entry(sides, &[], &[]);
    let stop = Err("both sides changed the entry: ## An entry (S1)".to_owned());
    assert_eq!(by([&base, &a, &b]), stop);
    // one side's change is taken from either
    assert_eq!(
        by([&base, &a, &plain]),
        Ok(a.clone() + "\n" + &file(&["S2"]))
    );
    assert_eq!(
        by([&base, &plain, &a]),
        Ok(a.clone() + "\n" + &file(&["S2"]))
    );
    // the clone rolled over the entry the other side changed
    let rolled = file(&["S2"]);
    assert_eq!(by([&base, &rolled, &a]), stop);
    let top = |words: &str| format!("{words}\n\n{base}");
    let [x, y, z] = ["x", "y", "z"].map(top);
    assert_eq!(by([&x, &y, &x]), Ok(y.clone()));
    assert_eq!(by([&x, &x, &y]), Ok(y.clone()));
    assert_eq!(
        by([&x, &y, &z]),
        Err("both sides changed the lines above the entries".to_owned())
    );
    let twice = file(&["S1", "S1"]);
    assert_eq!(
        by([&base, &twice, &base]),
        Err("two entries under one heading".to_owned())
    );
}
