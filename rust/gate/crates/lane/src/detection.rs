// THE OPEN DETECTION TASKS: a detection task is a gap found by hand that a tool should have caught, and it is to be worked at once. So
// `make lane` lists on one line, with its age, each task filed with `make task-add DETECTION=1` (its name and filing time in
// `karo_lane::pool_hold::detection::FILE`) whose box `staging` does not show ticked. A box `staging` does not hold yet (a builder's filing
// before its hand-in, or any box in a repository with no `staging`) is listed as open.

use std::fmt::Write as _;
use std::path::Path;

// `make lane`'s line of the open detection tasks under the clone `common`, read from `staging`'s tasks under `cwd`, at `now`
// (epoch seconds); empty with none.
#[must_use]
pub fn status_line(common: &Path, cwd: &Path, now: f64) -> String {
    let filed = karo_lane::pool_hold::detection::filed(common);
    let mut texts = karo_records::features::tasks::TextsAt::new(cwd, "refs/heads/staging");
    let keys: Vec<&str> = filed
        .keys()
        .filter_map(|n| n.split_once(' ').map(|(k, _)| k))
        .collect();
    texts.prefetch(&keys);
    let mut open = Vec::new();
    for (name, utc) in &filed {
        let Some((key, id)) = name.split_once(' ') else {
            continue;
        };
        let text = texts.get(key);
        let ticked = text.lines().any(|l| {
            ["- [x] ", "- [X] "].iter().any(|b| {
                l.strip_prefix(b)
                    .is_some_and(|r| r.split(' ').next() == Some(id))
            })
        });
        if !ticked {
            open.push(format!("{name} ({})", age(utc, now)));
        }
    }
    if open.is_empty() {
        return String::new();
    }
    let mut line = format!(
        "detection: {} open, each first after an owed repair (make task-add DETECTION=1, 477 T626): ",
        open.len()
    );
    let _ = writeln!(line, "{}", open.join(", "));
    line
}

// The age of a filing at `utc` at `now`: `<h> h <m> min`, `<m> min` under an hour, `age unread` where its time does not parse.
fn age(utc: &str, now: f64) -> String {
    let Some(at) = karo_os::iso::parse(utc) else {
        return "age unread".to_owned();
    };
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a non-negative count of minutes, far under u64's range"
    )]
    let min = ((now - at).max(0.0) / 60.0).floor() as u64;
    if min < 60 {
        format!("{min} min")
    } else {
        format!("{} h {} min", min / 60, min % 60)
    }
}

#[cfg(test)]
mod tests;
