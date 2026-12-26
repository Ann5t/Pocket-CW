'use strict'
;(() => {
  const canvas = document.querySelector('canvas')
  const main = document.querySelector('main')
  const status = document.getElementById('status')
  status.textContent = '正在打开随身科学计算器…'
  const hint = document.getElementById('hint')
  const nav = document.querySelector('nav')
  const ctx = canvas.getContext('2d', {alpha: false})
  const source = document.getElementById('engine').textContent
  const storage = 'io.github.ann5t.pocketcw/0.2'
  let saved = ''
  let finger = null
  let send, worker, module, pending, lastInfo, timeout
  let busy = false, needsInit = true, outstanding = 0
  // Do not announce an intermediate readout while earlier key releases
  // are still being rendered in the worker.
  function submit(message) {
    outstanding++
    nav.setAttribute('aria-busy', 'true')
    send({...message, acknowledge: true})
  }
  const fallback = () => {
    hint.textContent = '当前浏览器无法保存，本次计算仍可使用'
  }
  try { saved = localStorage.getItem(storage) || '' } catch { fallback() }
  function save() {
    if (!saved) return
    try { localStorage.setItem(storage, saved) } catch { fallback() }
  }
  function showError(e) {
    console.error(e)
    main.classList.remove('ready')
    status.textContent = '无法启动离线版。请下载完整文件，再用支持 WebAssembly 的新版浏览器打开。'
    if (worker) worker.terminate()
    send = null
  }
  function updateKeys(info) {
    lastInfo = info
    info.keys.forEach(([key, label, x, y, w, h], i) => {
      let el = nav.children[i]
      if (!el) {
        el = document.createElement(key ? 'button' : 'output')
        if (key) {
          el.dataset.key = key
          el.addEventListener('click', () => input(key))
        } else el.setAttribute('aria-live', 'polite')
        nav.append(el)
      }
      if (key) el.setAttribute('aria-label', label)
      else el.textContent = label
      el.style.cssText = 'left:' + x*100/canvas.width + '%;top:' + y*100/canvas.height +
        '%;width:' + w*100/canvas.width + '%;height:' + h*100/canvas.height + '%'
    })
  }
  function receive({error, width, height, pixels, flags, info, saved: state, acknowledge}) {
    if (error) { showError(error); return }
    if (state) {
      saved = state
      clearTimeout(timeout)
      timeout = setTimeout(save, 250)
    }
    if (acknowledge) outstanding = Math.max(0, outstanding - 1)
    if (width !== canvas.width || height !== canvas.height) return
    if (info) { updateKeys(info); busy = info.busy }
    nav.setAttribute('aria-busy', String(busy || outstanding > 0))
    const data = new Uint8ClampedArray(pixels.buffer, pixels.byteOffset, pixels.byteLength)
    ctx.putImageData(new ImageData(data, width, height), 0, 0)
    if (flags & 4 && navigator.userActivation && navigator.userActivation.hasBeenActive && navigator.vibrate) navigator.vibrate(9)
    document.body.classList.toggle('dark', !!(flags & 8))
    main.classList.add('ready')
    status.textContent = ''
  }
  function resize() {
    const box = canvas.getBoundingClientRect()
    if (!send || !box.width || !box.height) return
    const k = Math.min(window.devicePixelRatio || 1, Math.sqrt(1800000/(box.width*box.height)))
    const x = Math.round(k * box.width), y = Math.round(k * box.height)
    if (x === canvas.width && y === canvas.height && !needsInit) return
    canvas.width = x
    canvas.height = y
    // A background tab can have zero area until it first becomes visible.
    // Keep the module and saved state until a real surface exists.
    const first = needsInit
    needsInit = false
    submit({event: 5, x, y, module: first ? module : null, data: first ? saved : ''})
  }
  function start() {
    if (worker) worker.terminate()
    needsInit = true
    outstanding = 0
    try {
      const url = URL.createObjectURL(new Blob([source], {type:'text/javascript'}))
      try { worker = new Worker(url) } finally { URL.revokeObjectURL(url) }
      worker.onmessage = e => { if (e.target === worker) receive(e.data) }
      worker.onerror = showError
      send = payload => worker.postMessage(payload)
      resize()
    } catch {
      if (worker) worker.terminate()
      worker = null
      outstanding = 0
      needsInit = true
      if (!window.runCalculator) {
        const inline = document.createElement('script')
        inline.textContent = source
        document.body.append(inline)
      }
      send = window.runCalculator(receive)
      resize()
    }
  }
  function interrupt(key) {
    if (!busy || !worker || !['AC','↶','ON','⌂'].includes(key)) return false
    busy = false
    start()
    return key === 'AC' || key === '↶'
  }
  function input(code) {
    if (!interrupt(code)) submit({event:'key', code})
  }
  function point(event, e) {
    const r = canvas.getBoundingClientRect()
    const x = (e.clientX - r.left) * canvas.width/r.width
    const y = (e.clientY - r.top) * canvas.height/r.height
    if (busy && event === 1) {
      const target = lastInfo.keys.find(([, , a, b, w, h]) => x >= a && x < a+w && y >= b && y < b+h)
      if (target) input(target[0])
      return
    }
    if (event === 1) submit({event, x, y})
    else send({event, x, y})
  }
  canvas.oncontextmenu = e => e.preventDefault()
  canvas.onpointerdown = e => {
    if (finger !== null || e.button !== 0 || !send) return
    finger = e.pointerId
    canvas.setPointerCapture(finger)
    point(0, e)
  }
  canvas.onpointermove = e => { if (e.pointerId === finger) point(2, e) }
  canvas.onpointerup = e => { if (e.pointerId === finger) { finger = null; point(1, e) } }
  canvas.onpointercancel = canvas.onlostpointercapture = e => {
    if (e.pointerId === finger) { finger = null; send({event:3, x:0, y:0}) }
  }
  const keyboard = {Enter:'EXE', '=':'EXE', Backspace:'⌫', Delete:'⌫', Escape:'AC',
    ArrowLeft:'◀', ArrowRight:'▶', ArrowUp:'▲', ArrowDown:'▼', PageUp:'︽', PageDown:'︾',
    Home:'⌂', F2:'⇧'}
  document.addEventListener('keydown', e => {
    if (!send || needsInit || e.ctrlKey || e.altKey || e.metaKey || (e.target.tagName === 'BUTTON' && e.key === 'Enter')) return
    const code = keyboard[e.key] || (/^[0-9.()+*/%^-]$/.test(e.key) ? e.key : null)
    if (code) { e.preventDefault(); input(code) }
  })
  window.addEventListener('pagehide', save)
  document.addEventListener('visibilitychange', () => { if (document.hidden) save(); else resize() })
  try {
    const bytes = atob(document.getElementById('module').textContent.trim())
    const bin = new Uint8Array(bytes.length)
    for (let i = 0; i < bytes.length; i++) bin[i] = bytes.charCodeAt(i)
    module = new WebAssembly.Module(bin)
    start()
    const scheduleResize = () => { cancelAnimationFrame(pending); pending = requestAnimationFrame(resize) }
    if (window.ResizeObserver) new ResizeObserver(scheduleResize).observe(canvas)
    else window.addEventListener('resize', scheduleResize)
  } catch (e) { showError(e) }
})()
