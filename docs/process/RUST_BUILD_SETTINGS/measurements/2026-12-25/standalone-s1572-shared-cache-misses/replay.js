// replay.js <cargo metadata of rust/> <last line's time> <event log>... - what the shared cache could have served of the tasks' first builds had every tree's
// libraries been the same bytes for the same source: a library compile is served where an earlier first build compiled the same crate,
// profile, features and content over dependencies of the same content. A dependency whose content no line gives counts as the same, so
// the share is an upper bound; the strict share counts one known in one of the two builds alone as different. Seconds are the units' own.
const fs = require('fs')
const [meta, until, ...logs] = process.argv.slice(2)
const m = JSON.parse(fs.readFileSync(meta))
const name = new Map(m.packages.map(p => [p.id, p.name])), own = new Set(m.workspace_members.map(i => name.get(i)))
const deps = new Map(m.resolve.nodes.map(n => [name.get(n.id), n.deps.filter(d => d.dep_kinds.some(k => k.kind === null)).map(d => name.get(d.pkg)).filter(d => own.has(d))]))
const all = new Map()
const below = c => { if (!all.has(c)) { const s = new Set(); all.set(c, s); for (const d of deps.get(c) || []) { s.add(d); for (const e of below(d)) s.add(e) } } return all.get(c) }
const lines = [...new Set(logs.flatMap(f => fs.readFileSync(f, 'utf8').split('\n').filter(l => l.includes('"units"') || l.includes('"shared-build"'))))].map(l => JSON.parse(l)).filter(l => l.t <= until).sort((a, b) => a.t < b.t ? -1 : 1)
const shared = new Map(); for (const l of lines) if (l.step === 'shared-build' && l.task !== 'S1527') shared.set(l.clone + l.run, l)
const now = new Map(), cache = new Map(), rows = [], of = new Map()
for (const l of lines) {
  if (!l.units || !['build', 'check'].includes(l.step)) continue
  const at = now.get(l.clone) || new Map(); now.set(l.clone, at)
  for (const u of l.units) if (u.content) at.set(u.crate, u.content)
  const s = shared.get(l.clone + l.run); if (!s) continue
  // one row a first build, which is one run and may be several cargo calls
  const row = of.get(s) || { t: l.t, task: l.task, libs: 0, any: 0, served: 0, strict: 0, secs: 0, saved: 0, savedStrict: 0, said: s.hits + s.misses, hits: s.hits, put: [] }
  if (!of.has(s)) { of.set(s, row); rows.push(row) }
  for (const u of l.units) {
    if (!u.kind.startsWith('lib') || u.made === false) continue
    row.libs++; row.secs += u.secs || 0
    const key = [l.step, u.crate, u.profile, (u.features || []).join(), u.content || u.unit].join('|')
    const under = new Map([...below(u.crate)].map(d => [d, at.get(d)]))
    const had = cache.get(key) || []
    if (had.length) row.any++
    if (had.some(h => [...under].every(([d, c]) => !c || !h.get(d) || h.get(d) === c))) { row.served++; row.saved += u.secs || 0 }
    if (had.some(h => [...under].every(([d, c]) => h.get(d) === c))) { row.strict++; row.savedStrict += u.secs || 0 }
    row.put.push([key, under])
  }
  for (const [k, v] of row.put.splice(0)) cache.set(k, [...(cache.get(k) || []), v])
}
const sum = (r, k) => r.reduce((a, x) => a + x[k], 0), say = (w, r) => { const n = sum(r, 'libs'); console.log(`${w}: ${r.length} builds, ${n} library compiles (the cache counted ${sum(r, 'said')}, served ${sum(r, 'hits')}); an earlier build had the crate's own content ${sum(r, 'any')} (${(100 * sum(r, 'any') / n).toFixed(1)}%); and its dependencies' too ${sum(r, 'served')} (${(100 * sum(r, 'served') / n).toFixed(1)}%), strictly ${sum(r, 'strict')} (${(100 * sum(r, 'strict') / n).toFixed(1)}%); of ${sum(r, 'secs').toFixed(0)} s, ${(100 * sum(r, 'saved') / sum(r, 'secs')).toFixed(1)}%, strictly ${(100 * sum(r, 'savedStrict') / sum(r, 'secs')).toFixed(1)}%`) }
say('all', rows); const h = rows.length >> 1; say('first half', rows.slice(0, h)); say('second half', rows.slice(h))
console.log(rows.length ? `${rows[0].t} to ${rows[rows.length - 1].t}` : '')
for (const r of [...rows].sort((a, b) => b.libs - a.libs).slice(0, 8)) console.log(r.t, r.task, `libs ${r.libs} own ${r.any} served ${r.served} cache said ${r.said}`)
