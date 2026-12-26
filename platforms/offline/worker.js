// All math, UI state, layout, hit testing and rendering stay in Rust + Slint.
function runCalculator(send) {
  let tick = 0
  let previous = 0
  let width = 0
  let height = 0
  let initialized = false
  const core = wasm_bindgen
  function step({event, x, y, data, code, module, acknowledge}) {
    try {
      const now = performance.now()
      if (event === 5) {
        width = x
        height = y
        if (!initialized) {
          if (module) core.initSync({module})
          if (!core.start(x, y, data, Date.now())) throw Error('Slint')
          initialized = true
        }
      }
      const flags = event === 'key' ? core.input(code, now) : core.touch(event, x, y, now)
      if ((flags & 2) && !tick) {
        tick = setTimeout(() => {
          tick = 0
          step({event: 4, x: 0, y: 0})
        }, 18)
      }
      if (event === 4 && flags === previous && !(flags & 1)) return
      previous = flags
      const pixels = core.render()
      const info = (flags & 1) || event === 5 ? JSON.parse(core.snapshot(1)) : null
      const saved = flags & 1 ? core.snapshot(0) : null
      send({width, height, pixels, flags, info, saved, acknowledge}, [pixels.buffer])
    } catch (e) {
      send({error: String(e)})
    }
  }
  return step
}
if (typeof document === 'undefined') {
  const receive = runCalculator((data, transfers) => self.postMessage(data, transfers || []))
  self.onmessage = message => receive(message.data)
}
