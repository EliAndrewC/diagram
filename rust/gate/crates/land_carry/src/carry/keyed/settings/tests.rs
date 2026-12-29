// Three sides of a settings file: one value given twice, two values, and what each side did alone.

use karo_text::settings_file::{STEP_BACK, SWITCHES};

use super::merged;

const HEAD: &str = "# the switches\n";

fn one(state: &str, why: &str, utc: &str) -> String {
    format!("state = \"{state}\"\nwhy = \"{why}\"\nutc = \"{utc}\"\n")
}

fn table(name: &str, entry: &str) -> String {
    format!("\n[{name}]\n{entry}")
}

fn done(base: &str, ours: &str, theirs: &str) -> Result<String, String> {
    merged(SWITCHES, [base, ours, theirs])
}

// The stop of 2026-12-26: `small-change-lines=100` set twice, a minute apart. Catches a merge that stops on it, and one that takes a
// side and not the later.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn one_value_given_twice_takes_the_later_on_either_side() {
    let base = HEAD.to_owned() + &table("cores", &one("4", "a", "1"));
    let first = base.clone() + &table("lines", &one("100", "b", "2026-12-26T15:27:09Z"));
    let second = base.clone() + &table("lines", &one("100", "c", "2026-12-26T15:28:24Z"));
    assert_eq!(done(&base, &first, &second), Ok(second.clone()));
    assert_eq!(done(&base, &second, &first), Ok(second.clone()));
    // the same where the setting stood at another value before
    let old = base.clone() + &table("lines", &one("50", "z", "2026-12-01T00:00:00Z"));
    assert_eq!(done(&old, &first, &second), Ok(second));
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn two_values_of_one_setting_stop_by_its_name() {
    let of = |state: &str, utc: &str| HEAD.to_owned() + &table("lines", &one(state, "w", utc));
    let stop = Err("both sides changed a record differently: lines".to_owned());
    assert_eq!(done(HEAD, &of("100", "1"), &of("50", "2")), stop);
    // put back to its default on one side, given another value on the other
    assert_eq!(done(&of("100", "1"), HEAD, &of("50", "2")), stop);
}

// Two settings set side by side stand at one place of the file, where a text merge stops.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn each_side_s_own_settings_are_both_kept() {
    let (a, b, c) = (one("1", "a", "1"), one("2", "b", "2"), one("3", "c", "3"));
    let base = HEAD.to_owned() + &table("a", &a);
    let ours = base.clone() + &table("b", &b);
    let theirs = HEAD.to_owned() + &table("c", &c);
    let both = HEAD.to_owned() + &table("b", &b) + &table("c", &c);
    assert_eq!(done(&base, &ours, &theirs), Ok(both));
    // a reason ours alone corrected stands, though theirs holds the later time
    let mended = HEAD.to_owned() + &table("a", &one("1", "mended", "0"));
    assert_eq!(done(&base, &mended, &base), Ok(mended));
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn the_comments_are_those_of_the_side_that_changed_them() {
    let entry = table("a", &one("1", "a", "1"));
    let new = "# the switches and knobs\n";
    let theirs = new.to_owned();
    let ours = HEAD.to_owned() + &entry;
    assert_eq!(done(HEAD, &ours, &theirs), Ok(new.to_owned() + &entry));
    assert_eq!(
        done(HEAD, "# mine\n", new),
        Err("both sides changed the comments".to_owned())
    );
}

// The step-back's file is one entry with no table.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn a_file_of_one_setting_goes_by_the_same_rule() {
    let of = |state: &str, utc: &str| HEAD.to_owned() + &one(state, "w", utc);
    let step = |sides| merged(STEP_BACK, sides);
    let (first, second) = (of("off", "1"), of("off", "2"));
    assert_eq!(step([HEAD, &first, &second]), Ok(second.clone()));
    assert_eq!(step([&first, HEAD, &first]), Ok(HEAD.to_owned()));
    assert_eq!(
        step([HEAD, &first, &of("on", "2")]),
        Err("both sides changed a record differently: the setting".to_owned())
    );
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn a_file_that_does_not_read_as_settings_stops() {
    assert_eq!(done("", "a = 1\n", ""), Err("a is no table".to_owned()));
    for sides in [["[", "", ""], ["", "[", ""], ["", "", "["]] {
        assert!(merged(SWITCHES, sides).is_err());
    }
}
