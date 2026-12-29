// A run time typed into a message: "takes 14-30 minutes", "(4.1 s measured)", "`make done` (~70 s". A figure typed into a string goes
// out of date and nothing says so, so a message asks the run log (`karo-gate measure gatecost <target>`) or gives no figure. The guard
// messages (`karo-guard messages check`) and the Makefile's printed text (`karo-gate check tree-scans`) are both read by this one rule.
//
// Many correct messages hold a duration: a run's own logged seconds, a limit, how long ago something was written. A rendered message
// does not show which figure was typed, so the rule reads how a figure is said, and takes only one tied to what a run costs. A figure
// said another way, or in words, is not found.

use std::sync::LazyLock;

use fancy_regex::Regex;

use karo_text::regex::build;

// The words to print after a typed figure is named.
pub const FIX: &str = "cut the figure, which goes out of date with nothing to say so, or ask the run log when the message is printed: karo-gate measure gatecost <target>";

// The three ways a run's cost is said: after a cost verb, beside `cold`, `warm` or `measured`, and directly after a named target.
static COST: LazyLock<Regex> = LazyLock::new(|| {
    let time = r"(?<![\w.])~?\d+(?:[.,]\d+)?(?:\s*(?:-|to)\s*~?\d+(?:[.,]\d+)?)?[-\s]*(?:s|secs?|seconds?|mins?|minutes?|h|hours?)\b";
    let verb = r"\b(?:takes?|took|taking|costs?|rebuilds?|answers?|finishes|lasts|needs|runs)\s+(?:(?:in|about|around|only|under|over|up\s+to)\s+)*";
    let state = r"\b(?:cold|warm)[:(\s]\s*";
    let target =
        r#"\bmake\s+[a-z_][\w-]*(?:\s+[A-Z_]+=\S+)*[`'"]?[\s(]+(?:(?:in|about|around)\s+)?"#;
    build(&format!(
        r"(?i:{verb}{time}|{time}\s+(?:measured|cold|warm)\b|{state}{time})|{target}{time}"
    ))
    .unwrap()
});

// Each typed run time in `text`, as it is said there, its white space made single spaces.
#[must_use]
pub fn stated(text: &str) -> Vec<String> {
    COST.find_iter(text)
        .map_while(Result::ok)
        .map(|m| m.as_str().split_whitespace().collect::<Vec<_>>().join(" "))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Asserts GUARD_FIRINGS_LOGGED.no_typed_duration.
    #[test]
    fn a_run_time_typed_into_a_message_is_found_however_it_is_said() {
        for (text, said) in [
            // the message feature 162 was asked about, and the ladder row 191 added
            (
                "`make quick` is a subset of `make done` (~70 s with scope locked)",
                "make done` (~70 s",
            ),
            (
                "    make quick   ~33 s   lint and types",
                "make quick ~33 s",
            ),
            ("make done FULL=1 (12 min)", "make done FULL=1 (12 min"),
            // the four that stood when the check was built (523 T38)
            ("to save one warm quick (4.1 s measured).", "4.1 s measured"),
            (
                "first closing checks take 14-30 minutes",
                "take 14-30 minutes",
            ),
            ("warm (cold: 14-30 min, not about 1)", "cold: 14-30 min"),
            ("The settlement rebuilds in\n~60 s.", "rebuilds in ~60 s"),
            ("The gate took about 3.9-minute", "took about 3.9-minute"),
            ("342 s cold", "342 s cold"),
        ] {
            assert_eq!(stated(text), [said], "{text}");
        }
    }

    // It would catch a rule that fires on a correct message: a logged time, a median asked of the run log, a limit, an age.
    // Asserts GUARD_FIRINGS_LOGGED.no_typed_duration.
    #[test]
    fn a_duration_that_is_no_typed_cost_passes() {
        for text in [
            "`make done` finished 0s ago: green (47s). It is NOT still running.",
            "The last runs of this measurement recorded a median of 156 s.",
            "`make done` median 156 s over its recent recorded runs",
            "your foreground Bash calls are capped at 5 s",
            "One left open is named again in 60 minutes; `make owed` lists them.",
            "(agent a483, last written 0 s ago)",
            "runs every 10 minutes",
            "`make done` takes minutes, not seconds",
            "it takes 3 steps",
        ] {
            assert_eq!(stated(text), Vec::<String>::new(), "{text}");
        }
    }
}
