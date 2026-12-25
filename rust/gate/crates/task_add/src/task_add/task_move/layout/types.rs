// THE TYPES GIVEN BY HAND TO THE MOVE (`TYPES=<file>`), for the tasks that no sign of `l7r_records::features::work_type` fits.

use l7r_records::features::work_type;

// The types that `text` gives by hand, a line each, `494 T12<tab>Hook, Speed-up`, or `S2<tab>...` for a standalone task: each task with its
// types.
//
// # Errors
// Each line of another form, or naming no type of the list.
pub(super) fn given(text: &str) -> Result<Vec<(String, String)>, String> {
    let (mut out, mut bad) = (Vec::new(), String::new());
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let read = line.split_once('\t');
        match read.map(|(task, types)| (task.trim(), work_type::named(types))) {
            Some((task, Ok(types))) => out.push((task.to_owned(), types)),
            _ => bad += &format!("\n  not `<feature> T<n><tab><types>`: {line}"),
        }
    }
    if bad.is_empty() {
        Ok(out)
    } else {
        Err(format!("the types given do not read:{bad}"))
    }
}
