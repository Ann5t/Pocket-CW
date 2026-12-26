// Receive the DevEco Previewer display only on loopback. The client does not
// edit images or open a second renderer. It strips the SDK frame header.
const fs = require('node:fs')
const { join } = require('node:path')
const [, , port, dir, width, height] = process.argv
const timeout = setTimeout(() => process.exit(2), 15000)
const frame = name => join(dir, name)
// A Windows reader or indexer may momentarily hold the previous frame.
// Retry the atomic swap without processing a newer frame out of order.
const nap = new Int32Array(new SharedArrayBuffer(4))
function publishFrame(bytes) {
  const incoming = frame('incoming.jpg')
  fs.writeFileSync(incoming, bytes)
  for (let attempt = 0; ; attempt++) {
    try {
      fs.renameSync(incoming, frame('display.jpg'))
      return
    } catch (error) {
      if (attempt >= 20 || !['EPERM', 'EACCES', 'EBUSY'].includes(error.code)) throw error
      Atomics.wait(nap, 0, 0, 15)
    }
  }
}
function connect() {
  const client = new WebSocket('ws://127.0.0.1:' + port + '/', 'ws')
  client.binaryType = 'arraybuffer'
  let connected = false
  client.onopen = () => { connected = true }
  client.onerror = () => { if (!connected) setTimeout(connect, 100) }
  client.onmessage = event => {
    const data = Buffer.from(event.data)
    const offset = data.indexOf(Buffer.from([0xff, 0xd8, 0xff]), 40)
    if (offset < 0 || data.readUInt32BE(0) !== 0x12345678 ||
        data.readUInt32BE(4) !== +width || data.readUInt32BE(8) !== +height) {
      throw new Error('Unexpected Previewer frame')
    }
    publishFrame(data.subarray(offset))
    clearTimeout(timeout)
  }
}
connect()
