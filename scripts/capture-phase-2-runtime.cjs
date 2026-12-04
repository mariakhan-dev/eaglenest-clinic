// Phase 2 native runtime evidence: first-run setup through the real UI, then
// login, lock/unlock, permission-backed reads, and audit rows through the
// typed command boundary. Usage:
//   node scripts/capture-phase-2-runtime.cjs <port> <outDir>
const fs = require('fs');
const path = require('path');
const http = require('http');

const port = Number(process.argv[2] || 9230);
const outDir = process.argv[3];
if (!outDir) {
  console.error('usage: node capture-phase-2-runtime.cjs <port> <outDir>');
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

  async function evaluate(expression, awaitPromise = false) {
    const response = await send('Runtime.evaluate', {
      expression,
      awaitPromise,
      returnByValue: true,
    });
    if (response.result && response.result.exceptionDetails) {
      throw new Error(JSON.stringify(response.result.exceptionDetails));
    }
    return response.result && response.result.result ? response.result.result.value : undefined;
  }

  async function bodyText() {
    return (await evaluate('document.body ? document.body.innerText : ""')) || '';
  }

  async function waitForText(text, timeout = 30_000) {
    const until = Date.now() + timeout;
    while (Date.now() < until) {
      if ((await bodyText()).includes(text)) return true;
      await sleep(400);
    }
    return false;
  }

  async function screenshot(name) {
    const size = await evaluate(
      '({width: document.documentElement.scrollWidth, height: document.documentElement.scrollHeight})',
    );
    await send('Emulation.setDeviceMetricsOverride', {
      width: Math.max(1100, size.width),
      height: Math.max(760, size.height),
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
      fs.writeFileSync(path.join(outDir, name), Buffer.from(shot.result.data, 'base64'));
    }
    await send('Emulation.clearDeviceMetricsOverride');
  }

  await new Promise((resolve) => (ws.onopen = resolve));
  await send('Page.enable');
  await send('Runtime.enable');
  await send('Log.enable');

  const setupVisible = await waitForText('Set up this clinic');
  if (!setupVisible) {
    console.error('SETUP_SCREEN_NOT_FOUND');
    console.error((await bodyText()).slice(0, 500));
    process.exit(4);
  }
  await screenshot('setup.png');
  fs.writeFileSync(path.join(outDir, 'setup-ui.txt'), await bodyText(), 'utf8');

  const filled = await evaluate(`
    (() => {
      const setValue = (id, value) => {
        const element = document.getElementById(id);
        if (!element) throw new Error('missing input: ' + id);
        const prototype = element instanceof HTMLTextAreaElement
          ? HTMLTextAreaElement.prototype
          : HTMLInputElement.prototype;
        const setter = Object.getOwnPropertyDescriptor(prototype, 'value').set;
        setter.call(element, value);
        element.dispatchEvent(new Event('input', { bubbles: true }));
      };
      setValue('setup-clinic-name', 'EagleNest Clinic');
      setValue('setup-clinic-phone', '+92 300 1234567');
      setValue('setup-clinic-address', '12 Mall Road, Lahore');
      setValue('setup-clinic-registration', 'PMDC-12345');
      setValue('setup-owner-name', 'Dr Ayesha Khan');
      setValue('setup-username', 'owner');
      setValue('setup-password', 'Clinic2026!');
      setValue('setup-password-confirm', 'Clinic2026!');
      const submit = document.querySelector('form.auth-card button[type="submit"]');
      if (!submit) throw new Error('submit button missing');
      submit.click();
      return true;
    })()
  `);
  if (!filled) {
    console.error('SETUP_FORM_FILL_FAILED');
    process.exit(5);
  }

  const dashboardVisible = await waitForText('Clinic overview', 40_000);
  if (!dashboardVisible) {
    console.error('DASHBOARD_NOT_REACHED');
    console.error((await bodyText()).slice(0, 800));
    process.exit(6);
  }
  await sleep(800);
  await screenshot('dashboard.png');
  fs.writeFileSync(path.join(outDir, 'dashboard-ui.txt'), await bodyText(), 'utf8');

  const urduClicked = await evaluate(`
    (() => {
      const button = Array.from(document.querySelectorAll('button')).find(
        (element) => element.textContent.trim() === 'اردو',
      );
      if (!button) return false;
      button.click();
      return true;
    })()
  `);
  const urduVisible = urduClicked ? await waitForText('کلینک کا جائزہ', 15_000) : false;
  const urduState = await evaluate('({ lang: document.documentElement.lang, dir: document.documentElement.dir })');
  await screenshot('dashboard-urdu.png');
  fs.writeFileSync(path.join(outDir, 'dashboard-urdu-ui.txt'), await bodyText(), 'utf8');

  const englishClicked = urduVisible
    ? await evaluate(`
        (() => {
          const button = Array.from(document.querySelectorAll('button')).find(
            (element) => element.textContent.trim() === 'English',
          );
          if (!button) return false;
          button.click();
          return true;
        })()
      `)
    : false;
  const englishVisible = englishClicked ? await waitForText('Clinic overview', 15_000) : false;

  async function openPage(navLabel, expectedText, fileStem) {
    const clicked = await evaluate(`
      (() => {
        const button = Array.from(document.querySelectorAll('button')).find(
          (element) => element.textContent.trim() === ${JSON.stringify(navLabel)},
        );
        if (!button) return false;
        button.click();
        return true;
      })()
    `);
    if (!clicked) return { clicked: false, visible: false };
    const visible = await waitForText(expectedText, 20_000);
    await sleep(600);
    await screenshot(`${fileStem}.png`);
    fs.writeFileSync(path.join(outDir, `${fileStem}-ui.txt`), await bodyText(), 'utf8');
    return { clicked: true, visible };
  }

  const usersPage = await openPage('Users & roles', 'Create accounts and control who can sign in', 'users');
  const auditPage = await openPage('Audit log', 'Append-only record of security and administration events', 'audit');
  const settingsPage = await openPage('Clinic settings', 'Session security', 'settings');

  const pageVisits = { usersPage, auditPage, settingsPage };
  const languageProbe = {
    urduClicked,
    urduVisible,
    urduLang: urduState.lang,
    urduDir: urduState.dir,
    englishClicked,
    englishVisible,
  };

  const probe = await evaluate(`
    (async () => {
      const invoke = window.__TAURI_INTERNALS__ && window.__TAURI_INTERNALS__.invoke;
      const call = async (name, args) => {
        try {
          return { ok: true, value: await invoke(name, args) };
        } catch (error) {
          return { ok: false, error };
        }
      };
      const results = { invokeAvailable: Boolean(invoke) };
      if (!invoke) return results;

      results.lang = document.documentElement.lang;
      results.dir = document.documentElement.dir;
      results.setupStatus = await call('setup_status');
      results.secondSetup = await call('complete_setup', {
        request: {
          clinicName: 'EagleNest Clinic',
          clinicPhone: '+92 300 1234567',
          clinicAddress: '12 Mall Road, Lahore',
          registrationText: 'PMDC-12345',
          ownerName: 'Dr Ayesha Khan',
          username: 'owner',
          password: 'Clinic2026!',
          passwordConfirm: 'Clinic2026!',
        },
      });
      results.summary = await call('dashboard_summary');
      results.users = await call('list_users');
      results.roles = await call('list_roles');
      results.audit = await call('list_audit', { search: null, outcome: null, limit: 50 });
      results.profile = await call('get_clinic_profile');
      results.security = await call('get_security_settings');
      results.badLogin = await call('login', { username: 'owner', password: 'WrongPass9' });
      results.lock = await call('lock_session', { reason: 'manual' });
      results.lockedStatus = await call('session_status');
      results.badUnlock = await call('unlock_session', { password: 'WrongPass9' });
      results.goodUnlock = await call('unlock_session', { password: 'Clinic2026!' });
      results.auditAfter = await call('list_audit', { search: null, outcome: null, limit: 20 });
      results.logout = await call('logout');
      results.signedOutStatus = await call('session_status');
      results.goodLogin = await call('login', { username: 'owner', password: 'Clinic2026!' });
      results.finalStatus = await call('session_status');

      try {
        await Promise.all([
          document.fonts.load('16px "Noto Nastaliq Urdu"', 'اردو'),
          document.fonts.load('16px "Noto Naskh Arabic"', 'اردو'),
        ]);
        results.fonts = {
          nastaliqLoaded: document.fonts.check('16px "Noto Nastaliq Urdu"', 'اردو'),
          naskhLoaded: document.fonts.check('16px "Noto Naskh Arabic"', 'اردو'),
        };
      } catch (error) {
        results.fontError = String(error);
      }

      return results;
    })()
  `, true);

  fs.writeFileSync(
    path.join(outDir, 'runtime-results.json'),
    JSON.stringify({ ...probe, languageProbe, pageVisits }, null, 2),
    'utf8',
  );

  fs.writeFileSync(
    path.join(outDir, 'final-ui.txt'),
    await bodyText(),
    'utf8',
  );

  const problems = events.filter(
    (event) => event.method === 'Runtime.exceptionThrown' || event.method === 'Log.entryAdded',
  );
  fs.writeFileSync(path.join(outDir, 'cdp-events.json'), JSON.stringify(problems, null, 2));

  console.log('runtime_capture=ok mode=phase-2');
  ws.close();
})();
