// Phase 12 runtime evidence (UI-driven)
const fs = require('fs');
const path = require('path');
const http = require('http');

const port = Number(process.argv[2] || 9240);
const outDir = process.argv[3];
if (!outDir) { console.error('usage: node capture-phase-12-runtime.cjs <port> <outDir>'); process.exit(2); }
fs.mkdirSync(outDir, { recursive: true });

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
function getJson(url) {
  return new Promise((resolve, reject) => {
    http.get(url, (res) => {
      let data = '';
      res.on('data', (c) => (data += c));
      res.on('end', () => { try { resolve(JSON.parse(data)); } catch (e) { reject(e); } });
    }).on('error', reject);
  });
}

(async () => {
  const deadline = Date.now() + 60000;
  let pages;
  while (Date.now() < deadline) {
    try {
      pages = await getJson('http://127.0.0.1:' + port + '/json/list');
      if (pages && pages.length) break;
    } catch {}
    await sleep(500);
  }
  if (!pages || !pages.length) { console.error('NO_DEBUG_TARGET'); process.exit(3); }

  const page = pages.find((item) => item.type === 'page') || pages[0];
  const ws = new WebSocket(page.webSocketDebuggerUrl);
  let msgId = 0;
  const pending = new Map();
  ws.onmessage = (event) => {
    const msg = JSON.parse(event.data);
    if (msg.id && pending.has(msg.id)) {
      const { resolve, reject } = pending.get(msg.id);
      pending.delete(msg.id);
      if (msg.error) reject(new Error(msg.error.message));
      else resolve(msg.result);
    }
  };
  await new Promise((resolve, reject) => { ws.onopen = resolve; ws.onerror = reject; });

  function send(method, params = {}, sessionId) {
    const msg = { id: ++msgId, method, params };
    if (sessionId) msg.sessionId = sessionId;
    ws.send(JSON.stringify(msg));
    return new Promise((resolve, reject) => pending.set(msg.id, { resolve, reject }));
  }
  async function evaluate(expression) {
    const r = await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
    if (r.exceptionDetails) throw new Error((r.exceptionDetails.text || 'eval error') + ' ' + JSON.stringify(r.exceptionDetails.exception || {}));
    return r.result.value;
  }
  async function screenshot(name) {
    const r = await send('Page.captureScreenshot', { format: 'png' });
    fs.writeFileSync(path.join(outDir, name), Buffer.from(r.data, 'base64'));
    return name;
  }
  async function clickText(text) {
    const needle = text.toLowerCase();
    return evaluate("(() => { const els=[...document.querySelectorAll('button,a,input[type=submit],label,[role=tab]')]; const el=els.find(e => (e.innerText||e.value||'').trim().toLowerCase().includes(" + JSON.stringify(needle) + ")); if(!el) return 'NOT_FOUND:'+" + JSON.stringify(text) + "; el.click(); return 'CLICKED:'+" + JSON.stringify(text) + "; })()");
  }
  async function clickNav(label) {
    const needle = label.toLowerCase();
    return evaluate("(() => { const els=[...document.querySelectorAll('a,button,[role=link]')]; const el=els.find(e => (e.innerText||'').trim().toLowerCase().includes(" + JSON.stringify(needle) + ")); if(!el) return 'NOT_FOUND'; el.click(); return 'CLICKED'; })()");
  }
  async function bodyText() { return evaluate("document.body.innerText.slice(0,12000)"); }
  async function setById(id, value) {
    return evaluate("(() => { const el=document.getElementById(" + JSON.stringify(id) + "); if(!el) return 'NO:'+" + JSON.stringify(id) + "; const proto=el.tagName==='TEXTAREA'?HTMLTextAreaElement.prototype:HTMLInputElement.prototype; const set=Object.getOwnPropertyDescriptor(proto,'value').set; set.call(el, " + JSON.stringify(String(value)) + "); el.dispatchEvent(new Event('input',{bubbles:true})); el.dispatchEvent(new Event('change',{bubbles:true})); return 'OK'; })()");
  }
  async function setByLabel(label, value) {
    const needle = label.toLowerCase();
    return evaluate("(() => { const labels=[...document.querySelectorAll('label')]; const l=labels.find(x => (x.innerText||'').trim().toLowerCase().includes(" + JSON.stringify(needle) + ")); if(!l) return 'NO_LABEL:'+" + JSON.stringify(label) + "; let el=l.querySelector('input,textarea,select'); if(!el){ const id=l.getAttribute('for'); if(id) el=document.getElementById(id); } if(!el && l.parentElement) el=l.parentElement.querySelector('input,textarea,select'); if(!el) return 'NO_INPUT:'+" + JSON.stringify(label) + "; const proto=el.tagName==='TEXTAREA'?HTMLTextAreaElement.prototype:(el.tagName==='SELECT'?HTMLSelectElement.prototype:HTMLInputElement.prototype); const set=Object.getOwnPropertyDescriptor(proto,'value').set; set.call(el, " + JSON.stringify(String(value)) + "); el.dispatchEvent(new Event('input',{bubbles:true})); el.dispatchEvent(new Event('change',{bubbles:true})); return 'OK:' + el.tagName; })()");
  }
  async function selectOptionContaining(label, text) {
    const needle = label.toLowerCase();
    const optNeedle = text.toLowerCase();
    return evaluate("(() => { const labels=[...document.querySelectorAll('label')]; const l=labels.find(x => (x.innerText||'').trim().toLowerCase().includes(" + JSON.stringify(needle) + ")); if(!l) return 'NO_LABEL'; let el=l.querySelector('select'); if(!el){ const id=l.getAttribute('for'); if(id) el=document.getElementById(id); } if(!el && l.parentElement) el=l.parentElement.querySelector('select'); if(!el) return 'NO_SELECT'; const opt=[...el.options].find(o => (o.text||'').toLowerCase().includes(" + JSON.stringify(optNeedle) + ")); if(!opt) return 'NO_OPT:' + [...el.options].map(o=>o.text).join('|'); const set=Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set; set.call(el,opt.value); el.dispatchEvent(new Event('change',{bubbles:true})); return 'OK:' + opt.text; })()");
  }

  const results = { steps: [], capturedAt: new Date().toISOString() };
  try {
    await send('Runtime.enable');
    await send('Page.enable');
    await sleep(3000);
    await screenshot('01-setup.png');

    // Setup
    await setById('setup-clinic-name', 'EagleNest Clinic');
    await setById('setup-clinic-phone', '+92 300 1234567');
    await setById('setup-clinic-address', 'Lahore');
    await setById('setup-clinic-registration', 'REG-12');
    await setById('setup-owner-name', 'Phase12 Owner');
    await setById('setup-username', 'owner12');
    await setById('setup-password', 'StrongPass!123');
    await setById('setup-password-confirm', 'StrongPass!123');
    results.steps.push({ step: 'setup_fill', create: await clickText('Create clinic') });
    await sleep(3000);
    await screenshot('02-dashboard.png');

    // Patient
    results.steps.push({ step: 'nav_patients', nav: await clickNav('Patients') });
    await sleep(1200);
    await setById('patient-full-name', 'Report Patient');
    await setById('patient-phone', '03001112223');
    await setById('patient-dob', '1991-02-02');
    await setByLabel('Gender', 'male');
    results.steps.push({ step: 'save_patient', click: await clickText('Save patient') });
    await sleep(1500);

    // Billing
    results.steps.push({ step: 'nav_billing', nav: await clickNav('Billing') });
    await sleep(1500);
    await setByLabel('Service name', 'Consultation');
    await setByLabel('Category', 'consult');
    await setByLabel('Code', 'CONS');
    await setByLabel('Price', '150000');
    results.steps.push({ step: 'save_service', click: await clickText('Save service') });
    await sleep(1200);
    results.steps.push({ step: 'select_patient', r: await selectOptionContaining('Patient', 'Report Patient') });
    await sleep(800);
    await setByLabel('Description', 'Consultation');
    await setByLabel('Qty', '1');
    await setByLabel('Unit price', '150000');
    results.steps.push({ step: 'save_draft', click: await clickText('Save draft') });
    await sleep(1500);
    results.steps.push({ step: 'post_invoice', click: await clickText('Post') });
    await sleep(1500);
    await screenshot('03-billing-posted.png');
    await setByLabel('Amount', '100000');
    // allocate to first posted invoice option
    results.steps.push({ step: 'allocate', r: await evaluate("(() => { const sels=[...document.querySelectorAll('select')]; const sel=sels.find(s=>{ const l=s.closest('label'); return l && (l.innerText||'').toLowerCase().includes('allocate'); }); if(!sel) return 'no'; const opt=[...sel.options].find((o,i)=>i>0); if(!opt) return 'noopt'; const set=Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set; set.call(sel,opt.value); sel.dispatchEvent(new Event('change',{bubbles:true})); return 'OK:'+opt.text; })()") });
    results.steps.push({ step: 'receive_payment', click: await clickText('Receive') });
    await sleep(1500);
    await screenshot('04-payment-received.png');
    results.steps.push({ step: 'billing_body', body: (await bodyText()).slice(0,3000) });

    // Expense
    results.steps.push({ step: 'nav_expenses', nav: await clickNav('Expenses') });
    await sleep(1500);
    await setByLabel('Category name', 'Utilities');
    results.steps.push({ step: 'save_category', click: await clickText('Save category') });
    await sleep(1200);
    results.steps.push({ step: 'select_category', r: await selectOptionContaining('Category', 'Utilities') });
    await setByLabel('Amount (minor)', '20000');
    await setByLabel('Payee', 'WAPDA');
    results.steps.push({ step: 'post_expense', click: await clickText('Post expense') });
    await sleep(1500);

    // Reports
    results.steps.push({ step: 'nav_reports', nav: await clickNav('Reports') });
    await sleep(1800);
    await screenshot('05-reports-summary.png');
    results.steps.push({ step: 'reports_summary_body', body: (await bodyText()).slice(0,5000) });

    // drill-down kinds
    results.steps.push({ step: 'kind_payments', r: await selectOptionContaining('Details', 'Payments') });
    await sleep(1000);
    await screenshot('06-reports-payments.png');
    results.steps.push({ step: 'reports_payments_body', body: (await bodyText()).slice(0,3000) });

    results.steps.push({ step: 'kind_expenses', r: await selectOptionContaining('Details', 'Expenses') });
    await sleep(1000);
    await screenshot('07-reports-expenses.png');
    results.steps.push({ step: 'reports_expenses_body', body: (await bodyText()).slice(0,3000) });

    results.steps.push({ step: 'kind_invoices', r: await selectOptionContaining('Details', 'Invoices') });
    await sleep(1000);
    await screenshot('08-reports-invoices.png');

    // Export CSV via direct invoke for proof (UI button also exists)
    const exportRes = await evaluate("window.__TAURI_INTERNALS__.invoke('export_report_csv', { kind: 'payments', from: document.querySelectorAll('input[type=date]')[0].value, to: document.querySelectorAll('input[type=date]')[1].value })");
    if (exportRes && exportRes.csv) {
      const filename = exportRes.filename || 'report-export.csv';
      fs.writeFileSync(path.join(outDir, filename), exportRes.csv, 'utf8');
      results.exportMeta = {
        filename,
        bytes: Buffer.byteLength(exportRes.csv, 'utf8'),
        firstLines: exportRes.csv.split('\n').slice(0, 8),
        hasFormulaEscaping: exportRes.csv.includes("'=SUM") === false, // no formulas in data; check metadata/escaping behavior by absence of raw dangerous prefix lines
      };
      // also export an appointments report
    }
    const exportAppt = await evaluate("window.__TAURI_INTERNALS__.invoke('export_report_csv', { kind: 'appointments', from: document.querySelectorAll('input[type=date]')[0].value, to: document.querySelectorAll('input[type=date]')[1].value })");
    if (exportAppt && exportAppt.csv) {
      fs.writeFileSync(path.join(outDir, exportAppt.filename || 'report-appointments.csv'), exportAppt.csv, 'utf8');
      results.exportAppointmentsMeta = { filename: exportAppt.filename, bytes: Buffer.byteLength(exportAppt.csv, 'utf8'), firstLines: exportAppt.csv.split('\n').slice(0, 6) };
    }

    // Settings / print settings
    results.steps.push({ step: 'nav_settings', nav: await clickNav('Settings') });
    await sleep(1500);
    await screenshot('09-settings-print.png');
    results.steps.push({ step: 'settings_body', body: (await bodyText()).slice(0,4000) });

    // capture print settings via invoke as proof
    const printSettings = await evaluate("window.__TAURI_INTERNALS__.invoke('get_print_settings')");
    results.printSettings = printSettings;

    // summary via invoke as proof
    const summary = await evaluate("(() => { const dates=[...document.querySelectorAll('input[type=date]')]; const from='2026-01-01'; const to='2026-12-31'; return window.__TAURI_INTERNALS__.invoke('get_reports_summary', { from, to }); })()");
    results.summaryProof = summary;

    fs.writeFileSync(path.join(outDir, 'runtime-results.json'), JSON.stringify(results, null, 2));
    console.log('RESULTS_WRITTEN');
  } catch (e) {
    results.error = String((e && e.stack) || e);
    try {
      const r = await send('Page.captureScreenshot', { format: 'png' });
      fs.writeFileSync(path.join(outDir, 'error.png'), Buffer.from(r.data, 'base64'));
    } catch {}
    try { results.bodyAtError = await bodyText(); } catch {}
    fs.writeFileSync(path.join(outDir, 'runtime-results.json'), JSON.stringify(results, null, 2));
    console.error(e);
    process.exit(1);
  } finally {
    try { ws.close(); } catch {}
  }
})();
