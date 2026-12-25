# Matcher for Bun, Node.js and browsers

The same Rust binding builds as a native Node-API addon and a single-threaded
WASI module. Build locally with stable Rust, Bun and Node.js 24 or newer.

```sh
rustup target add wasm32-wasip1
cd matcher_node
bun install --frozen-lockfile
bun run build
bun test
node --test test/contract.test.mjs
```

From the repository root, `just test-node` runs the same install, build and tests.
The local tarball produced by `bun pm pack` includes the host's native binary
and the portable browser bundle. No public npm release is required.

## Usage

Install with `bun add @lippsapple/matcher` or `npm install @lippsapple/matcher`.

```js
import { Matcher, Transform } from '@lippsapple/matcher'

const matcher = Matcher.fromRules([
  { id: 42, transform: Transform.DELETE, literal: 'ab' },
  { id: 7, transform: Transform.NONE, expression: 'tea&milk' },
])
try {
  console.log(matcher.find('中a-b')) // { id: 42, start: 3, end: 6 }
  console.log(matcher.batchIsMatch(['milk tea', 'coffee'])) // [true, false]
} finally {
  matcher.close()
}
```

Pass an existing JSON rule table to `new Matcher(json)` to avoid stringifying
JS objects. `serialize()` returns JSON and `rule(id)` retrieves the original rule.
The five queries are `isMatch`, `findAny`, `matchIds`, `find` and `findAll`.
Their batch forms accept arrays and preserve input order. A missing single
hit or rule returns `null`. Match ranges use half-open UTF-8 byte offsets.
Use `new TextEncoder().encode(text).subarray(start, end)` to slice by bytes.

## Browser memory

Serve `dist/index.mjs`, `dist/matcher.wasm32-wasip1.wasm` and
`dist/matcher.scalar.wasm` together. The loader checks SIMD support before
fetching a single module. Engines without SIMD use the scalar build. Import
the named exports from `./dist/index.mjs` in a module worker. This build
uses ordinary growable memory and needs no cross-origin isolation. The
single-threaded loader currently uses a pinned emnapi release candidate.

Queries and compilation are synchronous. Compile once per worker and reuse
the matcher. Closing it frees Rust allocations for reuse. Terminate the
worker to release the WASM instance and its high-water memory allocation.

Run `bun test/browser.ts` and open the printed loopback URL to measure each
dictionary in a fresh worker. For a single process use
`bun test/profile.mjs jieba 349046 6` (dictionary, limit, transform mask).
The reported MiB count covers WASM linear memory, excluding JS objects and
browser overhead. The process measurement also reports peak RSS in KiB.
