// Drive the P0-8 Tauri proof window through the DevTools protocol.
// Usage: node scripts/capture-p0-8-runtime.js <port> <outDir>
const fs = require('fs');
const path = require('path');
const http = require('http');

const port = Number(process.argv[2] || 9225);
const outDir = process.argv[3];
if (!outDir) {
  console.error('usage: node capture-p0-8-runtime.js <port> <outDir>');
  process.exit(2);
}
fs.mkdirSync(outDir, { recursive: true });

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
  const deadline = Date.now() + 30000;
  let pages;
  while (Date.now() < deadline) {
    try {
      pages = await getJson(`http://127.0.0.1:${port}/json/list`);
      if (pages && pages.length) break;
    } catch {}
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

  const script = `
    (async () => {
      const invoke = window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke;
      if (!invoke) return { error: 'invoke unavailable' };
      const results = {};
      const zero = {
        activeConsultation: false, unsavedChanges: false, finalizingRecord: false,
        backupRunning: false, restoreRunning: false, printJobRunning: false
      };
      try {
        results.initial = await invoke('get_state');
        results.activeState = await invoke('set_workflow', {
          workflow: Object.assign({}, zero, { activeConsultation: true })
        });
        results.blockedByActive = await invoke('prepare_install');
        results.backup = await invoke('create_pre_update_backup');
        results.stillBlockedByActive = await invoke('prepare_install');
        results.idleState = await invoke('set_workflow', { workflow: zero });
        results.allowedAfterBackup = await invoke('prepare_install');
        try {
          results.update = await invoke('check_update');
        } catch (error) {
          results.updateError = String(error);
        }
        try {
          results.installOutcome = await invoke('install_update');
        } catch (error) {
          results.installError = String(error);
        }
        results.final = await invoke('get_state');
      } catch (error) {
        results.fatal = String(error);
      }
      return results;
    })()
  `;

  const evaluated = await send('Runtime.evaluate', {
    expression: script,
    awaitPromise: true,
    returnByValue: true,
  });
  const value = evaluated.result && evaluated.result.result ? evaluated.result.result.value : evaluated;
  fs.writeFileSync(path.join(outDir, 'runtime-results.json'), JSON.stringify(value, null, 2));

  // Refresh the page UI so the screenshot shows the post-proof state.
  await send('Runtime.evaluate', {
    expression: `document.getElementById('refresh') && document.getElementById('refresh').click()`,
    awaitPromise: true,
    returnByValue: true,
  });
  await sleep(1200);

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
  await sleep(400);
  const shot = await send('Page.captureScreenshot', {
    format: 'png',
    fromSurface: true,
    captureBeyondViewport: true,
  });
  if (shot.result && shot.result.data) {
    const target = path.join(outDir, 'p0-8-window.png');
    fs.writeFileSync(target, Buffer.from(shot.result.data, 'base64'));
    console.log(`screenshot=${target} ${size.width}x${size.height}`);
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

  const problems = events.filter((event) =>
    ['Runtime.exceptionThrown', 'Log.entryAdded'].includes(event.method),
  );
  fs.writeFileSync(path.join(outDir, 'cdp-events.json'), JSON.stringify(problems, null, 2));
  console.log('runtime_capture=ok');
  ws.close();
})();
