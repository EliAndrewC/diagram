// A hook that ran in the background wakes the session by its exit (`asyncRewake`), and the screen then shows the GM a bare "Stop hook
// feedback". The harness hands the prompt hook the whole text, so the prompt hook says on the screen what came ([`said`], a
// `systemMessage`), and asks the session for one line on whether it was needed ([`JUDGE`]), which the counts
// of the turns read (`karo_lane_facts::shown::verdict_within`). The waking hook cannot say it itself: Claude Code 2.1.358 drops a `systemMessage` of its own.

// What the session is asked at such a turn.
// PROCESS: GM_ESCALATIONS_FILTERED.wake_said
pub(crate) const JUDGE: &str = "A hook woke you, not the GM, who is shown what it said and all you write: say only what is news to them. Do the work, then end \
with one line on it, under 120 characters: `NEEDED: <what it had you do>` or `NOT NEEDED: <why nothing had to come>`.";

// The label the harness gives such a wake.
const LABEL: &str = "<summary>Stop hook feedback</summary>";

// What stands before the hook's own text: its event's name follows, and a quote and a colon.
const FROM: &str = "blocking error from command \"";

// How the lines open that ask nothing: the watchdog's heading and its restart, and what the lane did meanwhile.
const ASIDE: [&str; 4] = [
    "watchdog: woke on the lane's owed line(s)",
    "watchdog: act on it",
    "lane: meanwhile, owing nothing",
    "</system-reminder>",
];

// How many characters of the wake's text the screen is given.
// PROCESS: GUESS
const CUT: usize = 160;

// How long a bracket may be before it is left out, being an explanation and not the news.
// PROCESS: GUESS
const BRACKET: usize = 40;

// The hook's own text in `prompt`; none where no hook's wake opens it.
fn text(prompt: &str) -> Option<&str> {
    if !prompt.trim_start().starts_with("<task-notification>") || !prompt.contains(LABEL) {
        return None;
    }
    let (_, said) = prompt.split_once(FROM)?;
    said.split_once("\": ").map(|(_, t)| t)
}

// Whether `prompt` is a hook's wake.
pub(crate) fn woken(prompt: &str) -> bool {
    text(prompt).is_some()
}

// `line` without its first long bracket.
fn plain(line: &str) -> String {
    let cut = line.split_once(" (").and_then(|(before, rest)| {
        let (inside, after) = rest.split_once(')')?;
        (inside.chars().count() > BRACKET).then(|| format!("{before}{after}"))
    });
    cut.unwrap_or_else(|| line.to_owned())
}

// The line the GM is shown at `prompt`, a hook's wake: the first thing its text asks, and how many more it holds; none at any other.
// PROCESS: GM_ESCALATIONS_FILTERED.wake_said
pub(crate) fn said(prompt: &str) -> Option<String> {
    let lines: Vec<&str> = text(prompt)?
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !ASIDE.iter().any(|a| l.starts_with(a)))
        .collect();
    let spoken = |l: &str| {
        ["lane: ", "watchdog: ", "owed: "]
            .iter()
            .find_map(|p| l.strip_prefix(p).map(str::to_owned))
    };
    let first = lines
        .first()
        .map_or_else(|| "nothing that asks for anything".to_owned(), |l| plain(l));
    let mut what = spoken(&first).unwrap_or(first);
    // a heading says nothing without the line under it
    if let (true, Some(next)) = (what.ends_with(':'), lines.get(1)) {
        what = format!("{what} {next}");
    }
    let more = lines.iter().skip(1).filter(|l| spoken(l).is_some()).count();
    let mut out: String = what.chars().take(CUT).collect();
    if what.chars().count() > CUT {
        out = format!("{}...", out.trim_end());
    }
    if more > 0 {
        out = format!("{out} (+{more} more)");
    }
    Some(format!("Woken: {out}"))
}

#[cfg(test)]
mod tests;
