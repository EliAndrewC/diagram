const fs = require('fs')
const body = fs.readFileSync(process.argv[1], 'utf8').replace('export const meta', 'const meta')
const AsyncFunction = (async () => {}).constructor
const script = new AsyncFunction('args', 'agent', 'phase', 'log', 'parallel', body)
const next = (list, or) => (list && list.length ? list.shift() : or)
const dry = async ({ args, failType, scene }) => {
  const calls = []
  let formats = 0
  // the calls in flight; `beside` names those a call was started beside
  const live = new Set()
  // as the Workflow tool's: every thunk started at once, one that throws null
  const parallel = thunks => Promise.all(thunks.map(t => t().catch(() => null)))
  const agent = async (prompt, opts) => {
    const beside = [...live]
    const id = opts.label || opts.agentType
    live.add(id)
    try {
      await new Promise(setImmediate)
      return await reply(prompt, opts, beside)
    } finally {
      live.delete(id)
    }
  }
  const reply = async (prompt, opts, beside) => {
    const lines = prompt.split('\n')
    const call = { type: opts.agentType, model: opts.model || '', label: opts.label || '', first: lines[0], second: lines[1] || '', beside, whole: prompt, prompt }
    const several = opts.schema && opts.schema.properties.parts
    if (!several || opts.agentType === failType) calls.push(call)
    if (opts.agentType === failType) throw new Error(`Agent type '${failType}' not found`)
    const as = opts.agentType === 'general-purpose' ? (lines[0].match(/^Read \.claude\/agents\/([\w-]+)\.md /) || [])[1] : opts.agentType
    if (as === 'close-out-runner') {
      // a call of several steps is recorded as a call a step, its label and its prompt that step's own
      if (several) {
        const parts = []
        for (const [, n, step, body] of prompt.matchAll(/^STEP (\d+): (.*)\n([^]*?)(?=\n\nSTEP \d+: |$(?![^]))/gm)) {
          const before = parts.length ? parts[parts.length - 1].line : ''
          if (/^Where the step before returned "BUNDLE", run nothing/.test(body) && before !== 'NONE' && !/TRIAGE=/.test(before + parts[parts.length - 1].text)) {
            parts.push({ step: Number(n), label: step, ok: true, line: 'SKIPPED', prompt: '', path: '', text: '', count: 0 })
            continue
          }
          const over = next((scene.runner || {})[step], {})
          if (over.died) return null
          if (over.leftOut) break
          calls.push({ ...call, label: `runner ${step}`, prompt: `${prompt.match(/^TREE=.*$/m)[0]}\n${body}` })
          parts.push({ step: Number(n), label: step, ok: true, line: 'NONE', prompt: 'p', path: '/t', text: 'sha', count: 0, ...over })
          if (!parts[parts.length - 1].ok) break
        }
        return { parts }
      }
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
    if (as === 'rule-check') return next(scene.rule, 'CLEAR - the rule fits')
    if (as === 'plan-review') return next(scene.review, 'CLEAR - 1 decision')
    if (as === 'spec-fidelity') return next(scene.review, 'CLEAR - 1 decision')
    return { label: opts.label, verdict: 'v', count: 0, text: 't' }
  }
  const result = await script(args, agent, () => {}, () => {}, parallel).catch(e => 'THREW ' + e)
  return { result, calls }
}
require('readline').createInterface({ input: process.stdin })
  .on('line', async l => console.log(JSON.stringify(await dry(JSON.parse(l)))))
