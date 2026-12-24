// Exercise the actual native artifact before moving it to the packaging runner.
const assert = require('node:assert/strict')
const { Matcher, Transform } = require(`../dist/matcher.${process.env.PLATFORM}.node`)
const m = Matcher.fromRules([{ id: 42, transform: Transform.NORMALIZE, literal: 'abc' }])
assert.deepEqual(m.find('中ＡＢＣ'), { id: 42, start: 3, end: 12 })
assert.deepEqual(m.batchIsMatch(['abc', 'other']), [true, false])
m.close()
