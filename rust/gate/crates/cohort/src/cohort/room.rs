// The room table: one row per spacing or size knob, printed when what failed is a fit failure, something that did not fit where it
// stands.
//
// Each row says whether the seating band grows with its knob. Widening a gap while the band stays the same size deals the same
// seats into the same band, which is tighter packing and not more room; a probe that does so and fails has not shown that more room
// fails.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

// The cohort failures that are a fit failure: something did not fit where it stands.
const FIT: [&str; 4] = [
    "refused",
    "lane_knots",
    "groves_crossed_by_lanes",
    "fixtures_on_groves",
];
static FIT_WORDS: LazyLock<Regex> = LazyLock::new(|| {
    l7r_text::regex::build(r"(?i)\b(?:knots?|lane_knots|refused|unreached|room)\b")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// Is any of a cohort seed's `failures` a fit failure (a refusal is `refused:<kind>`)?
#[must_use]
pub fn is_fit(failures: &[Value]) -> bool {
    failures.iter().any(|f| {
        FIT.contains(
            &f.as_str()
                .unwrap_or_default()
                .split(':')
                .next()
                .unwrap_or_default(),
        )
    })
}

// Does a question put to the arbiter name a fit failure?
pub fn names_fit(text: &str) -> bool {
    FIT_WORDS.is_match(text).unwrap_or(false)
}

// The table as Markdown, headed with what to do with it.
pub fn table(root: &Path) -> String {
    let data: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("rust/gate/crates/cohort/room-table.json"))
            .unwrap_or_default(),
    )
    .unwrap_or_default();
    let mut out = "## The room table (405 T113) - a fit failure: weigh more room within these ceilings before packing (B6)\n\nA room probe grows the BAND with the gap: a knob marked DOES NOT GROW, widened alone, deals the same seats into the same band - packing, not room.\n\n| knob | value | label | measures | research ceiling | the seating band |\n|---|---|---|---|---|---|\n".to_owned();
    let field = |r: &Value, k: &str| {
        r[k].as_str()
            .map_or_else(|| r[k].to_string(), str::to_owned)
    };
    for r in data["rows"].as_array().map_or(&[][..], Vec::as_slice) {
        let _ = writeln!(
            out,
            "| `{}` ({}) | {} | {} | {} | {} | {} |",
            field(r, "knob"),
            field(r, "where"),
            field(r, "value"),
            field(r, "label"),
            field(r, "measures"),
            field(r, "ceiling"),
            field(r, "band")
        );
    }
    out
}

#[must_use]
pub fn render(root: &Path) -> crate::Reply {
    crate::Reply {
        stdout: table(root),
        stderr: String::new(),
        code: 0,
    }
}
