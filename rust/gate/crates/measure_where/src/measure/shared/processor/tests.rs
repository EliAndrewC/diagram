// The processor's figures on a fixture `/sys`.

use std::path::Path;

use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::{cpu_temp_c, sampled};

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

#[test]
fn coretemp_without_a_package_label_reports_its_hottest_and_with_no_sensor_none() {
    let root = TempDir::new("processor-temp");
    let hw = root.join("class/hwmon/hwmon0");
    put(&hw.join("name"), "coretemp\n");
    put(&hw.join("temp1_input"), "60000\n");
    put(&hw.join("temp2_input"), "72000\n");
    put(&hw.join("temp3_input"), "bad\n");
    put(&hw.join("temp4_input"), "-\n");
    assert_eq!(cpu_temp_c(&root), 72.0);
    let none = TempDir::new("processor-nosensor");
    put(&none.join("class/hwmon/hwmon0/name"), "coretemp\n");
    assert!(cpu_temp_c(&none).is_null());
}

// Catches a figure read from another file or in another unit, a directory beside the processors' counted as one, and a missing figure
// written as a zero.
#[test]
fn a_line_holds_the_speed_the_heat_the_limit_and_the_throttling_and_leaves_out_what_is_not_there() {
    let sys = TempDir::new("processor-sampled");
    assert_eq!(Value::Object(sampled(&sys)), json!({}));
    for (cpu, khz, ms) in [("cpu0", "800000", 40), ("cpu1", "400003", 40)] {
        let cpu = sys.join("devices/system/cpu").join(cpu);
        put(&cpu.join("cpufreq/scaling_cur_freq"), &format!("{khz}\n"));
        let throttled = cpu.join("thermal_throttle/package_throttle_total_time_ms");
        put(&throttled, &format!("{ms}\n"));
    }
    put(
        &sys.join("devices/system/cpu/cpufreq/cpufreq/scaling_cur_freq"),
        "9000000\n",
    );
    put(&sys.join("class/hwmon/hwmon0/name"), "coretemp\n");
    put(&sys.join("class/hwmon/hwmon0/temp1_input"), "81000\n");
    let limit = |register: &str| {
        sys.join("class/powercap")
            .join(register)
            .join("constraint_0_power_limit_uw")
    };
    put(&limit("intel-rapl:0"), "200000000\n");
    put(&limit("intel-rapl-mmio:0"), "17500000\n");
    assert_eq!(
        Value::Object(sampled(&sys)),
        json!({"cpu_ghz": 0.6, "cpu_temp_c": 81.0, "cpu_limit_w": 17.5, "pkg_throttle_ms": 40})
    );
}
