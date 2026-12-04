// Phase 1 native runtime evidence capture through the WebView2 DevTools protocol.
// Usage: node scripts/capture-phase-1-runtime.cjs <port> <outDir> <health|safe-error>
const fs = require('fs');
const path = require('path');
const http = require('http');

const port = Number(process.argv[2] || 9226);
const outDir = process.argv[3];
const mode = process.argv[4] === 'safe-error' ? 'safe-error' : 'health';
if (!outDir) {
  console.error('usage: node capture-phase-1-runtime.cjs <port> <outDir> <health|safe-error>');
  process.exit(2);
}
fs.mkdirSync(outDir, { recursive: true });

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

function getJson(url) {
  return new Promise((resolve, reject) => {
    http
      .get(url, (res) => {
        let data = '';
        res.on('data', (chunk) => (data += chunk));
        res.on('end', () => {
          try {
            resolve(JSON.parse(data));
          } catch (error) {
            reject(error);
          }
        });
      })
      .on('error', reject);
  });
}

(async () => {
  const deadline = Date.now() + 40_000;
  let pages;
  while (Date.now() < deadline) {
    try {
      pages = await getJson(`http://127.0.0.1:${port}/json/list`);
      if (pages && pages.length) break;
    } catch {
      // The WebView2 debug endpoint is not ready yet.
    }
    await sleep(500);
  }
  if (!pages || !pages.length) {
    console.error('NO_DEBUG_TARGET');
    process.exit(3);
  }

  const page = pages.find((item) => item.type === 'page') || pages[0];
  const ws = new WebSocket(page.webSocketDebuggerUrl);
  let id = 0;
  const pending = new Map();
  const events = [];

  ws.onmessage = (event) => {
    const message = JSON.parse(event.data);
    if (message.id && pending.has(message.id)) {
      pending.get(message.id)(message);
      pending.delete(message.id);
    } else if (message.method) {
      events.push(message);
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
  await send('Log.enable');

  const expected = mode === 'health' ? 'Foundation check' : 'Command failed';
  const readyDeadline = Date.now() + 30_000;
  let ready = false;
  while (Date.now() < readyDeadline) {
    const probe = await send('Runtime.evaluate', {
      expression: 'document.body ? document.body.innerText : ""',
      returnByValue: true,
    });
    const text = (probe.result && probe.result.result && probe.result.result.value) || '';
    if (text.includes(expected)) {
      ready = true;
      break;
    }
    await sleep(500);
  }

  const script = `
    (async () => {
      const invoke = window.__TAURI_INTERNALS__ && window.__TAURI_INTERNALS__.invoke;
      const results = {
        mode: ${JSON.stringify(mode)},
        domReady: ${ready},
        invokeAvailable: Boolean(invoke),
        lang: document.documentElement.lang,
        dir: document.documentElement.dir,
      };
      if (!invoke) return results;

      try {
        results.health = await invoke('app_health');
      } catch (error) {
        results.healthError = typeof error === 'string' ? error : JSON.stringify(error);
      }

      try {
        results.info = await invoke('app_info');
      } catch (error) {
        results.infoError = typeof error === 'string' ? error : JSON.stringify(error);
      }

      try {
        await document.fonts.load('16px "Noto Nastaliq Urdu"', 'اردو');
        results.fonts = {
          nastaliqLoaded: document.fonts.check('16px "Noto Nastaliq Urdu"', 'اردو'),
          naskhLoaded: document.fonts.check('16px "Noto Naskh Arabic"', 'اردو'),
        };
      } catch (error) {
        results.fontError = String(error);
      }

      // No filesystem plugin is registered or permitted. This must fail.
      try {
        results.fsProbe = await invoke('plugin:fs|read_text_file', { path: 'C:\\\\Windows\\\\win.ini' });
        results.fsProbeDenied = false;
      } catch (error) {
        results.fsProbeDenied = true;
        results.fsProbeError = String(error);
      }

      try {
        // A core window setter is not in the default capability set.
        results.windowProbe = await invoke('plugin:window|set_always_on_top', {
          label: 'main',
          value: true,
        });
        results.windowProbeDenied = false;
      } catch (error) {
        results.windowProbeDenied = true;
        results.windowProbeError = String(error);
      }

      results.bodyText = document.body.innerText;
      results.title = document.title;
      results.localStorage = Object.keys(localStorage);
      return results;
    })()
  `;

  const evaluated = await send('Runtime.evaluate', {
    expression: script,
    awaitPromise: true,
    returnByValue: true,
  });
  const value =
    evaluated.result && evaluated.result.result ? evaluated.result.result.value : evaluated;
  fs.writeFileSync(path.join(outDir, 'runtime-results.json'), JSON.stringify(value, null, 2));

  const sizeResult = await send('Runtime.evaluate', {
    expression:
      '({width: document.documentElement.scrollWidth, height: document.documentElement.scrollHeight})',
    returnByValue: true,
  });
  const size = sizeResult.result.result.value;
  await send('Emulation.setDeviceMetricsOverride', {
    width: Math.max(1024, size.width),
    height: Math.max(720, size.height),
    deviceScaleFactor: 1,
    mobile: false,
  });
  await sleep(300);
  const shot = await send('Page.captureScreenshot', {
    format: 'png',
    fromSurface: true,
    captureBeyondViewport: true,
  });
  if (shot.result && shot.result.data) {
    fs.writeFileSync(path.join(outDir, 'window.png'), Buffer.from(shot.result.data, 'base64'));
  }
  await send('Emulation.clearDeviceMetricsOverride');

  const uiText = await send('Runtime.evaluate', {
    expression: 'document.body.innerText',
    returnByValue: true,
  });
  fs.writeFileSync(
    path.join(outDir, 'ui-text.txt'),
    (uiText.result && uiText.result.result ? uiText.result.result.value : '') || '',
    'utf8',
  );

  const problems = events.filter(
    (event) => event.method === 'Runtime.exceptionThrown' || event.method === 'Log.entryAdded',
  );
  fs.writeFileSync(path.join(outDir, 'cdp-events.json'), JSON.stringify(problems, null, 2));
  console.log(`runtime_capture=ok mode=${mode} domReady=${ready}`);
  ws.close();
})();
