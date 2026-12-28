// How fast the processor is let run: its cores' speed, its temperature, the power it may draw and the time it was throttled, for the memory
// sampler's lines and a gate's run record alike. The firmware lowers the power limit as the package warms, so the same work takes more
// processor seconds, which the load does not show. Every figure is one read of a small `/sys` file, and one the host does not expose is
// left out, never guessed.

use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

fn read(path: &Path) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

fn sorted_children(dir: &Path, wanted: impl Fn(&str) -> bool) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| wanted(&e.file_name().to_string_lossy()))
        .map(|e| e.path())
        .collect();
    out.sort();
    out
}

// One hwmon's temperatures, keyed by label.
fn temperatures(hw: &Path) -> Vec<(String, f64)> {
    let inputs = sorted_children(hw, |n| n.starts_with("temp") && n.ends_with("_input"));
    inputs
        .iter()
        .filter_map(|inp| {
            let raw = read(inp)?;
            let digits = raw.trim();
            let bare = digits.strip_prefix('-').unwrap_or(digits);
            if bare.is_empty() || !bare.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            let name = inp
                .file_name()?
                .to_string_lossy()
                .replace("_input", "_label");
            let label = read(&inp.with_file_name(name))
                .unwrap_or_default()
                .trim()
                .to_owned();
            digits.parse::<f64>().ok().map(|v| (label, v / 1000.0))
        })
        .collect()
}

// The coretemp package sensor, or the hottest coretemp sensor when none is labeled package.
#[must_use]
pub fn cpu_temp_c(sys: &Path) -> Value {
    for hw in sorted_children(&sys.join("class/hwmon"), |n| n.starts_with("hwmon")) {
        if read(&hw.join("name")).unwrap_or_default().trim() != "coretemp" {
            continue;
        }
        let temps = temperatures(&hw);
        let package: Vec<f64> = temps
            .iter()
            .filter(|(k, _)| k.starts_with("Package"))
            .map(|(_, v)| *v)
            .collect();
        let pool: Vec<f64> = if package.is_empty() {
            temps.iter().map(|(_, v)| *v).collect()
        } else {
            package
        };
        if let Some(most) = pool.into_iter().reduce(f64::max) {
            return Value::from(most);
        }
    }
    Value::Null
}

// Thermal-throttle time so far: core time summed over CPUs, package time from its busiest CPU.
#[must_use]
pub fn throttle_ms(sys: &Path) -> Map<String, Value> {
    let (mut core, mut package, mut seen) = (0_i64, 0_i64, false);
    for cpu in cpus(sys) {
        let t = cpu.join("thermal_throttle");
        let number = |name: &str| read(&t.join(name)).and_then(|v| v.trim().parse::<i64>().ok());
        if let Some(c) = number("core_throttle_total_time_ms") {
            core += c;
            seen = true;
        }
        if let Some(p) = number("package_throttle_total_time_ms") {
            package = package.max(p);
            seen = true;
        }
    }
    if seen {
        Map::from_iter([
            ("core".to_owned(), Value::from(core)),
            ("package".to_owned(), Value::from(package)),
        ])
    } else {
        Map::new()
    }
}

fn cpus(sys: &Path) -> Vec<PathBuf> {
    sorted_children(&sys.join("devices/system/cpu"), |n| {
        n.strip_prefix("cpu")
            .is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit()))
    })
}

fn number(path: &Path) -> Option<f64> {
    read(path)?.trim().parse().ok()
}

// The mean speed of the processors at this moment, GHz, an idle one's counted like a busy one's.
#[must_use]
pub fn mean_ghz(sys: &Path) -> Option<f64> {
    let khz: Vec<f64> = cpus(sys)
        .iter()
        .filter_map(|c| number(&c.join("cpufreq/scaling_cur_freq")))
        .collect();
    #[expect(clippy::cast_precision_loss, reason = "a count of processors")]
    let n = khz.len() as f64;
    (n > 0.0).then(|| (khz.iter().sum::<f64>() / n / 1000.0).round() / 1000.0)
}

// The sustained power limit, W: the lower of the two registers that hold one, since the processor keeps to both.
#[must_use]
pub fn limit_w(sys: &Path) -> Option<f64> {
    ["intel-rapl-mmio:0", "intel-rapl:0"]
        .iter()
        .filter_map(|r| {
            number(
                &sys.join("class/powercap")
                    .join(r)
                    .join("constraint_0_power_limit_uw"),
            )
        })
        .reduce(f64::min)
        .map(|uw| uw / 1e6)
}

// The figures of a sampler's line, each under its name there. `pkg_throttle_ms` is a counter since the machine started, as the line's stalls
// are, so that a sample missed loses nothing: the time since any earlier line is the difference.
#[must_use]
pub fn sampled(sys: &Path) -> Map<String, Value> {
    let mut out = Map::new();
    let throttled = throttle_ms(sys).remove("package");
    for (name, value) in [
        ("cpu_ghz", mean_ghz(sys).map(Value::from)),
        ("cpu_temp_c", Some(cpu_temp_c(sys))),
        ("cpu_limit_w", limit_w(sys).map(Value::from)),
        ("pkg_throttle_ms", throttled),
    ] {
        if let Some(value) = value.filter(|v| !v.is_null()) {
            out.insert(name.to_owned(), value);
        }
    }
    out
}

#[cfg(test)]
mod tests;
