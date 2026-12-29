// The page lit, the browser half of `l7r-building-maps page-lit`: a map's page opened at 1400 x 1000, its raster awaited, zoomed past the raster
// switch with the page's own zoom key when asked, then two screenshots - nothing lit, then the class lit - each after the browser has
// painted. What the pixels mean is that command's to say (`rust/building_maps/src/diagnostics/page_lit.rs`), which runs this as a program.
//
// Research: the lit page's browser half - NONE: a measurement's steps in the browser, no map decision

use std::path::Path;
use std::thread::sleep;
use std::time::Duration;

use serde_json::{json, Value};

use crate::page::{Browser, Options, Page};

// The opening viewport.
pub const WIDTH: u32 = 1400;
pub const HEIGHT: u32 = 1000;
// How many presses of the zoom key `--vector` may take before giving up on reaching the vector page.
pub const ZOOM_STEPS: usize = 24;

// `page.wait_for_function(...)`: polled on each animation frame in the page, as Playwright polls.
const READY: &str = "() => new Promise((r, j) => { const f = () => { try { if (window.karoMap && window.karoMap.rasterReady()) r(true); else requestAnimationFrame(f); } catch (e) { j(e); } }; f(); })";
const MODE: &str = "() => window.karoMap.mode()";
const ZOOM: &str = "() => window.karoMap.zoom()";
const CTM: &str = "() => { var m = document.getElementById('map').getScreenCTM(); return [m.a, m.b, m.c, m.d, m.e, m.f]; }";
const VIEWBOX: &str = "() => { var v = document.getElementById('map').getAttribute('viewBox'); return v ? v.trim().split(/[\\s,]+/).map(Number) : null; }";
const CLEAR: &str = "() => window.karoMap.highlight(null)";
const LIGHT: &str = "k => window.karoMap.highlight(k)";
// Two animation frames: the browser telling us that it painted, never a wall-clock wait. After a fixed 300 ms the first shot can still
// show a map not yet drawn, and the second one that the highlight has not reached.
const PAINTED: &str =
    "() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)))";

// The page's options for a lit measure: a fresh context, only its viewport set.
#[must_use]
pub fn options() -> Options {
    Options {
        width: WIDTH,
        height: HEIGHT,
        user_agent: None,
        ignore_https_errors: false,
    }
}

// What the page answered: its mode and zoom, the map's screen transform and viewBox, and the two screenshots (PNG).
#[derive(Debug)]
pub struct Lit {
    pub mode: Value,
    pub zoom: Value,
    pub ctm: Value,
    pub viewbox: Value,
    pub before: Vec<u8>,
    pub after: Vec<u8>,
}

// The raster's wait, a minute in every build. The wait ends at the page's own answer, so a page that readies pays nothing for the
// ceiling, and a short one in the test build would fail the end-to-end test's real Chromium whenever a loaded machine answers late.
const READY_WAIT: Duration = Duration::from_secs(60);
// The pause after a press of the zoom key, for the page to settle; the tests' fake browser answers at once.
#[cfg(not(test))]
const SETTLE: Duration = Duration::from_millis(120);
#[cfg(test)]
const SETTLE: Duration = Duration::from_millis(1);

#[cfg(not(test))]
fn ready_wait() -> Duration {
    READY_WAIT
}
#[cfg(test)]
fn ready_wait() -> Duration {
    READY_CEILING.get()
}

#[cfg(test)]
thread_local! {
    // The test build's raster ceiling: the shipped minute, which the test of a page that never readies shortens on its own thread, so
    // that it need not wait the minute out.
    pub(crate) static READY_CEILING: std::cell::Cell<Duration> = const { std::cell::Cell::new(READY_WAIT) };
}

fn viewport() -> Value {
    json!({"x": 0, "y": 0, "width": WIDTH, "height": HEIGHT})
}

// `page_path` opened, `key` lit, and what changed photographed.
//
// # Errors
// The page would not load, its raster never readied, a script threw, or the browser failed.
pub fn lit(b: &mut Browser, page_path: &Path, key: &str, vector: bool) -> Result<Lit, String> {
    let page = b.new_page()?;
    let done = lit_on(b, &page, page_path, key, vector);
    b.close_page(&page);
    done
}

fn lit_on(
    b: &mut Browser,
    page: &Page,
    page_path: &Path,
    key: &str,
    vector: bool,
) -> Result<Lit, String> {
    b.goto(
        page,
        &format!("file://{}", page_path.display()),
        Duration::from_secs(30),
    )?;
    let ready_wait = ready_wait();
    b.evaluate_within(page, READY, &Value::Null, ready_wait)
        .map_err(|e| {
            if e.contains("no answer within") {
                format!(
                    "page.wait_for_function: Timeout {}ms exceeded.",
                    ready_wait.as_millis()
                )
            } else {
                e
            }
        })?;
    if vector {
        // the page's own zoom key, never the wheel: the page scrolls on a plain wheel turn (page.js `onWheel`), so the wheel would never
        // leave raster mode
        let mut pressed = false;
        for _ in 0..ZOOM_STEPS {
            if b.evaluate(page, MODE, &Value::Null)? == json!("vector") {
                break;
            }
            b.control_equal(page)?;
            pressed = true;
            sleep(SETTLE);
        }
        // two frames drawn here, so that the zoom's hover lands before the clear below: a zoom moves the map under the pointer, and the
        // page lights what is now under it only when the browser draws the next frame and reports it. With no frame drawn in between,
        // that hover can land after the clear, and the first shot then shows a class lit that the measure counts as changed. A sleep in
        // their place does not help
        if pressed {
            b.evaluate(page, PAINTED, &Value::Null)?;
        }
    }
    let mode = b.evaluate(page, MODE, &Value::Null)?;
    let zoom = b.evaluate(page, ZOOM, &Value::Null)?;
    let ctm = b.evaluate(page, CTM, &Value::Null)?;
    let viewbox = b.evaluate(page, VIEWBOX, &Value::Null)?;
    // nothing is lit in the `before` shot: the pointer starts at (0, 0), on the map, and the page lights what lies there; the zoom moves
    // it too, so the clear comes last
    b.evaluate(page, CLEAR, &Value::Null)?;
    b.evaluate(page, PAINTED, &Value::Null)?;
    let before = b.screenshot(page, &viewport())?;
    b.evaluate(page, LIGHT, &json!(key))?;
    b.evaluate(page, PAINTED, &Value::Null)?;
    let after = b.screenshot(page, &viewport())?;
    Ok(Lit {
        mode,
        zoom,
        ctm,
        viewbox,
        before,
        after,
    })
}

#[cfg(test)]
mod tests;
