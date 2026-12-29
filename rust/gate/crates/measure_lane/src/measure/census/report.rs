// The census's tables:
// - by origin: its compiler-looks (each compiler counted once in each look it was seen in), the most of its compilers at once, the most RSS
//   they held together at one look, whether they ran under a slot, and its EPISODES, the runs of looks with that origin in one tree, a gap
//   of up to [`BRIDGE`] intervals bridged;
// - the looks where an unslotted compile ran beside a slotted one;
// - the RSS of the `karo-*` processes over the census: a row each for some ([`lanes`] says which), then the count of all that are no lane's,
//   with the highest and the median of their maxima;
// - the guard's hook processes over [`BIG_KB`] (`karo-guard.good`) at their most at one look.
//
// A checks run's origin keeps its verb (`checks:test`); every other's is cut at its first colon (`lane:tier` is `lane`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use serde_json::Value;

use super::super::events::{fixed, ts};
use super::BIG_KB;

// The bridge between looks of one episode, in intervals.
const BRIDGE: f64 = 3.0;
// The RSS, in KiB, past which a process seen once is still listed.
const LISTED_KB: u64 = 600_000;

// An origin as the tables group it.
fn kind(origin: &str) -> String {
    if origin.starts_with("checks") {
        origin.to_owned()
    } else {
        origin.split(':').next().unwrap_or(origin).to_owned()
    }
}

fn word(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or("?").to_owned()
}

// KiB as GiB.
fn gib(kib: u64) -> f64 {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a process's KiB, far under 2^52"
    )]
    let k = kib as f64;
    k / f64::from(1u32 << 20)
}

fn kb(v: &Value) -> u64 {
    v["rss_kb"].as_u64().unwrap_or(0)
}

// Per origin: its compiler-looks, the most at once, the most RSS at one look, its slot states, and its episodes by tree.
#[derive(Default)]
struct Origin {
    looks: usize,
    most: usize,
    rss: u64,
    slot: BTreeSet<bool>,
    // tree -> episodes `[from, to]`.
    episodes: BTreeMap<String, Vec<(f64, f64)>>,
}

// One process of the `lanes` list over the census: its looks' times and RSS.
type Seen = Vec<(String, u64)>;

// The tables of the census `text` (its JSON lines).
#[must_use]
pub fn render(text: &str) -> String {
    let looks: Vec<(f64, Value)> = text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|v| Some((ts(v["t"].as_str()?).ok()?, v)))
        .collect();
    let (Some(first), Some(last)) = (looks.first(), looks.last()) else {
        return "census: no looks\n".to_owned();
    };
    let mut out = format!(
        "looks: {}, {} to {}\n",
        looks.len(),
        word(&first.1, "t"),
        word(&last.1, "t")
    );
    // the census's interval, from its first look: an episode's bridge and the span each look stands for
    let every = first.1["every"].as_f64().unwrap_or(super::EVERY_S);
    let mut by: BTreeMap<String, Origin> = BTreeMap::new();
    let (mut mixed, mut peak) = (0, (0, String::new(), 0));
    for (t, j) in &looks {
        let procs = j["procs"].as_array().cloned().unwrap_or_default();
        let mut per: BTreeMap<(String, String), usize> = BTreeMap::new();
        let mut rss: BTreeMap<String, u64> = BTreeMap::new();
        for p in &procs {
            let k = kind(&word(p, "origin"));
            *per.entry((k.clone(), word(p, "tree"))).or_default() += 1;
            *rss.entry(k.clone()).or_default() += kb(p);
            let o = by.entry(k).or_default();
            o.looks += 1;
            o.slot.insert(p["slot"].as_bool().unwrap_or(false));
        }
        let mut at_once: BTreeMap<&str, usize> = BTreeMap::new();
        for ((k, tree), n) in &per {
            *at_once.entry(k).or_default() += n;
            let eps = by
                .entry(k.clone())
                .or_default()
                .episodes
                .entry(tree.clone())
                .or_default();
            match eps.last_mut() {
                Some(e) if t - e.1 <= BRIDGE * every => e.1 = *t,
                _ => eps.push((*t, *t)),
            }
        }
        for (k, n) in at_once {
            let o = by.entry(k.to_owned()).or_default();
            o.most = o.most.max(n);
        }
        for (k, r) in rss {
            let o = by.entry(k).or_default();
            o.rss = o.rss.max(r);
        }
        let slotted = |p: &&Value| p["slot"].as_bool().unwrap_or(false);
        let un = procs.iter().filter(|p| !slotted(p)).count();
        if un > 0 && procs.iter().any(|p| slotted(&p)) {
            mixed += 1;
        }
        if un > peak.0 {
            peak = (un, word(j, "t"), procs.len());
        }
    }
    out.push_str("\n| origin | compiler-looks | most at once | RSS max GiB | under a slot | episodes (tree: count, seconds each) |\n|---|---|---|---|---|---|\n");
    let mut rows: Vec<(&String, &Origin)> = by.iter().collect();
    rows.sort_by(|a, b| b.1.looks.cmp(&a.1.looks).then(a.0.cmp(b.0)));
    for (k, o) in rows {
        let eps: Vec<String> = o
            .episodes
            .iter()
            .map(|(tree, e)| {
                let each: Vec<String> = e.iter().map(|(a, b)| fixed(b - a + every, 0)).collect();
                format!("{tree}: {}, {}", e.len(), each.join(","))
            })
            .collect();
        let slots: Vec<&str> = o
            .slot
            .iter()
            .map(|s| if *s { "yes" } else { "no" })
            .collect();
        let _ = writeln!(
            out,
            "| {k} | {} | {} | {} | {} | {} |",
            o.looks,
            o.most,
            fixed(gib(o.rss), 2),
            slots.join(", "),
            eps.join("; ")
        );
    }
    let _ = writeln!(
        out,
        "\nlooks with an unslotted compile beside a slotted one: {mixed} of {}; the most unslotted at once: {}{}",
        looks.len(),
        peak.0,
        if peak.0 > 0 {
            format!(" at {} ({} compiler processes in all)", peak.1, peak.2)
        } else {
            String::new()
        }
    );
    lanes(&mut out, &looks);
    out
}

// The `karo-*` processes: a row for each `lane` one and for any other seen more than once or past [`LISTED_KB`]; then the count of all that
// are no lane's, with the highest and the median of their maxima; then the guard's hook processes at their most at one look.
fn lanes(out: &mut String, looks: &[(f64, Value)]) {
    let mut seen: BTreeMap<(u64, String, String), Seen> = BTreeMap::new();
    let mut order: Vec<(u64, String, String)> = Vec::new();
    for (_, j) in looks {
        for x in j["lanes"].as_array().into_iter().flatten() {
            let args: String = word(x, "args").chars().take(50).collect();
            let key = (x["pid"].as_u64().unwrap_or(0), word(x, "comm"), args);
            if !seen.contains_key(&key) {
                order.push(key.clone());
            }
            seen.entry(key).or_default().push((word(j, "t"), kb(x)));
        }
    }
    let mib = |k: u64| fixed(gib(k) * 1024.0, 0);
    let _ = writeln!(out, "\nkaro-* processes (every `lane` one, any other over {} MB): pid, comm, args, first and last look, RSS MiB first / max / last", BIG_KB / 1000);
    let mut others: Vec<u64> = Vec::new();
    for key in &order {
        let v = &seen[key];
        let rs: Vec<u64> = v.iter().map(|(_, r)| *r).collect();
        let most = rs.iter().copied().max().unwrap_or(0);
        let lane = key.2.contains("lane");
        if !lane {
            others.push(most);
        }
        if lane || v.len() > 1 || most > LISTED_KB {
            let _ = writeln!(
                out,
                "  {} {} {} {} - {} ({} looks)  {} / {} / {}",
                key.0,
                key.1,
                key.2,
                v[0].0,
                v[v.len() - 1].0,
                v.len(),
                mib(rs[0]),
                mib(most),
                mib(rs[rs.len() - 1])
            );
        }
    }
    others.sort_unstable();
    let _ = writeln!(
        out,
        "  other karo-* over {} MB: {} processes, RSS max {} MiB, median of their maxima {} MiB",
        BIG_KB / 1000,
        others.len(),
        mib(others.last().copied().unwrap_or(0)),
        mib(others.get(others.len() / 2).copied().unwrap_or(0))
    );
    // the guard's hook processes: the most alive at one look, and their RSS together then
    let mut best = (0, 0, String::new());
    let mut with = 0;
    for (_, j) in looks {
        let g: Vec<u64> = j["lanes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|x| x["comm"] == "karo-guard.good")
            .map(kb)
            .collect();
        if !g.is_empty() {
            with += 1;
        }
        let total: u64 = g.iter().sum();
        if (g.len(), total) > (best.0, best.1) {
            best = (g.len(), total, word(j, "t"));
        }
    }
    let _ = writeln!(
        out,
        "  guard hook processes over {} MB: at most {} at one look{}, {} GiB together; looks with any: {with} of {}",
        BIG_KB / 1000,
        best.0,
        if best.0 > 0 { format!(" ({})", best.2) } else { String::new() },
        fixed(gib(best.1), 2),
        looks.len()
    );
}
