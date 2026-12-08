// Phase 7 runtime evidence (UI-driven)
const fs = require('fs');
const path = require('path');
const http = require('http');
const port = Number(process.argv[2] || 9235);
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
  async function bodyText() { return evaluate(`document.body.innerText.slice(0,8000)`); }
  async function setById(id, value) { return evaluate(`(() => { const el=document.getElementById(${JSON.stringify(id)}); if(!el) return 'NO:'+${JSON.stringify(id)}; const proto=el.tagName==='TEXTAREA'?HTMLTextAreaElement.prototype:HTMLInputElement.prototype; const set=Object.getOwnPropertyDescriptor(proto,'value').set; set.call(el, ${JSON.stringify(value)}); el.dispatchEvent(new Event('input',{bubbles:true})); el.dispatchEvent(new Event('change',{bubbles:true})); return 'OK'; })()`); }
  async function setByLabel(label, value) { return evaluate(`(() => { const labels=[...document.querySelectorAll('label')]; const l=labels.find(x => (x.innerText||'').trim().toLowerCase().includes(${JSON.stringify(label.toLowerCase())})); if(!l) return 'NO_LABEL:'+${JSON.stringify(label)}; let el=l.querySelector('input,textarea,select'); if(!el){ const id=l.getAttribute('for'); if(id) el=document.getElementById(id); } if(!el){ el=l.parentElement.querySelector('input,textarea,select'); } if(!el) return 'NO_INPUT:'+${JSON.stringify(label)}; const proto=el.tagName==='TEXTAREA'?HTMLTextAreaElement.prototype:(el.tagName==='SELECT'?HTMLSelectElement.prototype:HTMLInputElement.prototype); const set=Object.getOwnPropertyDescriptor(proto,'value').set; set.call(el, ${JSON.stringify(value)}); el.dispatchEvent(new Event('input',{bubbles:true})); el.dispatchEvent(new Event('change',{bubbles:true})); return 'OK'; })()`); }
  async function waitFor(text, ms=10000){ const end=Date.now()+ms; while(Date.now()<end){ const b=await bodyText(); if(b.toLowerCase().includes(text.toLowerCase())) return true; await sleep(300);} return false; }

  const results = { steps: [] };
  try {
    await send('Runtime.enable'); await send('Page.enable');
    await sleep(3000);
    await screenshot('01-setup.png');

    // setup
    await setById('setup-clinic-name','EagleNest Clinic');
    await setById('setup-clinic-phone','+92 300 1234567');
    await setById('setup-clinic-address','Lahore');
    await setById('setup-clinic-registration','REG-1');
    await setById('setup-owner-name','Phase7 Owner');
    await setById('setup-username','owner7');
    await setById('setup-password','StrongPass!123');
    await setById('setup-password-confirm','StrongPass!123');
    await clickText('Create clinic');
    await sleep(2500);
    await screenshot('02-dashboard.png');
    results.steps.push({ step:'setup', body:(await bodyText()).slice(0,500) });

    // create patient
    await clickNav('Patients'); await sleep(1000);
    await setById('patient-full-name','Nadia Result');
    await setById('patient-phone','03002233445');
    await setById('patient-dob','1992-05-01');
    await setByLabel('Gender','female');
    await clickText('Save patient');
    await sleep(1500);
    results.steps.push({ step:'patient_created', body:(await bodyText()).slice(0,500) });

    // investigations
    await clickNav('Investigations'); await sleep(1500);
    await screenshot('03-investigations-empty.png');

    // add catalog item
    await setByLabel('Test name','CBC');
    await setByLabel('Category','laboratory');
    await clickText('Add test');
    await sleep(1200);

    // select patient
    await evaluate(`(() => { const sels=[...document.querySelectorAll('select')]; const sel=sels.find(s=>[...s.options].some(o=>o.text.includes('Nadia'))); if(!sel) return 'no'; const opt=[...sel.options].find(o=>o.text.includes('Nadia')); const set=Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set; set.call(sel,opt.value); sel.dispatchEvent(new Event('change',{bubbles:true})); return 'ok:'+opt.text; })()`);
    await sleep(800);

    // order: pick catalog checkbox/item and create
    await evaluate(`(() => { const cbs=[...document.querySelectorAll('input[type=checkbox]')]; const cb=cbs.find(c=>{ const l=c.closest('label'); return l && (l.innerText||'').includes('CBC'); }); if(cb){ cb.click(); return 'checked'; } return 'no'; })()`);
    await setByLabel('Clinical indication','Fever workup');
    await clickText('Create order');
    await sleep(1500);
    await screenshot('04-order-created.png');
    results.steps.push({ step:'order_created', body:(await bodyText()).slice(0,1500) });

    // add result - find result inputs
    await setByLabel('Summary','Hb 12.5');
    await setByLabel('Observed','2030-01-20');
    await setByLabel('Facility','Lab One');
    await clickText('Save result');
    await sleep(1500);
    await screenshot('05-result-added.png');
    results.steps.push({ step:'result_added', body:(await bodyText()).slice(0,1500) });

    // review
    await clickText('Mark reviewed');
    await sleep(1500);
    await screenshot('06-reviewed.png');
    results.steps.push({ step:'reviewed', body:(await bodyText()).slice(0,1500) });

    // document
    await setByLabel('Title','Referral Letter');
    await setByLabel('Body','Please review Nadia Result.');
    await clickText('Save draft');
    await sleep(1200);
    await screenshot('07-doc-draft.png');
    await clickText('Finalize');
    await sleep(1200);
    await screenshot('08-doc-finalized.png');
    await setByLabel('Reason','Corrected details');
    await setByLabel('Body','Please review Nadia Result urgently.');
    await clickText('Amend');
    await sleep(1200);
    await screenshot('09-doc-amended.png');
    results.steps.push({ step:'document_amended', body:(await bodyText()).slice(0,2000) });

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
