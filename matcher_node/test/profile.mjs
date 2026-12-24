// Use a fresh worker or process per case. WASM pages grow but never shrink.
const browser = typeof process === 'undefined'
const [file, count, mask] = browser ? location.search.slice(1).split(',') : process.argv.slice(2)
if (!['dictionary', 'jieba'].includes(file) || !(Number(count) > 0)) {
  throw Error('Expected dictionary or jieba, a positive rule count and an optional transform mask')
}

let memory
const Base = WebAssembly.Memory
WebAssembly.Memory = class extends Base {
  constructor(options) {
    super(options)
    memory = this
  }
}
const { Matcher } = browser || process.versions.bun
  ? await import('../dist/index.mjs')
  : (await import('../dist/matcher.wasip1.cjs')).default
WebAssembly.Memory = Base
const mib = () => memory.buffer.byteLength / 1048576
const initial = mib()
const url = new URL('../../data/dictionaries/' + file + '.txt', import.meta.url)
const source = browser ? await (await fetch(url)).text() : (await import('node:fs')).readFileSync(url, 'utf8')
const rows = source.trimEnd().split(/\r?\n/).slice(0, Number(count)).map((literal, id) => ({
  id, transform: Number(mask ?? 0), literal,
}))
const start = performance.now()
const m = Matcher.fromRules(rows)
const ms = Math.round(performance.now() - start)
const built = mib()
const hits = m.batchIsMatch(rows.slice(0, 1024).map(row => row.literal))
if (!hits.every(Boolean)) throw Error('expected dictionary hits')
const queried = mib()
m.close()
const result = { file, count: rows.length, mask: mask ?? 0, initial, built, queried, closed: mib(), ms }
if (browser) postMessage(result)
else console.log(JSON.stringify({ ...result, maxRSSKiB: process.resourceUsage().maxRSS }))
