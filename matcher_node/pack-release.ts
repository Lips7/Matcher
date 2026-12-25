// Package one browser-capable entry point plus exact-version native dependencies.
import { $ } from 'bun'
import { copyFile, mkdir, readdir } from 'node:fs/promises'
import { resolve } from 'node:path'
import manifest from './package.json'

const { name, version, description, license, repository } = manifest
if (process.env.TAG !== 'v' + version) throw Error('Tag does not match ' + version)
const out = resolve('dist/packages')
await mkdir(out, { recursive: true })

async function pack(dir: string, file: string, pkg: object) {
  for (const license of ['LICENSE-MIT', 'LICENSE-APACHE']) {
    await copyFile('../' + license, dir + '/' + license)
  }
  await Bun.write(dir + '/package.json', JSON.stringify(pkg, null, 2) + '\n')
  await $`bun pm pack --ignore-scripts --quiet --filename ${out}/${file}.tgz`.cwd(dir)
}

const optionalDependencies: Record<string, string> = {}
const platforms = (await readdir('dist/platforms')).filter(p => p !== 'wasm32-wasip1')
if (platforms.length !== 7) throw Error('Expected seven native packages')
for (const platform of platforms) {
  const dir = 'dist/platforms/' + platform
  const pkg = await Bun.file(dir + '/package.json').json()
  if (pkg.name !== name + '-' + platform || pkg.version !== version) throw Error(platform)
  await copyFile('dist/' + pkg.main, dir + '/' + pkg.main)
  optionalDependencies[pkg.name] = version
  await pack(dir, 'native-' + platform, { ...pkg, files: [pkg.main, 'LICENSE-*'] })
}

const root = 'dist/root'
await mkdir(root + '/dist', { recursive: true })
await copyFile('README.md', root + '/README.md')
for (const file of ['index.js', 'index.d.ts', 'index.mjs', 'matcher.wasm32-wasip1.wasm', 'matcher.scalar.wasm']) {
  await copyFile('dist/' + file, root + '/dist/' + file)
}
await pack(root, 'root', {
  name, version, description, license, repository,
  main: manifest.main, types: manifest.types, browser: manifest.browser,
  files: ['dist', 'LICENSE-*'], optionalDependencies,
})
