// A conversion's hand-in files its close-out, and the close-out's hand-in ticks the conversion. A hand-in of a procedure task whose
// close-out is unrecorded finds or files that close-out's own task (`task_add::close_out::filed`) and says so in its message
// (`Leaves open: T50 -> T71`), so the ranking passes the conversion over and offers the close-out to a light builder. The
// close-out's own hand-in names the conversion as built here, so one commit ticks both. Both are read from the task lines, so
// neither rests on a builder's words.

use karo_gate_task_brief::builder_done::Found;
use karo_gate_task_tick::tick;
use karo_queue::builder_queue::light::CONVERSION;
use karo_queue::builder_queue::policy::{completes, on_main};
use karo_records::features::tasks::open_text;
use karo_records::procedure::{self, close_out};
use karo_text::names::own;

use super::Hand;

// `task`'s open line of `text`, a tasks.md's, its box and id left off.
fn line_of<'a>(text: &'a str, task: &str) -> Option<&'a str> {
    let opening = format!("- [ ] {task} ");
    text.lines().find_map(|l| l.strip_prefix(&opening))
}

// Each conversion a close-out task of this hand-in closes, named built here.
// PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.own_docs_task
pub fn named(f: &mut Found) {
    let mut built = Vec::new();
    for task in f.tasks().to_vec() {
        let (feature, id) = own(f.feature(), &task);
        let text = tick::spec_dir(f.tree(), feature).and_then(|d| open_text(&d).ok());
        let closed = text
            .as_deref()
            .and_then(|t| line_of(t, id))
            .and_then(close_out::closes);
        if let Some((of, closed)) = closed {
            let other = Some(of.as_str()).filter(|k| *k != f.feature());
            built.push((on_main::written(other, &closed), task.clone()));
        }
    }
    f.closes(&built);
}

// The hand-in's commit `message` with each conversion it leaves to a close-out saying so, that task filed where none stands, and what
// was filed.
// PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.own_docs_task
pub(super) fn left(hand: &Hand, message: String) -> Result<(String, String), String> {
    let (mut message, mut said) = (message, String::new());
    for task in hand.f.tasks() {
        let (feature, id) = own(hand.f.feature(), task);
        let Some(dir) = tick::spec_dir(&hand.tree, feature) else {
            continue;
        };
        let text = open_text(&dir).unwrap_or_default();
        let line = line_of(&text, id).unwrap_or_default();
        let converts = procedure::of(line) == Some(Ok(CONVERSION.to_owned()));
        let ident = karo_gate_plan_procedure::procedure::ident_of(line).filter(|_| converts);
        let Some(ident) = ident else { continue };
        if karo_gate_plan::plan::procedure_gate_in(&dir, &hand.tree, None, id).0 {
            continue;
        }
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "epoch seconds"
        )]
        let utc = karo_os::iso::utc(karo_os::iso::now() as u64);
        let ((home, own), filed) = karo_gate_task_add::task_add::close_out::filed(
            (&hand.tree, &dir),
            (feature, id, &ident),
            &utc,
            &karo_text::env::opt,
        )?;
        said.push_str(&filed);
        let other = Some(home.as_str()).filter(|k| *k != hand.f.feature());
        message = pointed(&message, task, &on_main::written(other, &own));
    }
    Ok((message, said))
}

// `message` leaving `task` open to `rest`: its bare `Leaves open:` line pointed there, or a line of its own put before the trailers;
// as it stands where it names a rest already.
fn pointed(message: &str, task: &str, rest: &str) -> String {
    let bare = format!("{} {task}", completes::LEAVES);
    let line = format!("{bare} -> {rest}");
    if message
        .lines()
        .any(|l| l.starts_with(&format!("{bare} ->")))
    {
        return message.to_owned();
    }
    if message.lines().any(|l| l.trim_end() == bare) {
        let lines = message
            .lines()
            .map(|l| if l.trim_end() == bare { &line } else { l });
        return lines.flat_map(|l| [l, "\n"]).collect();
    }
    let (subject, body) = message.split_once('\n').unwrap_or((message, ""));
    format!("{subject}\n\n{line}\n{body}")
}

#[cfg(test)]
mod tests {
    use super::pointed;

    // Asserts CLOSE_OUT_RUN_BY_SCRIPT.own_docs_task.
    #[test]
    fn a_message_points_its_conversion_at_the_close_out_once() {
        let want = "s\n\nLeaves open: T1 -> T2\n\nDecisions: none\n";
        let bare = "s\n\nLeaves open: T1\n\nDecisions: none\n";
        assert_eq!(pointed(bare, "T1", "T2"), want);
        assert_eq!(pointed(want, "T1", "T3"), want);
        assert_eq!(pointed("s\n\nDecisions: none\n", "T1", "T2"), want);
        assert_eq!(pointed("s", "T1", "T2"), "s\n\nLeaves open: T1 -> T2\n");
    }
}
