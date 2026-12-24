import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import native from '../dist/index.js'

const wasm = process.versions.bun
  ? await import('../dist/index.mjs')
  : (await import('../dist/matcher.wasip1.cjs')).default
const fixture = new URL('../../matcher_rs/tests/fixtures/contracts.tsv', import.meta.url)
const rows = readFileSync(fixture, 'utf8').trimEnd().split('\n').filter(line => !line.startsWith('#'))
const order = (a, b) => a.start - b.start || a.end - b.end || a.id - b.id

for (const [target, binding] of [['native', native], ['wasm32-wasip1', wasm]]) {
  const { Matcher, Transform } = binding
  test(target + ' API', () => {
    assert.equal(binding.__napiBindingTarget, target)
    const transform = Transform.NORMALIZE | Transform.DELETE
    const m = Matcher.fromRules([{ id: 0xffffffff, transform, literal: 'abc' }])
    assert.deepEqual(m.rule(0xffffffff), { id: 0xffffffff, transform, text: 'abc', kind: 'literal' })
    assert.equal(m.rule(0), null)
    assert.deepEqual(m.find('😀Ａ-B-C'), { id: 0xffffffff, start: 4, end: 11 })
    for (const id of [-1, 0.5, 2 ** 32, NaN, Infinity]) {
      assert.throws(() => m.rule(id))
      assert.throws(() => Matcher.fromRules([{ id, transform, literal: 'a' }]))
    }
    for (const method of ['batchIsMatch', 'batchFindAny', 'batchMatchIds', 'batchFind', 'batchFindAll']) {
      assert.deepEqual(m[method]([]), [])
    }
    m.close()
    m.close()
    assert.throws(() => m.isMatch('x'), /closed/)
  })

  for (const row of rows) {
    const [name, text, expected, json] = row.split('\t')
    test(target + ' ' + name, () => {
      if (expected === 'error') {
        assert.throws(() => new Matcher(json))
        return
      }
      const wanted = expected === '-' ? [] : expected.split(',').map(entry => {
        const [id, start, end] = entry.split(':').map(Number)
        return { id, start, end }
      })
      const ids = wanted.map(h => h.id).sort((a, b) => a - b)
      const original = new Matcher(json)
      for (const m of [original, new Matcher(original.serialize()), Matcher.fromRules(JSON.parse(json))]) {
        assert.equal(m.isMatch(text), !!ids.length)
        assert.deepEqual(m.find(text), wanted[0] ?? null)
        assert.deepEqual(m.findAll(text).sort(order), wanted)
        assert.deepEqual(m.matchIds(text).sort((a, b) => a - b), ids)
        const inputs = ['', text, '']
        assert.deepEqual(m.batchIsMatch(inputs), [false, !!ids.length, false])
        assert.deepEqual(m.batchFind(inputs), [null, wanted[0] ?? null, null])
        const [before, matches, after] = m.batchFindAll(inputs)
        assert.deepEqual([before, matches.sort(order), after], [[], wanted, []])
        const [left, found, right] = m.batchMatchIds(inputs)
        assert.deepEqual([left, found.sort((a, b) => a - b), right], [[], ids, []])
        const [first, any, last] = m.batchFindAny(inputs)
        assert.deepEqual([first, last], [null, null])
        for (const id of [any, m.findAny(text)]) {
          assert.ok(ids.length ? ids.includes(id) : id === null)
        }
        m.close()
      }
    })
  }
}
