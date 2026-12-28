// The subject of a plan review's round, as its trigger names it after the `#`: a task (`T40`), or one repair of it (`T40-r640`), or the review of
// its process rule alone (`T40-rule`, `features::review_record::RULE_SUBJECT`), which is of the task and of no repair. A repair's
// rounds are counted from its own heading, so its trigger carries its id: a ruling on the task's rounds, or on another repair's, says
// nothing of them.

use std::sync::LazyLock;

use fancy_regex::Regex;

static HEADING: LazyLock<Regex> = LazyLock::new(|| super::re(r"^([ST]\d+[a-z]?) repair (r\d+)$"));
static SUBJECT: LazyLock<Regex> =
    LazyLock::new(|| super::re(r"^([ST]\d+[a-z]?)(?:-(r\d+)|-rule)?$"));

// The subject of `task`'s plan rounds, those of its repair whose section's heading opens with `repair` (`T40 repair r640`) where given.
#[must_use]
pub fn plan_subject(task: &str, repair: Option<&str>) -> String {
    repair
        .and_then(|r| HEADING.captures(r).ok().flatten())
        .map_or_else(|| task.to_owned(), |c| format!("{}-{}", &c[1], &c[2]))
}

// The task a subject is of, with the opening of its repair's heading where it names one (`T40 repair r640`); None where it is no subject.
#[must_use]
pub fn subject_parts(subject: &str) -> Option<(String, Option<String>)> {
    let c = SUBJECT.captures(subject).ok().flatten()?;
    let repair = c.get(2).map(|r| format!("{} repair {}", &c[1], r.as_str()));
    Some((c[1].to_owned(), repair))
}

#[cfg(test)]
mod tests {
    use super::{plan_subject, subject_parts};

    // Catches the guard's form and its readers' parting ways, and a malformed subject taken for a task.
    #[test]
    fn a_subject_is_read_back_as_it_was_written() {
        assert_eq!(plan_subject("T40", None), "T40");
        let heading = "T40 repair r640";
        let subject = plan_subject("T40", Some(heading));
        assert_eq!(subject, "T40-r640");
        let repair = Some(("T40".to_owned(), Some(heading.to_owned())));
        assert_eq!(subject_parts(&subject), repair);
        assert_eq!(subject_parts("S12a"), Some(("S12a".to_owned(), None)));
        assert_eq!(subject_parts("T40-rule"), Some(("T40".to_owned(), None)));
        for bad in ["", "T40-", "T40-rules", "T40-x1", "T40-r640-r641", "r640"] {
            assert_eq!(subject_parts(bad), None, "{bad}");
        }
    }
}
