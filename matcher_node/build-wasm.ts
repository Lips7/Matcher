// Bundle the browser runtime alongside the unshared, growable WASI module.
import { copyFile } from 'node:fs/promises'

await Bun.build({
  entrypoints: ['./dist/matcher.wasip1-browser.js'],
  target: 'browser',
  outdir: 'dist',
  naming: 'index.mjs',
  minify: true,
})
for (const license of ['LICENSE-APACHE', 'LICENSE-MIT']) {
  await copyFile('../' + license, 'dist/' + license)
}
