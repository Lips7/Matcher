// Bundle the browser runtime alongside unshared, growable WASI modules.
import { $ } from 'bun'
import { copyFile } from 'node:fs/promises'

async function build(feature: string) {
  const flags = process.env.RUSTFLAGS ?? process.env.CARGO_BUILD_RUSTFLAGS ?? ''
  await $`napi build --output-dir dist --platform --release --strip --target wasm32-wasip1 -- --locked`
    .env({ ...process.env, RUSTFLAGS: `${flags} -Ctarget-feature=${feature}`.trim() })
}

const wasm = 'matcher.wasm32-wasip1.wasm'
await build('-simd128')
await copyFile('dist/' + wasm, 'dist/matcher.scalar.wasm')
await build('+simd128')

// Probe (module (func (drop (i8x16.splat (i32.const 0))))) before fetching.
// Keep both URLs literal so bundlers can discover the assets.
const probe = [0,97,115,109,1,0,0,0,1,4,1,96,0,0,3,2,1,0,10,9,1,7,0,65,0,253,15,26,11]
const loader = await Bun.file('dist/matcher.wasip1-browser.js').text()
const url = `new URL('./${wasm}', import.meta.url)`
if (!loader.includes(url)) throw Error('Unexpected napi browser loader URL')
const select = `(WebAssembly.validate(Uint8Array.of(${probe}))
  ? ${url} : new URL('./matcher.scalar.wasm', import.meta.url))`
await Bun.write('dist/browser-entry.js', loader.replace(url, select))
await Bun.build({
  entrypoints: ['./dist/browser-entry.js'],
  target: 'browser',
  outdir: 'dist',
  naming: 'index.mjs',
  minify: true,
})
for (const license of ['LICENSE-APACHE', 'LICENSE-MIT']) {
  await copyFile('../' + license, 'dist/' + license)
}
