export const meta = {
  name: 'close-out',
  description: 'A procedure task\'s close-out, hand-in to record: format runs and apply steps under the stopping rule, the claims triage, process-drift, make procedure-close, the ledger and the figures',
  whenToUse: 'once per procedure task after its hand-in (485 T133, in place of the close-out-cycle agent): args {tree, feature, task, ident, procedure, brief_at, as? (the close-out task, in the pool tree held for it), run?, format?, fallback?, rerun? (a step or a list), filed? (code faults filed before, `<feature> T<n> <claim, by its key or in words>`), drift_ruled? (text claims an arbiter accepted before, `<trigger> <claim key> ...`)}',
  phases: [{ title: 'Format' }, { title: 'Claims' }, { title: 'Record' }],
}
// PROCESS: COORDINATOR_ONLY_ORCHESTRATES
// WHY A SCRIPT (485 T133; the GM 2026-12-16: "scripting the close-out sequence since making things mechanical is almost always a
// win"): the close-out-cycle agent's own turns were 25% of five close-outs' cost (7.4M of 29.2M weighted, 85-142 turns each,
// scratchpad closeout-cost.md) though its order is fixed. Here the order is code: each judgment is an agent call of its defined type
// returning a structured verdict, every branch a condition on that verdict, and each `make` a close-out-runner step, since a script
// reaches no shell. The Workflow guard lets this file alone dispatch these types (workflow_hooks.rs, CLOSE_OUT_TYPES).
// THE STEPS are the procedure's `## Close-out` (docs/process/procedures/process-decision-conversion.md) in its order: the task
// taken in, process-format under its stopping rule (two fix rounds, the third run's findings classed), no decision quiz (485
// T130), the process claims triage, the ident's citations judged, make procedure-close and the tick, the ledger rows, the figures,
// the records' commit, the filing. Every prompt's first line is `CLOSE-OUT <feature> <task> <ident> <step>`: the ledger's SUBJECT= takes the passes by
// it, and the figures find the run's transcripts by it - each read past the harness's own frame line above it (495 T51:
// `l7r_base::harness`, the pass log's subject and `make prompt-head`).
const A = args || {}
for (const k of ['tree', 'feature', 'task', 'ident', 'procedure', 'brief_at']) {
  if (!A[k]) throw new Error(`close-out needs args {tree, feature, task, ident, procedure, brief_at, as? (the close-out task, in the pool tree held for it), run?, format?, fallback?, rerun?, filed?}: ${k} missing`)
}
const { tree: TREE, feature: F, task: T, ident: ID } = A
// IN A BUILDER'S POOL TREE ONLY AS A CLOSE-OUT TASK (500 T62): `as` names the conversion's own close-out task, whose builder holds the
// tree. Nothing is committed, ticked or filed there (make tick and make file-staged refuse a pool tree, 500 T21): each step stages its
// work, and the builder's `make builder-done T=<as>` carries it all in one commit that ticks both tasks. A pool tree with no `as`, or
// an `as` in any other tree, is refused before anything runs: trials 13 and 14 (2026-12-21) each stopped at step 5 in a light tree.
// Read by the tree's directory name as the pool names it (`l7r_base::builder_pool`), a script reaching no registry.
const POOL_TREE = /(?:^|[/-])(?:b|light)\d+\/*$/
const AS = A.as || ''
if (AS && !/^(\d+:)?T\d+$/.test(AS)) throw new Error(`close-out: as ${AS} refused, nothing run - it is the close-out task's own id, T<n>, or <feature>:T<n> in a successor`)
const [ownT, ownF = F] = AS.split(':').reverse()
if (POOL_TREE.test(String(TREE)) !== !!AS) throw new Error(`close-out: tree ${TREE} refused, nothing run (500 T62) - ${AS ? `as ${AS} is a close-out task's own form, run in the pool tree held for it` : `a builder's pool tree closes out only as its close-out task: give as: '<that task>', or run ${F} ${T}'s in its own tree: make paperwork-tree FOR=close-out-${F}-${T}, its path as tree`}`)
const HELD = AS ? ' HELD=1' : ''
// `cmd`, a step's own commit, left out where the builder's hand-in makes the one commit
const commits = cmd => (AS ? '' : ` && ${cmd}`)
const HEAD = `CLOSE-OUT ${F} ${T} ${ID}`
// A RESUME OF A RUN THAT FILED ITS FAULTS ONE A CLAIM (494 T62): `filed` names each fault a task holds already, `<feature> T<n> <claim>`,
// so the rest alone are filed (490 T92's first stood as 490 T99). An entry in words, as a builder's report gives it, is matched by
// heldCode's judge, and one that settles nothing is named in the run's line (500 T87). It is read at the filing, never in an earlier prompt, which would
// miss the cache.
const FILED = [].concat(A.filed || []).map(entry => {
  const m = String(entry).match(/^(\d+) (T\d+) (\S.*)$/)
  if (!m) throw new Error(`close-out: filed '${entry}' is no \`<feature> T<n> <claim>\``)
  return { feature: m[1], id: m[2], key: m[3] }
})
const REPLY = {
  type: 'object',
  properties: {
    label: { type: 'string', description: 'the step label you were given' },
    verdict: { type: 'string', description: 'your reply\'s count or ruling line, exactly as your contract writes it' },
    count: { type: 'integer', description: 'process-format: its findings; process-drift: DRIFTED, MISLABELED and CANNOT-TELL; claims-triage: TOUCHES lines; verdict-apply: findings set aside, or -1 refused; fix-reader: findings completed; round-arbiter: 1 for accept, 0 otherwise' },
    text: { type: 'string', description: 'your whole reply, exactly as you would have written it' },
  },
  required: ['label', 'verdict', 'count', 'text'],
}
const RUN = {
  type: 'object',
  properties: {
    label: { type: 'string' },
    ok: { type: 'boolean', description: 'every command ran clean' },
    line: { type: 'string', description: 'the line the step names, verbatim; on a failure the first error line' },
    prompt: { type: 'string', description: 'the dispatch line or block a command printed, whole' },
    path: { type: 'string', description: 'the file or directory the step names' },
    text: { type: 'string', description: 'where asked; on a failure every line the failed command printed after that first one, verbatim' },
    count: { type: 'integer', description: 'where asked, else 0' },
  },
  required: ['label', 'ok', 'line', 'prompt', 'path', 'text', 'count'],
}
// THE FALLBACK (485 T145): a session started before an agent type's file existed has no such type - the coordinating session of
// 2026-12-15 dispatching verdict-apply got "Agent type verdict-apply not found" (2026-12-16 ~07:0xZ). Under `fallback: true` (the
// types 485 T132, T133 and 490 T68 added, NEW_TYPES) or `fallback: [<types>]`, and for the rest of the run once a typed call is refused
// as not found (the probe), each stage of such a type runs as general-purpose, its prompt opening `Read .claude/agents/<type>.md
// and act as that agent.` and the close-out's own line following it; the runner keeps its file's tier (sonnet, medium), a judgment
// runs on the session's model, and the returned line names the fallback. A null reply is no probe: it is an agent that died.
// A stand-in for a check (process-format, process-drift) owes its ledger row as the typed pass does (485 T147): the pass log
// reads that opening and logs it under the type it read, its subject the CLOSE-OUT line after it (checks/passes.rs, `logged_as`),
// so the ledger step's SUBJECT= takes it; the runner, verdict-apply and fix-reader are no checks and owe none either way.
// The builder is the session's own type, never stood in for.
const NEW_TYPES = ['close-out-runner', 'verdict-apply', 'fix-reader']
const lacks = new Set(A.fallback === true ? NEW_TYPES : Array.isArray(A.fallback) ? A.fallback : [])
if (lacks.has('builder')) throw new Error('close-out: fallback names builder, the session\'s own type: the builder is never stood in for')
const fellBack = new Set()
const standIn = (type, prompt, opts) => {
  fellBack.add(type)
  const as = `Read .claude/agents/${type}.md and act as that agent.\n${prompt}`
  const label = `${opts.label} (general-purpose)`
  if (type === 'close-out-runner') {
    return agent(as, { agentType: 'general-purpose', model: 'sonnet', effort: 'medium', label, phase: opts.phase, schema: opts.schema })
  }
  // the marker after a real line break: the Workflow guard reads it at a word boundary, which an escaped one (`\nSESSION`) hides
  const judged = `${as}
SESSION_MODEL: judges the close-out step as its defined agent`
  return agent(judged /* SESSION_MODEL: judges the close-out step as its defined agent */, { agentType: 'general-purpose', label, phase: opts.phase, schema: opts.schema })
}
const typed = async (type, prompt, opts, call) => {
  if (lacks.has(type)) return standIn(type, prompt, opts)
  try {
    return await call()
  } catch (e) {
    if (!/not found/i.test(String((e && e.message) || e))) throw e
    lacks.add(type)
    log(`close-out: agent type ${type} not found in this session - its stages run as general-purpose (485 T145)`)
    return standIn(type, prompt, opts)
  }
}
// each judgment's call names its type literally: the Workflow guard reads it from the call (a computed type is refused)
const ask = (step, body) => `${HEAD} ${step}\n${body}`
const judgeOf = (type, call) => (step, body, phase) => {
  const prompt = ask(step, body)
  const opts = { label: `${type} ${step}`, phase, schema: REPLY }
  return typed(type, prompt, opts, () => call(prompt, opts))
}
const judge = {
  'process-format': judgeOf('process-format', (p, o) => agent(p, { agentType: 'process-format', ...o })),
  'verdict-apply': judgeOf('verdict-apply', (p, o) => agent(p, { agentType: 'verdict-apply', ...o })),
  'fix-reader': judgeOf('fix-reader', (p, o) => agent(p, { agentType: 'fix-reader', ...o })),
  'claims-triage': judgeOf('claims-triage', (p, o) => agent(p, { agentType: 'claims-triage', ...o })),
  'process-drift': judgeOf('process-drift', (p, o) => agent(p, { agentType: 'process-drift', ...o })),
  'round-arbiter': judgeOf('round-arbiter', (p, o) => agent(p, { agentType: 'round-arbiter', ...o })),
}
// A JUDGE IS SENT ITS BUNDLE BY PATH, AND A REPLY THAT JUDGED NOTHING IS NO VERDICT (490 T65): the prompt is built here from the
// path the bundle step returned, never from the line the command printed - `make claims-bundle`'s ends `BUNDLE=<dir>`, a placeholder,
// and process-drift was sent that line alone on 490 T01 and T02 (2026-12-18). Both replied that no bundle was named: T02's count
// of -1 was recorded and sent to a fix round as findings, T01's 0 passed as clean. So a reply lacking the line its record command
// reads (JUDGED) is asked for once more, then stops the close-out with nothing recorded or filed, the bundle step named to rerun.
const JUDGED = {
  'process-format': /^\W*process-format: .+ finding/m,
  'claims-triage': /^(TOUCHES \S|NONE\s*$)/m,
  'process-drift': /^\s*VERDICT \S/m,
}
// the bundle file named `name` at `path`, the file itself or its directory; '' where `path` is no absolute path
const fileAt = (path, name) => {
  const p = String(path || '').trim().replace(/\/+$/, '')
  return !p.startsWith('/') ? '' : p.endsWith('.md') ? p : `${p}/${name}`
}
const dirAt = path => fileAt(path, 'x.md').replace(/\/[^/]+$/, '')
const unnamed = (step, r) => {
  stoppedStep = step
  return { stop: `${step} returned no bundle path (${r.path || 'empty'}), so no judge was dispatched` }
}
// `lacks` reads a reply for what its record command would refuse, asked for once more with it named, then left to that refusal
const judged = async (type, step, bundle, name, todo, phase, more = '', lacks = () => '') => {
  const file = fileAt(bundle.path, name)
  if (!file) return unnamed(`${step} bundle`, bundle)
  const body = `Read the bundle ${file} and ${todo}, as your contract says.${more}`
  let reply = await judge[type](step, body, phase)
  if (reply && !JUDGED[type].test(reply.text)) {
    log(`close-out: ${type} ${step} judged nothing (${reply.verdict}) - asked once more (490 T65)`)
    reply = await judge[type](step, `${body}\nASKED AGAIN: your last reply judged nothing ("${reply.verdict}"). The bundle is the file named above.`, phase)
  }
  if (!reply) return { stop: `${type} ${step} gave no reply` }
  if (!JUDGED[type].test(reply.text)) {
    stoppedStep = `${step} bundle`
    return { stop: `${type} ${step} judged nothing, asked twice: ${reply.verdict}` }
  }
  const lack = lacks(reply.text)
  if (lack) {
    log(`close-out: ${type} ${step} asked once more - ${lack}`)
    const again = await judge[type](step, `${body}\nASKED AGAIN: ${lack} Reply whole, every line.`, phase)
    if (again && JUDGED[type].test(again.text)) reply = again
  }
  return { reply }
}
// A RESUME RERUNS THE STEP THAT STOPPED (485 T157): a failed step returns ok: false, a result the Workflow tool keeps, so a resume
// (Workflow({scriptPath, resumeFromRunId}): the longest unchanged run of calls is taken from its cache) replayed T136's stop. The
// stop names the step; a resume given it as `rerun` adds a line to that step's prompt alone, so it and every call after it run
// live. A step that stops again on its rerun is named `<step> #<n>`, a prompt no earlier run sent.
// A RUN THAT STOPS TWICE NAMES BOTH (490 T77): `rerun` is one step or a list of them, each step's prompt carrying its own entry alone,
// so the resume takes the first stop's good rerun from the cache - held as one, 490 T03's second resume (2026-12-18) would have
// sent the first stop's old prompt again and replayed its refusal. The stop prints the whole list to pass.
const RERUNS = [].concat(A.rerun || []).map(entry => {
  const m = String(entry).match(/^(.*?)(?: #(\d+))?$/)
  return { entry, step: m ? m[1] : '', n: m ? Number(m[2] || 1) : 0 }
}).filter((r, i, all) => !all.some((o, j) => o.step === r.step && (o.n > r.n || (o.n === r.n && j < i)))) // a step given twice: its highest (495 T20)
const rerunAt = step => RERUNS.find(r => r.step === step)
let stoppedStep = ''
const run = async (step, body, phase) => {
  const listed = rerunAt(step)
  const again = listed ? `\nRERUN: ${listed.entry} (485 T157)` : ''
  const prompt = `${HEAD} ${step}\nTREE=${TREE}\n${body}${again}`
  const opts = { label: `runner ${step}`, phase, schema: RUN }
  const r = await typed('close-out-runner', prompt, opts, () => agent(prompt, { agentType: 'close-out-runner', ...opts }))
  stoppedStep = failed(r) ? step : ''
  return r
}
const fallbackLine = () => (fellBack.size ? `${[...fellBack].sort().join(' ')} (general-purpose)` : 'none')
const rerunLine = () => {
  if (!stoppedStep) return ''
  const listed = rerunAt(stoppedStep)
  const next = listed ? `${stoppedStep} #${listed.n + 1}` : stoppedStep
  const all = (listed ? RERUNS.map(r => (r === listed ? next : r.entry)) : [...RERUNS.map(r => r.entry), next]).map(e => `'${e}'`)
  return `; after the fix, resume with Workflow({scriptPath, resumeFromRunId}) and args rerun: ${all.length > 1 ? `[${all.join(', ')}]` : all[0]}`
}
const stopped = (n, why, last) => `close-out ${F} ${T}: STOPPED at step ${n} - ${why}; last reply ${last || 'none'}${rerunLine()}`
const failed = r => !r || !r.ok
// A STOP SAYS WHY (495 T20): a refusal's first line may end in a colon, its reasons in the reply's `text` - 490 T92's record step stopped
// on `closes out with evidence missing:` and the reasons were dug out of the run's journal. A text that is a task's id alone, or adds
// nothing to the line, is left out.
// PROCESS: GUESS
// GUESS knob: the text a stop carries, in characters - a refusal's few reasons whole, a command's long output cut.
const STOP_TEXT_MAX = 800
const said = r => {
  if (!r) return 'no reply (the agent died or was skipped)'
  const line = String(r.line || '')
  const flat = String(r.text || '').replace(/\s+/g, ' ').trim()
  const more = flat.startsWith(line) ? flat.slice(line.length).trim() : flat
  if (!failed(r) || !more || line.includes(more) || /^T\d+$/.test(more)) return line
  return `${line} ${more.length > STOP_TEXT_MAX ? `${more.slice(0, more.lastIndexOf(' ', STOP_TEXT_MAX))} ...` : more}`
}

// 0. the task taken into the tree, and the reply directory
phase('Format')
const takeCmd = `Run: cd ${TREE} && make procedure-take F=${F} T=${T} - its last line in line; its exit code alone says ok (0 is ok, whatever its words; 500 T20).\n`
const take = await run('take', `${takeCmd}Run: cd ${TREE} && scripts/gates/l7r-gate.sh layout common - its path in path.`, 'Format')
if (failed(take)) return stopped(0, said(take))
const OUT = `${take.path}/l7r-close-out`
const verdictFile = n => `${OUT}/${F}-${T}-format${n}.md`
const fixes = []

// A FILING REFUSED FOR ITS FEATURE GOES TO THE SUCCESSOR NAMED (494 T62): `make task-add` refuses a feature's 100th task and any in a
// Closed feature, naming the successor that takes it (task_add/cap.rs, closed.rs) - 490 T92's close-out (2026-12-19) stopped there,
// four faults unfiled. So the filing is made again in that successor, a step of its own, a full successor passed to its own in turn,
// and every later filing of the run goes there at once. A task's id is kept with its feature, as two features hold the same ids.
let filesIn = F
const successorOf = r => (`${r.line} ${r.text}`.match(/task-add: refused, nothing written\b.*File it in a successor\b.*?make task-add F=(\d+)/s) || [])[1]
const filing = async (step, bodyIn, phase) => {
  const tried = [filesIn]
  for (let at = step; ; at = `${step} in ${filesIn}`) {
    const r = await run(at, bodyIn(filesIn), phase)
    const into = r && failed(r) ? successorOf(r) : ''
    if (!into || tried.includes(into)) return { r, step: at }
    log(`close-out: ${at} refused, ${filesIn} taking no task - filed in its successor ${into} (494 T62)`)
    tried.push(into)
    filesIn = into
  }
}
// this close-out's task as a line of `feature` names it, and as a fix round's CLOSE_OUT= there does (builder_brief/close_out.rs)
const taskIn = feature => (feature === F ? T : `${F} ${T}`)
const closeIn = feature => (feature === F ? T : `${F}:${T}`)

// A set-aside finding the fix-reader leaves (factsRead), of a format or a drift fix round, goes to a builder: a filed task, briefed with CLOSE_OUT= (485 T129: past the scheduling policy's pick and the builder count, which refused each of 485 T66's
// three rounds, its tree held for this close-out alone - builder_brief/close_out.rs).
// THE TASK IS FILED HELD FROM THE RUN LIST (490 T62, task_add/close_out.rs): filed plain it joined the list (477 T464) and the lane's
// runner briefed it first, so this brief was refused and the close-out stopped (490 T02's, 2026-12-18). The brief lifts the hold; a
// brief refused leaves it, so the stop names the command that takes the task.
// A BRIEF REFUSED FOR A TREE WAITS FOR ONE (485 T156): the handout's memory line refused a brief while memory in use was past it
// ("no tree handed out", builder_tree/memuse.rs, retired by 477 T631; the count's and the process slots' refusals say it too), and its own words say to wait for a running compile to end and ask again - so the
// task is filed once and its brief asked again, each ask after a wait on one running compile (none running, no wait), at most BRIEF_ASKS times;
// T136's round 2 (T152) was refused so and the close-out stopped, the session briefing it by hand. Any other refusal stops.
// A ROUND IS FILED ONCE (490 T77): a filing whose brief is refused stops at its brief, so the resume keeps the filing's cached reply, the
// task's id in it, and asks that task's brief alone; named at the filing, the rerun filed 490 T03's round twice (T71, then T73).
// PROCESS: GUESS
// GUESS knob: the asks of a brief refused for a tree - each waits up to 170 s on a compile, so about half an hour at most.
const BRIEF_ASKS = 10
const NO_TREE = /no tree handed out/
// THE FIX ROUND'S PLAN REVIEW IS THE SCRIPT'S STAGE (485 T156): a builder sent by an agent call has no Agent tool, so it cannot dispatch
// its own plan review (485 T154, T137's round 1, stopped there and the close-out with it). It works to its plan section and stops,
// returning the review's dispatch and its commit's subject; the script runs the review (spec-fidelity, which records its own
// verdict, `make plan-verdict`) and, CLEAR, the hand-in by a runner. One round: a BLOCKED stops for the session, which owns the
// plan's second round and its cap (review_round_hooks.rs, read on an Agent dispatch, which a script's call is not).
const insideOf = feature => `THE CLOSE-OUT WORKFLOW SENT YOU (485 T156): you have no Agent tool, so the close-out runs your plan review and your hand-in. Work to your plan section and \`make decide\`, run \`make plan-delta F=${feature}\`, write your report (COMMIT: handed in by the close-out) and end, your final message STOP_OK="the close-out workflow dispatches the plan review (485 T156)" and then exactly:
PLAN REVIEW OWED
MSG: <your commit's subject, no double quote>
GUARD: <only where you changed a guard file: the guard-edit reason the hand-in's GUARD= takes, no double quote; else leave the line out>
DISPATCH:
<the review dispatch make plan-delta printed, whole>
Where plan-delta owes no review, hand in yourself as your brief says.`
// THE HAND-IN CARRIES THE GUARD REASON (490 T77): `make builder-done` refuses a guard file's change with no GUARD=, and 490 T73's reason
// stood in its report alone, so the round stopped at its hand-in. The builder returns it as its GUARD: line, read before its DISPATCH.
// Both its lines go into a shell's double quotes, so what would end or run something inside them is cut.
const quotable = s => s.replace(/[`"$\\]/g, '').trim()
// A VERDICT'S WORDS GO INTO A TASK LINE WITH NO REQUIREMENT ID (495 T84): spec-lint reads `FR-404` on a task line as one the feature's
// spec must define, so 495 T77's close-out stopped at a fault that quoted a made-up one as its example. It is written `FR 404`.
const fileable = s => quotable(s).replace(/\b(FR|SC)-(?=\d{3})/g, '$1 ')
const builderRound = async (step, verdict, what, title = what) => {
  // a close-out task's round is worked in its own tree, its work the task's own (500 T62)
  if (AS) {
    const b = await agent(`BUILDER-BRIEF ${ownF} ${ownT} KIND=fix JOBS=1 TREE=${TREE}\nBUILDER_BRIEF_OK: close-out fix round in the close-out task's held tree\nWork in ${TREE} as the ${step} of ${F} ${T}'s close-out: fix ${what} of ${verdict}, read the source notes (${take.path}/l7r-handoffs/${F}-${T}-sources.md) first and append the round to them, stage your edits, commit nothing and run no make builder-done. End with one line: \`staged\`, or what stopped you.`, { agentType: 'builder', label: `builder ${step}`, phase: 'Format' })
    if (!b || !/\bstaged\b/i.test(b)) return { stop: `${step}'s builder: ${b ? b.split('\n')[0] : 'no reply'}` }
    fixes.push(`${ownF} ${ownT} ${step}`)
    return {}
  }
  const file = await filing(`${step} file`, f => `Run: cd ${TREE} && make task-add F=${f} KIND=docs/tooling CLOSE_OUT=${closeIn(f)} TITLE="${ID} ${step} of ${taskIn(f)}: ${verdict}, ${fileable(title)}"\nThen, with the id it printed as <FIX>: cd ${TREE} && make builder-brief T=<FIX> F=${f} KIND=fix CLOSE_OUT=${closeIn(f)}\nReturn the id in line, the printed block whole in prompt; a refused brief: ok false, its first line in line and the id in text.`, 'Format')
  let filed = file.r
  // the feature the round is filed in, and its task
  const home = filesIn
  const id = filed && (filed.ok ? filed.line : (String(filed.text).match(/^\s*(T\d+)\b/) || [])[1])
  const brief = `make builder-brief T=${id} F=${home} KIND=fix CLOSE_OUT=${closeIn(home)}`
  const asksBrief = ask => id && failed(filed) && (NO_TREE.test(filed.line) || (ask === 1 && rerunAt(`${step} brief`)))
  for (let ask = 1; asksBrief(ask) && ask <= BRIEF_ASKS; ask++) {
    log(`close-out: ${step}'s brief of ${id} was refused (${filed.line}) - asked again, ${ask} of ${BRIEF_ASKS} (485 T156, 490 T77)`)
    filed = await run(`${step} brief`, `Run: cd ${TREE} && { pid=$(pidof -s rustc cargo) && timeout 170 tail --pid=$pid -f /dev/null; ${brief}; }\nReturn ${id} in line, the printed block whole in prompt; a refused brief: ok false and its first line.`, 'Format')
  }
  const takes = id ? `; ${id} is held from the run list: ${brief} takes it` : ''
  if (failed(filed) && id) stoppedStep = `${step} brief`
  if (failed(filed)) return { stop: `${step} ${filed ? filed.line : ''}, its brief refused or filing failed: ${said(filed)}${takes}` }
  const fix = filed.line
  fixes.push(`${home} ${fix}`)
  const tree = (filed.prompt.match(/^BUILDER-BRIEF .*\bTREE=(\S+)/m) || [])[1] || ''
  const block = `${filed.prompt}\nThe verdict to fix, verbatim: ${verdict} - ${what}; read the source notes (${take.path}/l7r-handoffs/${F}-${T}-sources.md) first.\n${insideOf(home)}`
  const b = await agent(block, { agentType: 'builder', label: `builder ${step}`, phase: 'Format' })
  const owed = b && /^PLAN REVIEW OWED$/m.test(b)
  if (!b || (!/handed in/i.test(b) && !owed)) return { stop: `${step}'s builder: ${b ? b.split('\n')[0] : 'no reply'}` }
  if (owed) {
    const [head, after] = b.split(/^DISPATCH:[ \t]*$/m)
    const lineOf = name => quotable((head.match(new RegExp(`^${name}: (.+)$`, 'm')) || [])[1] || '')
    const msg = lineOf('MSG')
    const guard = lineOf('GUARD').replace(/^none\b.*$/i, '')
    const dispatch = (after || '').trim()
    if (!msg || !dispatch || !tree) return { stop: `${step}'s builder: PLAN REVIEW OWED without its MSG:, DISPATCH: or the brief's TREE=` }
    const review = await agent(dispatch, { agentType: 'spec-fidelity', label: `plan review ${step}`, phase: 'Format' })
    const verdictLine = review ? (review.match(/^\W*(CLEAR|BLOCKED)\b.*$/m) || [''])[0] : ''
    if (!/^\W*CLEAR\b/.test(verdictLine)) return { stop: `${step}'s plan review: ${verdictLine || (review ? review.split('\n')[0] : 'no reply')}` }
    const h = await run(`${step} hand-in`, `Run: cd ${tree} && make builder-done T=${fix} F=${home} MSG="${msg}"${guard ? ` GUARD="${guard}"` : ''}\nReturn its line opening "handed in" in line.`, 'Format')
    if (failed(h)) return { stop: `${step}'s hand-in: ${said(h)}` }
  }
  const t = await run(`${step} take`, `Run: cd ${TREE} && make procedure-take F=${home} T=${fix}\nIts exit code alone says ok: 0 is ok, whatever its words (500 T20).`, 'Format')
  if (failed(t)) return { stop: said(t) }
  return {}
}

// What verdict-apply set aside, `n` findings in `items`. A SIZE ALONE OWES NONE (490 T65): a terse_card whose every named cut is made
// and whose card is still over the size has no fix left that the verdict names - 490 T02's round 2 filed a builder for a card 240 bytes over - so
// the next process-format run reads the card as it stands. The item is read in the words verdict-apply.md sets. A list whose items
// are not `count` many is not understood, so its line stands whole. The filed title names each rule and file, never a
// reason, whose backticks a shell would run.
const SIZE_ALONE = /^terse_card at [^(]*\(every cut its FIX names is made\b.*?\b\d[\d,.]* ?(bytes|KB)\b/is
const asides = (ap, step) => {
  const items = (ap.text.split(/;\s*set aside:\s*/)[1] || '').split(/(?<=\)),\s+(?=\w+ at )/).map(i => i.trim()).filter(Boolean)
  if (items.length !== ap.count) return { n: ap.count, items: [ap.verdict] }
  const owed = items.filter(i => !SIZE_ALONE.test(i))
  if (owed.length < items.length) log(`close-out: ${step} - a card's size alone is left, no builder owed for it (490 T65)`)
  return { n: owed.length, items: owed }
}

// A FACT THAT STANDS IN THE CODE IS READ, NOT BUILT (490 T68): verdict-apply reads no source, so a FIX whose fact stands in the code
// was set aside to a whole builder (490 T61: 2.2M tokens, 9.7 min for trial 2's). Trial 3's six such findings were settled by
// reading the facts once and giving verdict-apply the same findings with each FIX completed: 6 applied, 0 set aside, 62 s, about
// 37k tokens. So the set-aside findings go to the fix-reader once, the verdict it completes to verdict-apply once more, and a
// builder gets only what is left: what the reader could not settle or what changes code (its LEFT lines), and what the second
// apply set aside. A reply that does not account for every finding is not trusted: all of them go to the builder, as before.
const factsRead = async (set, step, file, round) => {
  const r = await judge['fix-reader'](`facts${round}`, `TREE=${TREE} IDENT=${ID} VERDICT=${file}\nSET ASIDE (${set.n}): ${set.items.join(', ')}`, 'Format')
  const text = r ? r.text : ''
  const items = (text.match(/^LEFT: .+$/gm) || []).map(l => l.slice('LEFT: '.length).trim())
  const completed = (text.match(/^\s*\w+: BROKEN\b/gm) || []).length
  if (completed + items.length !== set.n) {
    log(`close-out: ${step} - the fix-reader accounted for ${completed + items.length} of ${set.n} findings, all sent to a builder (490 T68)`)
    return { items: set.items }
  }
  if (!completed) return { items }
  const facts = `${OUT}/${F}-${T}-facts${round}.md`
  const w = await run(`facts${round} verdict`, `Write this text to ${facts}, verbatim:\n<<<TEXT\n${text.replace(/^LEFT: .*$/gm, '').trim()}\nTEXT>>>`, 'Format')
  if (failed(w)) return { stop: said(w) }
  const ap = await judge['verdict-apply'](`apply${round} facts`, `TREE=${TREE} FEATURE=${F} TASK=${T} ROUND=${round} IDENT=${ID} VERDICT=${facts}${HELD}`, 'Format')
  if (!ap) return { stop: `verdict-apply on ${facts} gave no reply` }
  if (ap.count < 0) items.push(`every finding of ${facts} (verdict-apply refused: ${ap.verdict})`)
  if (ap.count > 0) items.push(...asides(ap, step).items)
  return { items, facts }
}

// A verdict-apply reply carried through: nothing left, or what it set aside read once and a builder for the rest.
const applied = async (ap, step, file, round) => {
  if (ap.count === 0) return {}
  if (ap.count < 0) return builderRound(step, file, `every BROKEN finding (verdict-apply refused: ${ap.verdict})`)
  const set = asides(ap, step)
  if (!set.n) return {}
  const left = await factsRead(set, step, file, round)
  if (left.stop || !left.items.length) return left
  const lead = 'the findings verdict-apply set aside: '
  const read = left.facts ? ` (the FIXes completed from the code: ${left.facts})` : ''
  return builderRound(step, file, `${lead}${left.items.join(', ')}${read}`, `${lead}${left.items.map(i => i.split(' (')[0]).join(', ')}`)
}

// The round arbiter on findings past the stopping rule; its ruling file is the record's evidence. The file holds the reply's one
// JSON object alone (485 T163): the agent records its ruling itself and its reply goes on after the object (`Recorded: make
// arbiter-ruled ...`, 485 T137's), and make procedure-close reads a FORMAT= ruling only as JSON whole - else its text whole.
const rulingOf = text => {
  const parses = s => { try { const v = JSON.parse(s); return v && typeof v === 'object' && v.ruling ? s : '' } catch (e) { return '' } }
  return parses(text.trim()) || text.split('\n').map(l => parses(l.trim())).find(Boolean) || text
}
const arbiter = async (subject, why, phaseName) => {
  const ask = await run(`${subject} ask`, `Run: cd ${TREE} && make arbiter-ask SUBJECT=${subject} WHY="${F} ${T}'s close-out: ${quotable(why)}" F=${F}\nReturn the MANIFEST's path it printed in path, the trigger id in line.`, phaseName)
  if (failed(ask)) return { stop: said(ask) }
  const manifest = fileAt(ask.path, 'MANIFEST.md')
  if (!manifest) return unnamed(`${subject} ask`, ask)
  const r = await judge['round-arbiter'](subject, `Read the bundle ${manifest} and rule on ${ask.line}, as your contract says.`, phaseName)
  if (!r) return { stop: 'the round arbiter gave no reply' }
  const file = `${OUT}/${F}-${T}-${subject}-ruling.md`
  const w = await run(`${subject} ruling`, `Write this text to ${file}, verbatim:\n<<<TEXT\n${rulingOf(r.text)}\nTEXT>>>`, phaseName)
  if (failed(w)) return { stop: said(w) }
  return { accept: r.count === 1, trigger: ask.line, file, verdict: r.verdict }
}

// The findings of run `step`'s verdict `file` sorted by the diff in its bundle `b` (third_run_classed): the new ground written as a
// verdict of its own, which the closing run follows (495 T22), so one is written with no finding too; the old ones returned.
const newOf = step => `${OUT}/${F}-${T}-${step}-new.md`
const sorted = (step, file, b) => run(`${step} sort`, `Sort the findings of ${file} as your file says, by the diff in its bundle ${fileAt(b.path, `${ID}.md`)}. Write the NEW GROUND findings as a verdict to ${newOf(step)}, also where there are none: its BUNDLE line, its count line \`process-format: ${ID} - <n> finding(s)\`, then those blocks verbatim. Return the new-ground count in count, that file in path, and the OLD findings in text, each as \`<rule> at <file>: "<words>" (first seen in run <n>)\`.`, 'Format')

// 1. process-format under its stopping rule: runs 1 and 2 each followed by a fix round, the third run's findings classed.
// Runs 2 and 3 are bundled with PREVIOUS= the last run's verdict (485 T131): the diff since and its BROKEN items alone judged.
let format = null
let ruled = String(A.drift_ruled || '').trim().split(/\s+/)[0]
let formatRuled = ''
// THE TEXT CLAIMS AN ARBITER ACCEPTED (523 T42), by key: a ruling binds and make arbiter-ask takes one ask a trigger, so a claim left
// standing by it is not put again by the pass after the closing run, nor by a run started anew after a stop, which is given
// `drift_ruled: '<the trigger> <claim key> ...'`. 522 T99 stopped at step 4 on the second ask, 47 agents in, and could not record.
const [driftTrigger = '', ...driftKeys] = String(A.drift_ruled || '').split(/\s+/).filter(Boolean)
const acceptedText = new Set(driftKeys)
let driftAsked = !!driftTrigger
// an accept's ruling file: FORMAT= where procedure-close holds run 3's or the closing run's findings old (485 T163)
let formatRuling = ''
// a resume: `run` the run to start at, or `format` a verdict or ruling already settled (a `continue` ruling whose fixes are made)
let runNo = A.format ? 4 : Number(A.run || 1)
let classed = false
for (; runNo <= 3; runNo++) {
  const b = await run(`format${runNo} bundle`, `Run: cd ${TREE} && make process-format-bundle IDENTS=${ID}${runNo > 1 ? ` PREVIOUS=${verdictFile(runNo - 1)}` : ''}\nReturn the bundle's directory in path.`, 'Format')
  if (failed(b)) return stopped(1, said(b))
  const fv = await judged('process-format', `format${runNo}`, b, `${ID}.md`, 'rule the ident in it', 'Format')
  if (fv.stop) return stopped(1, fv.stop)
  const v = fv.reply
  const file = verdictFile(runNo)
  const w = await run(`format${runNo} verdict`, `Write this text to ${file}, verbatim:\n<<<TEXT\n${v.text}\nTEXT>>>`, 'Format')
  if (failed(w)) return stopped(1, said(w))
  if (v.count === 0) { format = file; break }
  if (runNo < 3) {
    const ap = await judge['verdict-apply'](`apply${runNo}`, `TREE=${TREE} FEATURE=${F} TASK=${T} ROUND=${runNo} IDENT=${ID} VERDICT=${file}${HELD}`, 'Format')
    if (!ap) return stopped(1, `verdict-apply round ${runNo} gave no reply`, file)
    const br = await applied(ap, `process-format fix round ${runNo}`, file, runNo)
    if (br.stop) return stopped(1, br.stop, file)
    continue
  }
  // the third run: new ground fixed with no further run (new_ground_fixed), old text to the arbiter (old_text_to_arbiter), sorted by
  // its own bundle's diff, the text since run 2 (490 T68)
  const sort = await sorted('format3', file, b)
  if (failed(sort)) return stopped(1, said(sort), file)
  if (sort.count > 0) {
    const ap = await judge['verdict-apply']('apply3', `TREE=${TREE} FEATURE=${F} TASK=${T} ROUND=3 IDENT=${ID} VERDICT=${sort.path}${HELD}`, 'Format')
    if (!ap) return stopped(1, 'verdict-apply round 3 gave no reply', sort.path)
    const br = await applied(ap, 'process-format new ground', sort.path, 3)
    if (br.stop) return stopped(1, br.stop, sort.path)
  }
  if (sort.text.trim()) {
    const ar = await arbiter(`${ID}-format`, sort.text.trim(), 'Format')
    if (ar.stop) return stopped(1, ar.stop, file)
    if (!ar.accept) return stopped(1, `the arbiter ruled ${ar.verdict} on the format findings: the session makes its fixes and runs close-out again with format: '${ar.file}'`, ar.file)
    // 485 T163: procedure-close takes run 3's verdict with RULED= the accept's trigger (485 T137, closed by hand so), and the
    // ruling itself where it reads a finding as text an earlier run saw
    format = file
    formatRuling = ar.file
    ruled = ar.trigger
    formatRuled = ar.trigger
  } else {
    format = file
  }
  classed = true
  break
}
if (A.format) format = A.format
if (!format) return stopped(1, `no format run passed (run ${runNo})`)

// A DRIFTED CLAIM WHOSE FIX IS CODE IS A TASK OF ITS OWN (490 T80): 490 T73 fixed two guard faults inside trial 3's close-out, 86 of its
// 140 active minutes (about 79 of them on checks) and 6.2 of its 11.5 M tokens, and its new code drifted again (T78). So the
// `fix: code` claims are filed as ordinary tasks, one a source file (fileCode), with no close-out's hold, and settled for this close, their task named in the
// ident's history.md (why.md holds no task id, process-format.md's why_no_ids); the fix round changes no code. A fault whose effect opens `a wrong write passes` is filed DETECTION=1, ranked first after an owed repair.
// The second pass marks what was filed `known (<feature> T<n>)`, which settles it; a code fault new there is filed and named
// with no third pass, and the text claims left go to the arbiter.
// THE TEXT'S ROUND IS NO BUILDER'S (490 T91): 490 T81's fix round (T84) and naming round (T88) were each a task with its builder, 17.3 and
// 5.0 minutes, 1.52M and 1.13M tokens, for a few lines of the ident's text. So a claim whose fix is the text is written as a verdict
// verdict-apply takes (`process_drift`, its FIX the judge's note), what it sets aside read once by the fix-reader, and a runner
// step appends the filed faults to history.md; a builder gets only what those leave, and a MISLABELED citation, which stands outside
// the directory. A finding whose effect is `none` is listed in the run's line, applied nowhere and put to no arbiter, and no
// second pass runs for it; where its fix is code it is filed and named all the same.
// WHICH OF THE TWO THE OLD DECISION SUPPORTS (500 T98): the text a conversion's claims are held against was written by that conversion,
// so a difference alone names no side - 500 T60's close-out filed as faults of `tmp.rs` three behaviors its header states as chosen
// (451 T158), and wrote into history.md that the text stood. So a conversion's drift bundle is given the old decision.md and history.md
// (`OLD=`), and a `fix: code` names what decided it (`decided: `), which make claims-checked asks too; the rest is the text's to mend.
const CONVERSION = A.procedure === 'process-decision-conversion'
const ungrounded = text => {
  const keys = driftOwed(text).code.filter(c => !/\bdecided: \S/.test(c.note) && !c.note.startsWith('known (')).map(c => c.key)
  return CONVERSION && keys.length ? `a \`fix: code\` of a conversion names \`decided: <the words of the old decision, or of a recorded ruling>\`, and is \`fix: claim\` where none supports it: ${keys.join(', ')}.` : ''
}
const NO_EFFECT = /\beffect: none(?=\s*(?:[(.;,]|$))/i
const listed = []
const WRONG_WRITE = /\beffect: a wrong write passes\b/i
const filedCode = []
const refOf = c => `${c.feature} ${c.id}`
const driftMore = () => {
  const old = CONVERSION ? ` ${ID} was converted: read its old decision and history first and rule by "A conversion's bundle".` : ''
  const opens = old + ' Where the effect of a `fix: code` claim is that a guard or tool lets through a write the decision forbids, write it `effect: a wrong write passes`, then how.' +
    ` End every \`fix: code\` note with \`; reopens: \` and one clause of ${CLAUSE_MAX} characters at most: the event, particular to that rule of the decision, that would show its words wrong and the code right - never the fix, nor a line that would stand in another decision.`
  if (!filedCode.length) return opens
  const list = filedCode.map(c => `${c.key} (${refOf(c)})`).join(', ')
  return `${opens} Faults of the code already filed as tasks: ${list}. A claim that disagrees only as filed is DRIFTED, its note opening \`known (<the feature and task named beside it>):\`; any other fault of it is judged as new.`
}
// WHAT WOULD REOPEN THE CHOICE IS THE JUDGE'S TO SAY (500 T99): it alone holds the decision and the fault together. Its `reopens:` clause
// is taken off the note here, for the history entry's Reopens; the task filed and the text's fix hold the note without it.
const REOPENS = /;\s*reopens:\s*(.*?)\s*(?=;\s*(?:decided|effect|fix):|$)/
const driftOwed = text => {
  const found = [...text.matchAll(/^\s*VERDICT (\S.*?) (DRIFTED|MISLABELED|CANNOT-TELL) - (.*)$/gm)].map(m => ({
    key: m[1], verdict: m[2], note: m[3].replace(REOPENS, ''), reopens: (m[3].match(REOPENS) || [])[1] || '',
  }))
  const left = found.filter(c => !filedCode.some(k => c.note.startsWith(`known (${refOf(k)})`)))
  const isCode = c => c.verdict === 'DRIFTED' && c.note.includes('fix: code') && !c.note.includes('fix: claim')
  const none = left.filter(c => c.verdict === 'DRIFTED' && NO_EFFECT.test(c.note))
  return { code: left.filter(isCode), text: left.filter(c => !isCode(c) && !none.includes(c)), none }
}
// A FAULT AN OPEN TASK HOLDS IS NOT FILED AGAIN (500 T87): the first two conversions closed filed 500 T77 beside T65 and 500 T82 and T83
// beside T68, each a fault their own builder had filed, though `filed` named both tasks, its words matching no claim's key. So the open
// tasks the conversion's builder filed (its report's `filed: T<n>`), those `filed` names and those whose line says the task found them
// are written to one file, and the fix-reader answers for each code claim whether one of them holds it; a held claim is settled by that
// task as a filed one is. The conversion and its close-out, `[procedure: ...]` lines, hold no fault. None open, nothing is asked.
const heldBy = []
const openTasks = pass => {
  const file = `${OUT}/${F}-${T}-held${pass}.md`
  const given = [...new Set(FILED.map(f => `"${f.feature} ${f.id}"`))].join(' ')
  const reported = `grep -oiE "\\bfiled(:| as) ([0-9]+ )?T[0-9]+" ${take.path}/l7r-reports/${F}-${T}.md 2>/dev/null | sed -E "s/^.*(:| as) //; s/^T/${F} T/"`
  const linesOf = (feature, pattern) => `grep -rhE "^- \\[ \\] ${pattern}" specs/${feature}-*/tasks.md specs/${feature}-*/tasks 2>/dev/null | sed "s/^- \\[ \\]/${feature}/"`
  const all = `{ { ${given ? `printf "%s\\n" ${given}; ` : ''}${reported}; } | while read -r f t; do ${linesOf('$f', '$t\\b')}; done; ${linesOf(F, `T.*\\b(by|in) (${F} )?${T}\\b`)}; }`
  const body = `Run: cd ${TREE} && ${all} | grep -vF "[procedure: " | sort -u > ${file}; if [ -s ${file} ]; then awk '{print $1, $2}' ${file} | paste -sd,; else echo NONE; fi\nReturn its last line in line.`
  return { file, step: `drift${pass} open tasks`, body }
}
const heldCode = async (pass, claims) => {
  if (!claims.length) return { free: [] }
  const { file, step, body } = openTasks(pass)
  const found = await run(step, body, 'Claims')
  if (failed(found)) return { stop: said(found) }
  const open = [...found.line.matchAll(/\b(\d+ T\d+)\b/g)].map(m => m[1])
  if (!open.length) return { free: claims }
  const words = FILED.map(f => `\n- ${f.feature} ${f.id}: ${f.key}`).join('')
  const asked = `HELD FAULTS TREE=${TREE} IDENT=${ID} TASKS=${file}\nSay of each claim whether an open task in TASKS holds its fault, as your contract's "Held faults" says.${words && `\nNamed as filed before, in the session's words:${words}`}\nCLAIMS (${claims.length}):\n${claims.map((c, i) => `${i + 1}. ${c.key} - ${c.note}`).join('\n')}`
  // each claim's answer: its task, '' for none, null where the reply gave none that can be used, so nothing is filed on a guess
  const answersOf = reply => claims.map((_, i) => {
    const m = String(reply ? reply.text : '').match(new RegExp(`^\\s*${i + 1}\\. (?:NOT HELD\\b|HELD (\\d+ T\\d+)\\b)`, 'm'))
    return !m ? null : !m[1] ? '' : open.includes(m[1]) ? m[1] : null
  })
  let by = answersOf(await judge['fix-reader'](`held${pass}`, asked, 'Claims'))
  if (by.includes(null)) by = answersOf(await judge['fix-reader'](`held${pass}`, `${asked}\nASKED AGAIN: your last reply gave some claim no line of its number, or a task that is not in TASKS.`, 'Claims'))
  if (by.includes(null)) {
    stoppedStep = step
    return { stop: `fix-reader held${pass} left a code claim unanswered, asked twice, so none was filed` }
  }
  claims.forEach((c, i) => {
    if (!by[i]) return
    const [feature, id] = by[i].split(' ')
    filedCode.push({ key: c.key, feature, id, note: c.note, reopens: c.reopens })
    heldBy.push(`${c.key} (${by[i]})`)
  })
  return { free: claims.filter((_, i) => !by[i]) }
}
// the entries of `filed` whose task settled no claim, each named in the run's line: a wrong claim or task given is seen there
const unmatched = () => FILED.filter(f => !filedCode.some(c => refOf(c) === refOf(f))).map(f => `${refOf(f)} ${f.key}`).join('; ') || 'none'
// The code claims filed, ONE TASK A SOURCE FILE (494 T62; the GM 2026-12-06: small fixes sharing a file fold into one task), each fault
// its own numbered item, DETECTION=1 where any lets a wrong write through: 490 T92's five faults of one file were five tasks. One step
// a task, so a resume past a refused filing files none twice. Every filing answers the rank `make task-add` asks a fix (501 T23):
// DETECTION=1, or BLOCKING=0 - with neither it is refused and the close-out stops (500 T42). No word of the GM calls one a priority,
// so each says PRIORITY=no (511 T22). A question task-add adds is held against
// every filing this script makes by task_add's `tests/close_out_filings.rs`.
const fileCode = async (pass, code) => {
  const before = c => FILED.find(f => f.key === c.key)
  for (const c of code.filter(before)) filedCode.push({ ...before(c), note: c.note, reopens: c.reopens })
  const held = await heldCode(pass, code.filter(c => !before(c)))
  if (held.stop) return held
  const files = new Map()
  for (const c of held.free) {
    const file = c.key.split('::')[0]
    files.set(file, [...(files.get(file) || []), c])
  }
  for (const [i, faults] of [...files.values()].entries()) {
    const rank = faults.some(c => WRONG_WRITE.test(c.note)) ? ' DETECTION=1' : ' BLOCKING=0'
    const items = faults.map((c, n) => `${faults.length > 1 ? `(${n + 1}) ` : ''}${fileable(c.key)} - ${fileable(c.note)}`).join('; ')
    const { r, step } = await filing(`drift${pass} code ${i + 1} file`, f => `Run: cd ${TREE} && make task-add F=${f} KIND=local/tooling${rank} PRIORITY=no TITLE="${ID}: the code disagrees with the decision's text, which stands (process-drift in ${taskIn(f)}'s close-out): ${items}"\nReturn the id it printed in line.`, 'Claims')
    const id = !failed(r) && (r.line.match(/\bT\d+\b/) || [])[0]
    if (!id) {
      stoppedStep = step
      return { stop: `${step} filed no task: ${said(r)}` }
    }
    filedCode.push(...faults.map(c => ({ key: c.key, feature: filesIn, id, note: c.note, reopens: c.reopens })))
  }
  return {}
}
// the delta's base is HEAD's merge base with staging, as a filing's is (delta_base::unchecked, 511 T09): what stands there was checked at its own
// hand-in, and main lacked 1,847 commits on 2026-12-23 (511 T27). In a subshell, so no later hand-in reads it; empty with no staging: main's.
// ONE RULE FOR A RED (500 T46): the ident's directory, a citation of it and a file changed here stop the step; any other red is printed as passed
// over. Trial 15 (500 T33, 2026-12-21) stopped at its naming on an uncited setting of another crate that `staging` held red, which
// verdict-apply had passed over twice. Between the rounds `--of` reads what an edit of a few lines can move; the whole tree is judged
// once, by the same rule, at the filing (`--of-whole`).
const idents = mode => `scripts/gates/l7r-gate.sh check process-idents ${mode} ${ID} .`
const based = checks => `( export L7R_DELTA_BASE="$(git merge-base HEAD refs/heads/staging)"; ${checks} )`
const CHECKED = `make process-refs IDENT=${ID} && ${based(`${idents('--of')} && scripts/gates/l7r-gate.sh check house-style-delta . && scripts/gates/l7r-gate.sh check md-size`)}`
// the claims whose fix is the text: verdict-apply's, then the fix-reader's, then a builder's for what is left
const driftText = async (pass, dfile, text) => {
  const left = text.filter(c => c.verdict === 'MISLABELED').map(c => `${c.key} (MISLABELED: its citation comment)`)
  const inText = text.filter(c => c.verdict !== 'MISLABELED')
  const step = 'process-drift fix round'
  if (inText.length) {
    const file = `${OUT}/${F}-${T}-drift${pass}-text.md`
    const blocks = inText.map(c => `process_drift: BROKEN\nAT: docs/process/${ID}/CLAUDE.md\nWHY: process-drift ruled ${c.key} ${c.verdict}.\nFIX: ${c.note}`)
    const w = await run(`drift${pass} text verdict`, `Write this text to ${file}, verbatim:\n<<<TEXT\nBUNDLE: ${dfile}\nprocess-format: ${ID} - ${blocks.length} finding(s)\n\n${blocks.join('\n\n')}\nTEXT>>>`, 'Claims')
    if (failed(w)) return { stop: said(w) }
    const ap = await judge['verdict-apply'](`applydrift${pass}`, `TREE=${TREE} FEATURE=${F} TASK=${T} ROUND=drift${pass} IDENT=${ID} VERDICT=${file}${HELD}`, 'Claims')
    if (!ap) return { stop: `verdict-apply on ${file} gave no reply` }
    if (ap.count < 0) left.push(`every finding of ${file} (verdict-apply refused: ${ap.verdict})`)
    const set = ap.count > 0 ? asides(ap, step) : { n: 0 }
    if (set.n) {
      const read = await factsRead(set, step, file, `drift${pass}`)
      if (read.stop) return read
      left.push(...read.items)
    }
  }
  if (!left.length) return {}
  const rule = `CHANGE NO CODE (490 T80): edit docs/process/${ID}/ and \`PROCESS:\` citation comment lines alone, and run no tests. In place of your brief's CHECKS line: ${CHECKED}; make builder-checks only where a crate's citation comment changed (it runs the format alone). A claim that proves to be the code's fault${CONVERSION ? ' (the old decision.md, or a recorded ruling, decides what the code does not do; a behavior the code states as chosen is no fault)' : ''}: make task-add F=${filesIn} KIND=local/tooling BLOCKING=0 PRIORITY=no TITLE="<it>" (refused at the cap or as Closed: in the successor the refusal names), the faults of one source file one task, with DETECTION=1 in place of BLOCKING=0 where one lets a wrong write through, then named by its feature and id in docs/process/${ID}/history.md (the text stands, the code is to follow: the task in its Taken, its Reopens what would overturn that choice, never the fix)`
  return builderRound(step, dfile, `the claims whose fix is the text, as left by verdict-apply: ${left.join(', ')}. ${rule}`, left.map(i => i.split(' (')[0]).join(', '))
}
// THE ENTRY HOLDS THE FORMAT ITS DECISION PASSED (495 T20): it is written after process-format's three runs, and the closing run
// reads it once (495 T22). 490 T92's pasted each claim's note whole, a bullet of over 3,000 bytes with an escape outside backticks, which
// check process-idents refused; it had no Rejected, and its Reopens was the fix, which decisions_weighed rules BROKEN. So a claim is one sentence, its
// symbol and its fault's first clause; the Rejected says what the faults do; the Reopens is what would overturn the choice.
// THE REOPENS IS MADE FROM THE FAULTS (500 T99): the one line every entry held, a fault "that cannot be mended without refusing correct
// work", said nothing of a decision that refuses nothing, and the closing run ruled it BROKEN (500 T50, T60). It is each judge's `reopens:`
// clause with its task; a note with none (a reply saved before the ask) gives what its own fault does, or its place in the code.
// PROCESS: GUESS
// GUESS knob: a clause's longest, in characters - 490 T92's five read whole in it, each under two lines of a history file.
const CLAUSE_MAX = 220
// `text` with each span in backticks or quotes blanked, its length kept, so that no cut is made inside one
const blanked = text => text.replace(/`[^`]*`|"[^"]*"/g, span => 'x'.repeat(span.length))
// the first clause of a judge's note: its asides in parentheses out, ended at its `; `, sentence or `, where` (the decision's words it is
// held against), then at the last comma or colon that fits, else at a word; '' where nothing fits. Escapes and tags go in backticks.
const clauseOf = note => {
  let text = (note.split('`').length % 2 ? note : note.replace(/`/g, '')).trim()
  for (let m; (m = blanked(text).match(/ \([^()]*\)/)); ) text = text.slice(0, m.index) + text.slice(m.index + m[0].length)
  const end = blanked(text).search(/(?<=\S)(?:; |\. |, where |\.?$)/)
  text = text.slice(0, end)
  if (text.length > CLAUSE_MAX) {
    const fits = blanked(text).slice(0, CLAUSE_MAX + 1)
    const at = Math.max(fits.lastIndexOf(', '), fits.lastIndexOf(': '))
    const word = fits.lastIndexOf(' ')
    text = at > 0 ? text.slice(0, at) : word > 0 ? `${text.slice(0, word)} ...` : ''
  }
  return text.replace(/`[^`]*`|\b[A-Z][A-Z0-9_]*_OK\b(?:="[^"]*")?|<!--.*?-->|<\/?[A-Za-z][^<>]*>/g, s => (s[0] === '`' ? s : `\`${s}\``))
}
const sentence = text => (text.endsWith('...') ? text : `${text}.`)
const placeOf = c => {
  const [path, symbol = ''] = quotable(c.key).replace(/#[^#]*$/, '').split(/::(.*)/s)
  return `${symbol && symbol !== '(file)' ? `\`${symbol}\` in ` : ''}\`${path.split('/').pop()}\``
}
const faultOf = c => {
  const said = clauseOf(c.note)
  return sentence(`${placeOf(c)} (${refOf(c)})${said ? `: ${said}` : ''}`)
}
const effectOf = c => (NO_EFFECT.test(c.note) ? '' : clauseOf((c.note.match(/\beffect: (.*)$/) || [])[1] || ''))
const reopenOf = c => {
  const event = clauseOf(c.reopens)
  if (event) return `${event} (${refOf(c)})`
  const does = effectOf(c)
  return `a case in which the code as found is right${does ? `: ${does}` : `, in ${placeOf(c)}`} (${refOf(c)})`
}
// what decided the text of the filed faults, as the judge quoted it: the ground on which the text stands (500 T98)
const groundOf = named => {
  const said = named.map(c => clauseOf((c.note.match(/\bdecided: (.*?)(?=; (?:fix|effect): |$)/) || [])[1] || ''))
  const each = [...new Set(said.filter(Boolean))]
  return each.length ? `, decided before the conversion (${each.join('; ')}),` : ''
}
// The filed faults named in history.md by the runner, in the close-out's tree; a rerun finds its entry there and appends none twice.
const driftNaming = async (pass, named) => {
  const history = `docs/process/${ID}/history.md`
  const file = `${OUT}/${F}-${T}-drift${pass}-naming.md`
  const mark = `(${F} ${T}, drift run ${pass})`
  const ids = [...new Set(named.map(refOf))].join(', ')
  const effects = [...new Set(named.map(effectOf).filter(Boolean))]
  const entry = [
    `## Where the code and the text disagreed at the close-out ${mark}`, '',
    `- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. ${named.map(faultOf).join(' ')}`,
    `- **Taken**: the text stands${groundOf(named)} and the code is to follow, filed as ${ids}.`,
    `- **Rejected**: ${sentence(`the text brought to the code: it would ${effects.length ? `accept what the faults do: ${effects.join('; ')}` : 'make the fault the rule'}`)}`,
    `- **Reopens**: ${sentence([...new Set(named.map(reopenOf))].join('; '))}`,
  ].join('\n')
  const handIn = AS ? '' : ` && { git -C ${TREE} diff --cached --quiet -- docs/process/${ID} || git -C ${TREE} commit -m "${F} ${T}: ${ID}'s history names ${ids}" -- docs/process/${ID}; }`
  const r = await run(`drift${pass} naming`, `Write this text to ${file}, verbatim:\n<<<TEXT\n${entry}\nTEXT>>>\nThen run: cd ${TREE} && { grep -qF "${mark}" ${history} || { echo; cat ${file}; } >> ${history}; } && ${CHECKED} && git -C ${TREE} add -- docs/process/${ID}${handIn}`, 'Claims')
  return failed(r) ? { stop: said(r) } : {}
}

// 3-4. the process claims triage, then the ident's citations judged; the code's faults filed and named, one fix round on the text, then both
// once more, then the arbiter.
phase('Claims')
let triage = ''
let drift = 'none owed'
const claimsPass = async pass => {
  const tb = await run(`triage${pass} bundle`, `Run: cd ${TREE} && make claims-triage KIND=process\nWhere it printed a line ending TRIAGE=<the file it recorded>: "NONE" in line, that line whole in text and the file's path in path. Else return the bundle's directory in path and "BUNDLE" in line.`, 'Claims')
  if (failed(tb)) return { stop: stopped(3, said(tb)) }
  // 490 T54: the runner may return the command's whole none-owed line in place of the word `NONE`, here and at the drift bundle
  const owedNone = `${tb.line || ''} ${tb.text || ''}`
  if (tb.line === 'NONE' || /\bTRIAGE=\//.test(owedNone)) {
    // the recorded reply's path read from the line make claims-triage printed (485 T157: T136's runner returned `NONE` as its
    // path, and make procedure-close ran with TRIAGE=NONE), the runner's path where that line holds none
    triage = (owedNone.match(/\bTRIAGE=(\/\S+)/) || [])[1] || (/^\//.test(tb.path) ? tb.path : '')
    if (!triage) return { stop: stopped(3, `make claims-triage owed no triage, but no TRIAGE=<its recorded NONE reply> came back: ${tb.text || tb.path}`) }
  } else {
    const tv = await judged('claims-triage', `triage${pass}`, tb, 'MANIFEST.md', 'triage every claim in it', 'Claims')
    if (tv.stop) return { stop: stopped(3, tv.stop) }
    const t = tv.reply
    // the reply is saved with its bundle's triage.json beside it (511 T13): make procedure-close reads there which claims the triage
    // showed, and make claims-triage empties the bundle's own directory at each run. Saved alone, a reply that touches only other
    // decisions' claims was refused at the record step of 502 T57, T58 and T59
    triage = `${OUT}/${F}-${T}-triage${pass}/reply.md`
    const r = await run(`triage${pass} record`, `Write this text to ${triage}, verbatim:\n<<<TEXT\n${t.text}\nTEXT>>>\nThen run: cd ${TREE} && cp ${dirAt(tb.path)}/triage.json ${dirAt(triage)}/triage.json && make claims-triaged KIND=process BUNDLE=${dirAt(tb.path)} REPLY=${triage}`, 'Claims')
    if (failed(r)) return { stop: stopped(3, said(r), triage) }
  }
  const cb = await run(`drift${pass} bundle`, `Run: cd ${TREE} && make claims-bundle KIND=process IDENT=${ID}${CONVERSION ? ` OLD=${ID}` : ''}\nWhere it says none is owed: line "NONE". Else the bundle's directory in path, line "BUNDLE".`, 'Claims')
  if (failed(cb)) return { stop: stopped(4, said(cb), triage) }
  if (cb.line === 'NONE' || /\bno claim citing \S+ owes process-drift\b/.test(`${cb.line || ''} ${cb.text || ''}`)) return {}
  const dv = await judged('process-drift', `drift${pass}`, cb, 'MANIFEST.md', 'judge every claim in it', 'Claims', driftMore(), ungrounded)
  if (dv.stop) return { stop: stopped(4, dv.stop, triage) }
  const d = dv.reply
  const dfile = `${OUT}/${F}-${T}-drift${pass}.md`
  const r = await run(`drift${pass} record`, `Write this text to ${dfile}, verbatim:\n<<<TEXT\n${d.text}\nTEXT>>>\nThen run: cd ${TREE} && make claims-checked KIND=process BUNDLE=${dirAt(cb.path)} REPLY=${dfile}`, 'Claims')
  if (failed(r)) return { stop: stopped(4, said(r), dfile) }
  drift = d.verdict
  // read from its VERDICT lines, MISLABELED among them: the count a judge gave left that one out (490 T65)
  const { code, text: onText, none } = driftOwed(d.text)
  const text = onText.filter(c => !acceptedText.has(c.key))
  listed.push(...none.map(c => c.key))
  if (!code.length && !text.length) return {}
  const before = filedCode.length
  const fc = await fileCode(pass, code)
  if (fc.stop) return { stop: stopped(4, fc.stop, dfile) }
  const named = filedCode.slice(before)
  if (pass === 1 && text.length) {
    const br = await driftText(pass, dfile, text)
    if (br.stop) return { stop: stopped(4, br.stop, dfile) }
  }
  if (named.length) {
    const nr = await driftNaming(pass, named)
    if (nr.stop) return { stop: stopped(4, nr.stop, dfile) }
  }
  if (pass === 1 && (text.length || code.some(c => !none.includes(c)))) return { again: true }
  if (!text.length) return {}
  const ar = await arbiter(`${ID}-drift${driftAsked ? '-close' : ''}`, `drift run ${pass}'s claims whose fix is the text, after the one drift fix round: ${text.map(c => `${quotable(c.key)} ${c.verdict}`).join(', ')} (${dfile})`, 'Claims')
  if (ar.stop) return { stop: stopped(4, ar.stop, dfile) }
  if (!ar.accept) return { stop: stopped(4, `the arbiter ruled ${ar.verdict} on the drift claims`, ar.file) }
  driftAsked = true
  text.forEach(c => acceptedText.add(c.key))
  ruled = ruled || ar.trigger
  return {}
}
for (let pass = 1; pass <= 2; pass++) {
  const cp = await claimsPass(pass)
  if (cp.stop) return cp.stop
  if (!cp.again) break
}

// THE CLOSING RUN (495 T22, process-format.md's closing_run): the format runs end before the drift step, whose fixes and history entry no
// run read - 5 of the 12 findings of the check 494 T61 owed on trial 4's decision stood in text its close-out wrote after run 3. So
// where a file but refs.json differs from what the last run read, one more run judges that diff. It ends as a third run does: its
// new ground applied once, the old and what verdict-apply leaves to the arbiter in one ask - no fix-reader, builder or further run.
// After a third run it follows that run's new ground alone, so a finding the arbiter accepted is not judged again. A resume given its
// `format` owes it too, so the fixes of a third run's ruling are read, but for the closing run's own ruling, which a second would follow.
// The limit: what the drift step of a resume on that last ruling writes is read by no run, as the closing run's own edits are.
let closed = 'none owed'
let closeWrote = false
if (!String(A.format || '').endsWith(`-${ID}-format-close-ruling.md`)) {
  const kept = [A.format, newOf('format-close'), `${OUT}/${F}-${T}-format-close.md`, newOf('format3'), verdictFile(3), verdictFile(2), verdictFile(1)]
  const last = A.format ? `"$(grep -ls '^BUNDLE:' ${kept.join(' ')} | head -1)"` : classed ? newOf('format3') : format
  const b = await run('format-close bundle', `Run: cd ${TREE} && make process-format-bundle IDENTS=${ID} CHANGED=1 PREVIOUS=${last}\nWhere it says none is owed: line "NONE". Else the bundle's directory in path, line "BUNDLE".`, 'Format')
  if (failed(b)) return stopped(4, said(b), format)
  if (b.line !== 'NONE' && !/process-format-bundle: none owed\b/.test(`${b.line || ''} ${b.text || ''}`)) {
    const fv = await judged('process-format', 'format-close', b, `${ID}.md`, 'rule the ident in it', 'Format')
    if (fv.stop) return stopped(4, fv.stop, format)
    const v = fv.reply
    const file = `${OUT}/${F}-${T}-format-close.md`
    const w = await run('format-close verdict', `Write this text to ${file}, verbatim:\n<<<TEXT\n${v.text}\nTEXT>>>`, 'Format')
    if (failed(w)) return stopped(4, said(w), format)
    format = file
    formatRuling = ''
    closed = 'PASS'
    if (v.count !== 0) {
      const sort = await sorted('format-close', file, b)
      if (failed(sort)) return stopped(4, said(sort), file)
      const rest = sort.text.trim() ? [sort.text.trim()] : []
      if (sort.count > 0) {
        const ap = await judge['verdict-apply']('apply-close', `TREE=${TREE} FEATURE=${F} TASK=${T} ROUND=close IDENT=${ID} VERDICT=${newOf('format-close')}${HELD}`, 'Format')
        if (!ap) return stopped(4, 'verdict-apply on the closing run gave no reply', file)
        closeWrote = ap.count >= 0
        if (ap.count < 0) rest.push(`every finding of ${newOf('format-close')} (verdict-apply refused: ${ap.verdict})`)
        if (ap.count > 0) rest.push(...asides(ap, 'the closing run').items)
      }
      closed = 'findings applied'
      if (rest.length) {
        const ar = await arbiter(`${ID}-format-close`, rest.join('; '), 'Format')
        if (ar.stop) return stopped(4, ar.stop, file)
        if (!ar.accept) return stopped(4, `the arbiter ruled ${ar.verdict} on the closing run's findings: the session makes its fixes and runs close-out again with format: '${ar.file}'`, ar.file)
        formatRuling = ar.file
        ruled = ruled || ar.trigger
        closed = `accept (${ar.trigger})`
      }
    }
  }
}

// THE CLAIMS ASKED AGAIN (511 T13): a fix the closing run applied may change the decision's text, and its claims then owe a triage again,
// made by hand in 502 T58 and T59. One more claims pass, a finding on the text left after it the arbiter's as the second pass's is; what
// that pass writes is a history entry, which no claim hangs on, so none follows it.
if (closeWrote) {
  const cp = await claimsPass(3)
  if (cp.stop) return cp.stop
}

// 5-8. the record and tick, the ledger rows, the figures, the records committed and filed
// RECORDED IS SAID ONLY ONCE FILED (495 T67): trial 9 (495 T62, 2026-12-20) ended `recorded` with staging unmoved, its filing refused by
// the audit-register check, as no audit entry named the new date's figures directory. So a refused filing stops the close-out as any
// other step does, and the figures step writes the trial's line, its figures' path whole, under the trials' audit entry. Its number
// is the task line's own: read from the last figures file, trial 9 was written as 8. The claims records and the feature's
// plan-review.json, which trials 9 and 10 left uncommitted under COMMITTED=1, are committed first, a step of their own.
// ONE FILING (500 T46): each verdict-apply filed its own commit, a median of 96 s over 87 filings to 2026-12-23, so a close-out of five applies
// waited on five. Their commits now stand in the tree and go up here together. One goes up before: `make task-add` in this tree files
// its HEAD, so a fix round's builder is briefed off a `staging` that holds the applies before it. A close-out that stops leaves its
// commits in the tree, where the resume runs and which `make paperwork-tree-drop` keeps while one is unfiled.
// A FILE OF ITS OWN A TRIAL (500 T89): two close-outs at once each put their paragraph at one place of citation-trials.md, and the second's
// filing stopped on it, 19 min lost by 500 T58 (2026-12-22). The audit register reads an entry's directory with the entry.
const TRIAL = `docs/process/audits/citation-trials/${F}-${T}.md`
phase('Record')
const close = await run('record', `Run: cd ${TREE} && make procedure-close F=${F} T=${T} FORMAT=${format} TRIAGE=${triage}${ruled ? ` RULED=${ruled}` : ''}\n${formatRuling ? `Where it refuses FORMAT= as counting findings on text an earlier run saw, run it again with FORMAT=${formatRuling} in its place.\n` : ''}Return its last line in line.${AS ? '' : ` Then: cd ${TREE} && make tick F=${F} T=${T} NOTE="close-out recorded by make procedure-close (<that line>)"`}`, 'Record')
if (failed(close)) return stopped(5, said(close), format)
const ledger = await run('ledger', `Run: cd ${TREE} && make ledger-owed WRITE="the close-out of ${F} ${T}, recorded by make procedure-close" SUBJECT="${HEAD}"${AS ? '' : ` COMMIT="${F} ${T}: its close-out's ledger rows"`}\nReturn its last line in line.`, 'Record')
if (failed(ledger)) return stopped(6, said(ledger))
let figures = 'none (not a conversion)'
if (A.procedure === 'process-decision-conversion') {
  const fig = await run('figures', `Write docs/records/measurements/<today's UTC date>/citation-trials/${ID}.md in ${TREE} as docs/process/procedures/process-decision-conversion.md's figures step says: wall-clock minutes from ${A.brief_at} to now; a transcript's task head is its line of cd ${TREE} && make prompt-head TRANSCRIPT="<the transcripts>" (its path, then its task's first and second lines, tab-separated, read past the workflow harness's frame line, 495 T51 - never a first prompt line read bare); the builder's tokens (cd ${TREE} && make spent TRANSCRIPT=<t> on each subagents/agent-*.jsonl under ~/.claude/projects/-diagram*/ whose task head opens "BUILDER-BRIEF ${F} ${T} ", each fix round's its own); each close-out dispatch's tokens (make spent on each transcript under ~/.claude/projects/-diagram*/ whose task head opens "${HEAD}" - or, a stage run as general-purpose, whose second line does - summed by agent type, a stand-in under the type it stood in for, marked "(general-purpose fallback, 485 T145)"; the stages that fell back: ${fallbackLine()}); the sites found and left uncited from ${take.path}/l7r-handoffs/${F}-${T}-sources.md; the verdicts' findings per run (${OUT}/${F}-${T}-format*.md); the main-session turns: 1 (this workflow). The trial's number is the one the task's own line gives after "conversion trial" (cd ${TREE} && grep -rhE "^- \\[.\\] ${T} " specs/${F}-*/), never one counted from another figures file; where the line gives none, write "Conversion" for "Trial <n>". Then write ${TREE}/${TRIAL}, this one paragraph the whole file (where the file stands already, correct it in place), and leave docs/process/audits/citation-trials.md as it is: Trial <n> (${F} ${T}, ${ID}; figures: \`docs/records/measurements/<that date>/citation-trials/\`) - <minutes> working min, <turns> turns and <tokens> tokens, builder and close-out together; not yet judged by the session. Write the path whole, never "the same folder", and wrap its lines at 130 characters. Then: git -C ${TREE} add -- <the figures file> ${TRIAL}${commits(`git -C ${TREE} commit -m "${F} ${T}: the run's figures" -- <the figures file> ${TRIAL}`)}. Return the figures file's path in path.`, 'Record')
  if (failed(fig)) return stopped(7, said(fig))
  figures = fig.path
}
const RECORDS = `docs/process/claims-index.json docs/process/claims-blocks.json specs/${F}-*/plan-review.json`
const records = await run('records', `Run: cd ${TREE} && git add -- ${RECORDS}${commits(`{ git diff --cached --quiet -- ${RECORDS} || git commit -m "${F} ${T}: its close-out's claims and review records" -- ${RECORDS}; }`)}\nNothing printed is a clean run: nothing was left to commit.`, 'Record')
if (failed(records)) return stopped(8, said(records))
const handIn = `make builder-done T=${ownT} F=${ownF} MSG="<its subject>"`
const filed = AS ? { ok: true, line: `by the builder's own hand-in, owed: ${handIn}` } : await run('filing', `Run: cd ${TREE} && ${based(idents('--of-whole'))} && make file-staged COMMITTED=1\nReturn the first line make file-staged printed in line. Where it exits non-zero, return ok false, the line that says it STOPPED or refused in line, and every reason it printed in text.`, 'Record')
if (failed(filed)) return stopped(8, said(filed))
// 9. THE TREE FREED (500 T06): make procedure-take held the pool tree it ran in for this close-out
// (builder_tree/close_out.rs), so no handout took it and no release parked it mid-run; filed, the hold is dropped. A tree it never
// held (the coordinator's) gives a quiet line; the pool's own hold of the tree, a held task's, stands.
const freed = AS ? { ok: true } : await run('free', `Run: cd ${TREE} && make procedure-free F=${F} T=${T}\nReturn its last line in line.`, 'Record')
if (failed(freed)) return stopped(9, said(freed))
return `close-out ${F} ${T}: recorded - format ${A.format ? `given (${A.format})` : formatRuled ? `accept (${formatRuled})` : classed ? 'classed at run 3, new ground fixed' : `PASS at run ${runNo}`}; triage ${triage}; drift ${drift}; code faults filed, settled for the close: ${[...new Set(filedCode.map(refOf))].join(' ') || 'none'}; held by a task open already, not filed again: ${heldBy.join(', ') || 'none'}; entries of filed that matched no code claim: ${unmatched()}; drift findings of effect none, listed: ${listed.join(', ') || 'none'}; closing run ${closed}; procedure-close ${close.line}; figures ${figures}; fix rounds ${fixes.length} (${fixes.join(' ') || 'none'}); ledger ${ledger.line}; filed ${filed.line}; fallback ${fallbackLine()}`
