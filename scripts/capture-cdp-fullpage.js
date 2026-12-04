// Capture a full-page PNG from a running WebView2/Tauri window via CDP.
// Usage: node scripts/capture-cdp-fullpage.js <port> <output.png>
const fs = require('fs');
const http = require('http');

const port = Number(process.argv[2] || 9224);
const output = process.argv[3];
if (!output) {
  console.error('usage: node capture-cdp-fullpage.js <port> <output.png>');
  process.exit(2);
}

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

function getJson(url) {
  return new Promise((resolve, reject) => {
    http.get(url, (res) => {
      let data = '';
      res.on('data', (chunk) => (data += chunk));
      res.on('end', () => {
        try { resolve(JSON.parse(data)); } catch (error) { reject(error); }
      });
    }).on('error', reject);
  });
}

(async () => {
  const deadline = Date.now() + 20000;
  let pages;
  while (Date.now() < deadline) {
    try {
      pages = await getJson(`http://127.0.0.1:${port}/json/list`);
      if (pages && pages.length) break;
    } catch {}
    await sleep(300);
  }
  if (!pages || !pages.length) {
    console.error('no CDP target on port ' + port);
    process.exit(3);
  }
  const page = pages.find((item) => item.type === 'page') || pages[0];
  const ws = new WebSocket(page.webSocketDebuggerUrl);
  let id = 0;
  const pending = new Map();
  ws.onmessage = (event) => {
    const message = JSON.parse(event.data);
    if (message.id && pending.has(message.id)) {
      pending.get(message.id)(message);
      pending.delete(message.id);
    }
  };
  const send = (method, params = {}) => {
    const messageId = ++id;
    ws.send(JSON.stringify({ id: messageId, method, params }));
    return new Promise((resolve) => pending.set(messageId, resolve));
  };
  await new Promise((resolve) => (ws.onopen = resolve));
  await send('Page.enable');
  await send('Runtime.enable');

  const sizeResult = await send('Runtime.evaluate', {
    expression: '({width: document.documentElement.scrollWidth, height: document.documentElement.scrollHeight})',
    returnByValue: true,
  });
  const size = sizeResult.result.result.value;
  await send('Emulation.setDeviceMetricsOverride', {
    width: Math.max(800, size.width),
    height: Math.max(600, size.height),
    deviceScaleFactor: 1,
    mobile: false,
  });
  await sleep(500);
  const shot = await send('Page.captureScreenshot', {
    format: 'png',
    fromSurface: true,
    captureBeyondViewport: true,
  });
  if (!shot.result || !shot.result.data) {
    console.error('capture failed: ' + JSON.stringify(shot));
    process.exit(4);
  }
  fs.writeFileSync(output, Buffer.from(shot.result.data, 'base64'));
  console.log(`fullpage_capture=${output} ${size.width}x${size.height}`);
  await send('Emulation.clearDeviceMetricsOverride');
  ws.close();
})();
