// Optional Playwright driver. Runs the downloadable file via file:// with
// networking disabled. Only the public button geometry and readout are used.
import { chromium } from 'playwright-core'
import { mkdirSync, readdirSync } from 'node:fs'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'
import assert from 'node:assert/strict'

const source = process.argv[2] || 'dist/' + readdirSync('dist').find(f => f.endsWith('.html'))
const browser = await chromium.launch(process.env.BROWSER_PATH ?
  {executablePath: process.env.BROWSER_PATH} : {channel:process.env.CHANNEL || 'msedge'})
const out = process.env.SHOTS || 'artifacts/offline'
mkdirSync(out, {recursive: true})
const errors = []
const hardware = [[320,480],[320,568],[360,640],[360,800],[375,667],[390,684],[393,873],
  [412,915],[430,932],[540,720],[568,320],[740,360],[844,390],[1024,768],[1280,900]]
let total = 0, checks = 0
try {
  const page = await browser.newPage({hasTouch:true, isMobile:true, offline:true,
    viewport:{width:390,height:800}, deviceScaleFactor:1.5})
  page.on('pageerror', e => errors.push(String(e)))
  page.on('request', r => { if (/^https?:/.test(r.url())) errors.push(r.url()) })
  page.on('console', m => { if (m.type() === 'error') errors.push(m.text().slice(0,160)) })
  await page.goto(pathToFileURL(resolve(source)).href)
  const positions = async () => {
    await page.waitForSelector('output', {timeout:5000})
    return await page.locator('button').evaluateAll(list =>
      Object.fromEntries(list.map(button => {
        const r = button.getBoundingClientRect()
        return [button.dataset.key, [r.x + r.width/2, r.y + r.height/2]]
      })))
  }
  let keys = await positions()
  const run = async (sequence, expected) => {
    for (const key of sequence.split(' ').filter(Boolean)) {
      await page.touchscreen.tap(...keys[key])
      total++
    }
    if (expected !== undefined) {
      await page.waitForFunction(value => {
        const text = document.querySelector('output')?.textContent
        return text === value || text?.endsWith(' ' + value)
      }, expected, {timeout:6000}).catch(async () => {
        throw Error(sequence+' expected '+expected+' got '+await page.locator('output').textContent())
      })
      checks++
    }
  }
  const capture = async name => {
    await page.waitForTimeout(140)
    await page.screenshot({path:out+'/'+name+'.png'})
  }
  await run('AC 6 ÷ 2 ( 1 + 2 ) EXE','1')
  await run('AC 1 ÷ ( 0 . 1 + 0 . 2 − 0 . 3 ) EXE','数学错误')
  await run('↶ ⌫ ⌫ 2 ) EXE','10')
  await run('AC ⇧ × 𝑥 ▼ 0 ▲ 1 EXE','0.5')
  await run('× 2 EXE','1')
  await run('AC 3 + 5 EXE 变 ▼ ▼ OK OK AC ⇧ 6 × 2 EXE','16')
  await run('AC f(x) ▼ ▼ OK 𝑥 □² + 1 EXE f(x) OK 3 ) EXE','10')
  await run('skin AC ⇧ 7 ÷ 2 EXE','π/2')
  await capture('pi')
  await page.reload()
  keys = await positions()
  await run('', 'π/2')
  assert(await page.locator('body').evaluate(el=>el.classList.contains('dark')))
  await run('AC ⇧ 6 × 2 EXE','16')
  await run('AC f(x) OK 3 ) EXE','10')
  await run('skin')
  for (const [width, height] of hardware) {
    await page.setViewportSize({width,height})
    await page.waitForFunction(([width,height]) => {
      const canvas = document.querySelector('canvas')
      const rect = document.querySelector('button[data-key="EXE"]').getBoundingClientRect()
      return Math.abs(canvas.width / canvas.height - width / height) < .01 &&
        rect.right <= width && rect.bottom <= height
    }, [width,height], {timeout:3000})
    await page.waitForTimeout(150)
    keys = await positions()
    assert.equal(Object.keys(keys).length,49)
    await run('AC ▤₋ 1 ▼ ▤₋ 2 ▼ 3 EXE','3/2')
    await capture(width+'x'+height)
    await run('AC 1 1 1 1 1 + 1 EXE','11112')
  }
  await page.keyboard.press('Escape')
  await page.keyboard.type('123+456')
  await page.keyboard.press('Enter')
  await run('','579')
  await page.reload()
  await positions()
  await run('','579')
  assert.deepEqual(errors, [])
  console.log(browser.version(), total,'taps,',checks,'checks,',hardware.length,'sizes, no network or errors')
} finally {
  if (errors.length) console.error(errors)
  await browser.close()
}
