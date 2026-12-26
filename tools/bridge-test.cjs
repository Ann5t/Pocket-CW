// Host-side integration test of the C N-API adapter and the Rust/Slint library.
// The production application uses ArkTS. Node is a test driver only.
const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')
const app = require('../build/bridge/adapter.node')
const cases = fs.readFileSync(path.join(__dirname, '../crates/calc/tests/keys.txt'), 'utf8')
const info = () => JSON.parse(app.snapshot(1))
let now = 0
let taps = 0
let checked = 0
let otherCell = 0
let w = 390
let h = 798
let buf = new ArrayBuffer(w*h*4)
const delay = new Int32Array(new SharedArrayBuffer(4))

function start(data = '') {
  assert(app.start(w, h, data, 7))
  assert.equal(info().keys.length, 50)
  assert(app.draw(buf))
}

// Always inject coordinates. Do not bypass Slint dispatch or the menu flow.
function tap(key) {
  const row = info().keys.find(r => r[0] === key)
  assert(row, key)
  const [, , x0, y0, width, height] = row
  const x = x0 + width/2, y = y0 + height/2
  app.touch(0, x, y, now)
  let flags = app.touch(1, x, y, now += 15)
  const deadline = Date.now() + 20000
  while ((flags & 2) !== 0) {
    assert(Date.now() < deadline, key + ' timeout')
    flags = app.touch(4, 0, 0, now += 80)
    if (flags & 2) Atomics.wait(delay, 0, 0, 2)
  }
  taps++
}

assert.throws(() => app.start(0, h, '', 1))
start()
assert.throws(() => app.touch(5, w, -1, now))
assert.throws(() => app.draw('oops'))
assert.equal(app.draw(new ArrayBuffer(8)), false)
assert.throws(() => app.input(null, now))
for (const line of cases.split(/\r?\n/)) {
  if (line.startsWith('#')) continue
  if (!line) { start(); continue }
  const [keys, prop, expected] = line.split('|')
  keys.split(' ').forEach(tap)
  const {text} = info()
  assert(app.draw(buf))
  if (prop.startsWith('cell')) {
    const {grid} = JSON.parse(app.snapshot(0))
    if (prop !== 'cell'+grid.r+','+grid.c) {
      // The reader speaks the selected cell. Other cells are asserted by
      // the Rust interaction test, without altering the next key sequence.
      otherCell++
      continue
    }
  }
  const answer = prop === 'off' ? '关机' : expected.replaceAll('\\n', '\n')
  if (text.startsWith('求解方程 ') && prop === 'out') {
    assert.equal(text, '求解方程 x = ' + answer + ' L−R = 0', line)
  } else {
    assert(text === answer || text.endsWith(' ' + answer), line + ' got ' + text)
  }
  checked++
}
start()
const manual = fs.readFileSync(path.join(__dirname, '../tests/manual-keys.txt'), 'utf8')
for (const line of manual.split(/\r?\n/)) {
  if (!line || line.startsWith('#')) continue
  const [keys, expected, id] = line.split('|')
  keys.split(' ').forEach(tap)
  assert(app.draw(buf))
  const {text} = info()
  assert(text === expected || text.endsWith(' ' + expected), id + ' got ' + text)
  checked++
}
start()
for (const key of ['skin','⇧','7','÷','2','EXE']) app.input(key, now += 80)
assert(info().text.endsWith(' π/2'))
const snapshot = app.snapshot(0)
start(snapshot)
assert(info().text.endsWith(' π/2'))
assert(info().dark)
app.touch(5, h, w, now)
assert(app.draw(buf))
assert(new Uint32Array(buf).some(x => x !== 0))
console.log(taps, 'taps;', checked, 'checks;', otherCell, 'nonselected cell assertions in Rust; state, resize and draw passed')
