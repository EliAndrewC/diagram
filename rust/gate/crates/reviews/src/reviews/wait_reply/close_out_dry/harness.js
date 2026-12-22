const fs = require('fs')
const body = fs.readFileSync(process.argv[1], 'utf8').replace('export const meta', 'const meta')
const AsyncFunction = (async () => {}).constructor
const script = new AsyncFunction('args', 'agent', 'phase', 'log', body)
const next = (list, or) => (list && list.length ? list.shift() : or)
const dry = async ({ args, failType, scene }) => {
  const calls = []
  let formats = 0
  const agent = async (prompt, opts) => {
    const lines = prompt.split('\n')
    calls.push({ type: opts.agentType, model: opts.model || '', label: opts.label || '', first: lines[0], second: lines[1] || '', prompt })
    if (opts.agentType === failType) throw new Error(`Agent type '${failType}' not found`)
    const as = opts.agentType === 'general-purpose' ? (lines[0].match(/^Read \.claude\/agents\/([\w-]+)\.md /) || [])[1] : opts.agentType
    if (as === 'close-out-runner') {
      const step = (opts.label || '').replace(/^runner /, '').replace(/ \(general-purpose\)$/, '')
      const over = next((scene.runner || {})[step], {})
      return { label: opts.label, ok: true, line: 'NONE', prompt: 'p', path: '/t', text: 'sha', count: 0, ...over }
    }
    if (as === 'process-format') return { label: opts.label, verdict: 'v', count: scene.format ? next(scene.format, 0) : formats++ === 0 ? 1 : 0, text: 'process-format: X - 0 finding(s)', ...next(scene.formatted, {}) }
    if (as === 'claims-triage') return { label: opts.label, verdict: 'NONE', count: 0, text: 'NONE', ...next(scene.triage, {}) }
    if (as === 'process-drift') return { label: opts.label, verdict: 'v', count: 0, text: 'VERDICT k IN-STEP - ok', ...next(scene.drift, {}) }
    if (as === 'round-arbiter' && scene.arbiter) return { label: opts.label, ...next(scene.arbiter, {}) }
    if (as === 'verdict-apply') return { label: opts.label, verdict: 'v', count: next(scene.apply, 0), text: next(scene.applied, 't') }
    if (as === 'fix-reader') return { label: opts.label, verdict: 'v', count: 0, text: 't', ...next(scene.facts, {}) }
    if (as === 'builder') return next(scene.builder, 'STATE: handed in to the lane')
    if (as === 'spec-fidelity') return next(scene.review, 'CLEAR - 1 decision')
    return { label: opts.label, verdict: 'v', count: 0, text: 't' }
  }
  const result = await script(args, agent, () => {}, () => {}).catch(e => 'THREW ' + e)
  return { result, calls }
}
require('readline').createInterface({ input: process.stdin })
  .on('line', async l => console.log(JSON.stringify(await dry(JSON.parse(l)))))
