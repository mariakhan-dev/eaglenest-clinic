// Phase 9 runtime evidence (UI-driven)
const fs = require('fs');
const path = require('path');
const http = require('http');
const port = Number(process.argv[2] || 9237);
const outDir = process.argv[3];
if (!outDir) { console.error('usage'); process.exit(2); }
fs.mkdirSync(outDir, { recursive: true });
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
function getJson(url) { return new Promise((resolve, reject) => { http.get(url, (res) => { let data=''; res.on('data', c => data+=c); res.on('end', () => { try { resolve(JSON.parse(data)); } catch (e) { reject(e); } }); }).on('error', reject); }); }
(async () => {
  const deadline = Date.now() + 60000; let pages;
  while (Date.now() < deadline) { try { pages = await getJson(`http://127.0.0.1:${port}/json/list`); if (pages && pages.length) break; } catch {} await sleep(500); }
  if (!pages || !pages.length) { console.error('NO_DEBUG_TARGET'); process.exit(3); }
  const page = pages.find((item) => item.type === 'page') || pages[0];
  const ws = new WebSocket(page.webSocketDebuggerUrl);
  let id = 0; const pending = new Map();
  ws.onmessage = (event) => { const msg = JSON.parse(event.data); if (msg.id && pending.has(msg.id)) { const { resolve, reject } = pending.get(msg.id); pending.delete(msg.id); if (msg.error) reject(new Error(msg.error.message)); else resolve(msg.result); } };
  await new Promise((resolve, reject) => { ws.onopen = resolve; ws.onerror = reject; });
  function send(method, params = {}, sessionId) { const msg = { id: ++id, method, params }; if (sessionId) msg.sessionId = sessionId; ws.send(JSON.stringify(msg)); return new Promise((resolve, reject) => pending.set(id, { resolve, reject })); }
  async function evaluate(expression) { const r = await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true }); if (r.exceptionDetails) throw new Error(r.exceptionDetails.text + ' ' + JSON.stringify(r.exceptionDetails.exception || {})); return r.result.value; }
  async function screenshot(name) { const r = await send('Page.captureScreenshot', { format: 'png' }); fs.writeFileSync(path.join(outDir, name), Buffer.from(r.data, 'base64')); return name; }
  async function clickText(text) { return evaluate(`(() => { const els=[...document.querySelectorAll('button,a,input[type=submit],label,[role=tab]')]; const el=els.find(e => (e.innerText||e.value||'').trim().toLowerCase().includes(${JSON.stringify(text.toLowerCase())})); if(!el) return 'NOT_FOUND:'+${JSON.stringify(text)}; el.click(); return 'CLICKED:'+${JSON.stringify(text)}; })()`); }
  async function clickNav(label) { return evaluate(`(() => { const els=[...document.querySelectorAll('a,button,[role=link]')]; const el=els.find(e => (e.innerText||'').trim().toLowerCase().includes(${JSON.stringify(label.toLowerCase())})); if(!el) return 'NOT_FOUND'; el.click(); return 'CLICKED'; })()`); }
  async function bodyText() { return evaluate(`document.body.innerText.slice(0,9000)`); }
  async function setById(id, value) { return evaluate(`(() => { const el=document.getElementById(${JSON.stringify(id)}); if(!el) return 'NO:'+${JSON.stringify(id)}; const proto=el.tagName==='TEXTAREA'?HTMLTextAreaElement.prototype:HTMLInputElement.prototype; const set=Object.getOwnPropertyDescriptor(proto,'value').set; set.call(el, ${JSON.stringify(value)}); el.dispatchEvent(new Event('input',{bubbles:true})); el.dispatchEvent(new Event('change',{bubbles:true})); return 'OK'; })()`); }
  async function setByLabel(label, value) { return evaluate(`(() => { const labels=[...document.querySelectorAll('label')]; const l=labels.find(x => (x.innerText||'').trim().toLowerCase().includes(${JSON.stringify(label.toLowerCase())})); if(!l) return 'NO_LABEL:'+${JSON.stringify(label)}; let el=l.querySelector('input,textarea,select'); if(!el){ const id=l.getAttribute('for'); if(id) el=document.getElementById(id); } if(!el){ el=l.parentElement.querySelector('input,textarea,select'); } if(!el) return 'NO_INPUT:'+${JSON.stringify(label)}; const proto=el.tagName==='TEXTAREA'?HTMLTextAreaElement.prototype:(el.tagName==='SELECT'?HTMLSelectElement.prototype:HTMLInputElement.prototype); const set=Object.getOwnPropertyDescriptor(proto,'value').set; set.call(el, ${JSON.stringify(value)}); el.dispatchEvent(new Event('input',{bubbles:true})); el.dispatchEvent(new Event('change',{bubbles:true})); return 'OK'; })()`); }

  const results = { steps: [] };
  try {
    await send('Runtime.enable'); await send('Page.enable');
    await sleep(3000);
    await screenshot('01-setup.png');

    await setById('setup-clinic-name','EagleNest Clinic');
    await setById('setup-clinic-phone','+92 300 1234567');
    await setById('setup-clinic-address','Lahore');
    await setById('setup-clinic-registration','REG-1');
    await setById('setup-owner-name','Phase9 Owner');
    await setById('setup-username','owner9');
    await setById('setup-password','StrongPass!123');
    await setById('setup-password-confirm','StrongPass!123');
    await clickText('Create clinic');
    await sleep(2500);
    await screenshot('02-dashboard.png');

    // create patient + service + posted invoice + cash payment (for cash summary)
    await clickNav('Patients'); await sleep(1000);
    await setById('patient-full-name','Cash Patient');
    await setById('patient-phone','03009998887');
    await setById('patient-dob','1990-01-01');
    await setByLabel('Gender','male');
    await clickText('Save patient'); await sleep(1500);

    await clickNav('Billing'); await sleep(1500);
    await setByLabel('Service name','Consultation');
    await setByLabel('Category','consult');
    await setByLabel('Code','CONS');
    await setByLabel('Price','150000');
    await clickText('Save service'); await sleep(1000);
    await evaluate(`(() => { const sels=[...document.querySelectorAll('select')]; const sel=sels.find(s=>[...s.options].some(o=>o.text.includes('Cash Patient'))); if(!sel) return 'no'; const opt=[...sel.options].find(o=>o.text.includes('Cash Patient')); const set=Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set; set.call(sel,opt.value); sel.dispatchEvent(new Event('change',{bubbles:true})); return 'ok'; })()`);
    await sleep(800);
    await setByLabel('Description','Consultation');
    await setByLabel('Qty','1');
    await setByLabel('Unit price','150000');
    await setByLabel('Discount','0');
    await clickText('Save draft'); await sleep(1500);
    await clickText('Post invoice'); await sleep(1500);
    await setByLabel('Amount','100000');
    await evaluate(`(() => { const sels=[...document.querySelectorAll('select')]; const sel=sels.find(s=>{ const l=s.closest('label'); return l && (l.innerText||'').toLowerCase().includes('allocate'); }); if(!sel) return 'no'; const opt=[...sel.options].find(o=>o.text.includes('INV-') || o.text.toLowerCase().includes('due')); if(!opt) return 'noopt'; const set=Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set; set.call(sel,opt.value); sel.dispatchEvent(new Event('change',{bubbles:true})); return 'ok'; })()`);
    await clickText('Receive'); await sleep(1500);
    results.steps.push({ step:'billing_prepped', body:(await bodyText()).slice(0,1200) });

    // expenses
    await clickNav('Expenses'); await sleep(1500);
    await screenshot('03-expenses-empty.png');
    await setByLabel('Category name','Utilities');
    await clickText('Save category'); await sleep(1200);

    await evaluate(`(() => { const sels=[...document.querySelectorAll('select')]; const sel=sels.find(s=>[...s.options].some(o=>o.text.includes('Utilities'))); if(!sel) return 'no'; const opt=[...sel.options].find(o=>o.text.includes('Utilities')); const set=Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set; set.call(sel,opt.value); sel.dispatchEvent(new Event('change',{bubbles:true})); return 'ok'; })()`);
    await sleep(500);
    await setByLabel('Amount (minor)','20000');
    await setByLabel('Payee','WAPDA');
    await clickText('Post expense'); await sleep(1500);
    await screenshot('04-expense-posted.png');
    results.steps.push({ step:'expense_posted', body:(await bodyText()).slice(0,1500) });

    // open cash session
    await setByLabel('Opening amount','50000');
    await clickText('Open session'); await sleep(1500);
    await screenshot('05-cash-open.png');
    results.steps.push({ step:'cash_open', body:(await bodyText()).slice(0,1500) });

    // close with variance
    await setByLabel('Counted cash','129000');
    await setByLabel('Close reason','End of day count');
    await clickText('Close session'); await sleep(1500);
    await screenshot('06-cash-closed.png');
    results.steps.push({ step:'cash_closed', body:(await bodyText()).slice(0,1500) });

    fs.writeFileSync(path.join(outDir, 'runtime-results.json'), JSON.stringify(results, null, 2));
    console.log('RESULTS_WRITTEN');
  } catch (e) {
    results.error = String(e && e.stack || e);
    try { const r = await send('Page.captureScreenshot', { format: 'png' }); fs.writeFileSync(path.join(outDir, 'error.png'), Buffer.from(r.data, 'base64')); } catch {}
    fs.writeFileSync(path.join(outDir, 'runtime-results.json'), JSON.stringify(results, null, 2));
    console.error(e);
    process.exit(1);
  } finally { try { ws.close(); } catch {} }
})();
