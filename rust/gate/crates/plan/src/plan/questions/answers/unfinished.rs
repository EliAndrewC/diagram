// The second answer to the Speed-up list's question on what the work should take: how far above that the work stands, and, where that is
// far or not explained, the task that goes on. The first answer, the arithmetic, is judged by the plan's reviewer.
//
// PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.unfinished_names_next

use std::sync::LazyLock;

use fancy_regex::Regex;

use super::super::super::sections::re;

// PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.should_take_worked_out
// The question of the Speed-up list that asks what the work should take, and the words its second place answers in.
pub(super) const SHOULD_TAKE: usize = 12;
// PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.unfinished_names_next
// How many times above is far: the GM's "order of magnitude", measured by nobody.
const FAR: f64 = 10.0;
const UNEXPLAINED: &str = "not accounted for";
static ABOVE: LazyLock<Regex> = LazyLock::new(|| re(r"(\d[\d,]*(?:\.\d+)?) times above"));
static GOES_ON: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)goes on in `?((?:F\d+\.)?[ST]\d+[a-z]?)\b"));

// What is missing from `said`, a speed-up's word on how far it stands above what it should take, or None. `task` is the speed-up itself,
// which is no task that goes on.
// PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.unfinished_names_next
pub(super) fn missing(said: &str, task: &str) -> Option<&'static str> {
    // an answer may run over lines
    let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
    let times: Vec<f64> = ABOVE
        .captures_iter(&said)
        .map_while(Result::ok)
        .filter_map(|c| c[1].replace(',', "").parse().ok())
        .collect();
    let lower = said.to_lowercase();
    let open = lower.contains(UNEXPLAINED) || lower.contains(super::UNSETTLED);
    if times.is_empty() && !open {
        return Some("does not say after the work how far it stands above what it should take, as `<n> times above`");
    }
    let goes_on = GOES_ON
        .captures_iter(&said)
        .map_while(Result::ok)
        .any(|c| &c[1] != task);
    let far = open || times.iter().any(|n| *n >= FAR);
    (far && !goes_on).then_some("stands ten times or more above what it should take, or has a rest nobody accounts for: go on, or file the task that does and write `goes on in <its id>`")
}

#[cfg(test)]
mod tests;
