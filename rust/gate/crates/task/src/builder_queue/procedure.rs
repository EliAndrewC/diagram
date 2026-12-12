//! THE ENTRY'S PROCEDURE (485 T02, plan D1): `make queue-add` copies its task line's `[procedure: <name>]`
//! (`l7r_shared::procedure`) onto the entry as `procedure=<name>`, for `make builder-brief` (485 T03). The line is the task's one
//! record of it (`make task-add PROCEDURE=`), so a `PROCEDURE=` given that differs from the line is refused, as is a bundle whose
//! lines name different procedures.

use l7r_shared::procedure::of;

/// The procedure the entry of `tasks` carries, read from their lines in `boxes` (the open tasks' text): the lines' one name, or
/// empty for none; `given` (`PROCEDURE=`) must be empty or that name.
pub(super) fn copied(boxes: &str, tasks: &[String], given: &str) -> Result<String, String> {
    let mut named: Vec<(&str, String)> = Vec::new();
    for t in tasks {
        let open = format!("] {t} ");
        let line = boxes
            .lines()
            .find(|l| l.trim_start().starts_with("- [") && format!("{l} ").contains(&open))
            .unwrap_or_default();
        let name = match of(line) {
            None => String::new(),
            Some(Ok(name)) => name,
            Some(Err(why)) => return Err(format!("{t}'s line: {why}")),
        };
        named.push((t, name));
    }
    let first = named.first().map(|(_, n)| n.clone()).unwrap_or_default();
    if named.iter().any(|(_, n)| *n != first) {
        let each: Vec<String> = named
            .iter()
            .map(|(t, n)| format!("{t} {}", if n.is_empty() { "none" } else { n }))
            .collect();
        return Err(format!(
            "the bundle's lines name different procedures ({}): queue each alone",
            each.join(", ")
        ));
    }
    let given = given.trim();
    if !given.is_empty() && given != first {
        let carries = if first.is_empty() {
            "carries no [procedure: ...]".to_owned()
        } else {
            format!("carries [procedure: {first}]")
        };
        return Err(format!(
            "PROCEDURE={given}, and {}'s line {carries}: the line's tag is the task's (make task-add PROCEDURE=), so give none or its own",
            named.iter().map(|(t, _)| *t).collect::<Vec<_>>().join(",")
        ));
    }
    Ok(first)
}
