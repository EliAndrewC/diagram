// The builds in which a crate was compiled again because rust/Cargo.lock, compiled into it, had changed.
// node lock.js <the event log directory> <since> [<until>]
const fs = require("fs");
const [dir, since, until = "9"] = process.argv.slice(2);
let builds = 0, all = 0, seconds = 0;
for (const f of fs.readdirSync(dir).filter((f) => f.endsWith(".jsonl")))
  for (const l of fs.readFileSync(`${dir}/${f}`, "utf8").split("\n")) {
    if (!l.includes("Cargo.lock") || !l.includes('"units"')) continue;
    let o;
    try { o = JSON.parse(l); } catch { continue; }
    if (!(o.t >= since && o.t < until)) continue;
    const units = o.units || [];
    const by = units.filter((u) => /^file .*Cargo\.lock$/.test(u.why || ""));
    if (!by.length) continue;
    // what was compiled for it: those crates, and each whose reason leads back to one of them
    const hit = new Set(by.map((u) => u.crate));
    for (let n = 0; n !== hit.size; ) {
      n = hit.size;
      for (const u of units) if (hit.has((u.why || "").replace(/^dep /, ""))) hit.add(u.crate);
    }
    const due = units.filter((u) => hit.has(u.crate));
    const secs = due.reduce((a, u) => a + (u.secs || 0), 0);
    builds++; all += due.length; seconds += secs;
    console.log(o.t, o.task || "-", (o.clone || "").split("/").pop(), o.step, [...new Set(by.map((u) => u.crate))].join(" "), `${due.length} units`, `${secs.toFixed(0)} s`);
  }
console.log(`builds ${builds}, units ${all}, ${seconds.toFixed(0)} compiler seconds`);
