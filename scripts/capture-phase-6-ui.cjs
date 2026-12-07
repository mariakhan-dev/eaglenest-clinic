// Phase 6 runtime evidence (UI-driven)
const fs = require('fs');
const path = require('path');
const http = require('http');
const port = Number(process.argv[2] || 9234);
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
  async function clickText(text) { return evaluate(`(() => { const els=[...document.querySelectorAll('button,a,input[type=submit],label')]; const el=els.find(e => (e.innerText||e.value||'').trim().toLowerCase().includes(${JSON.stringify(text.toLowerCase())})); if(!el) return 'NOT_FOUND:'+${JSON.stringify(text)}; el.click(); return 'CLICKED:'+${JSON.stringify(text)}; })()`); }
  async function clickNav(label) { return evaluate(`(() => { const els=[...document.querySelectorAll('a,button,[role=link]')]; const el=els.find(e => (e.innerText||'').trim().toLowerCase().includes(${JSON.stringify(label.toLowerCase())})); if(!el) return 'NOT_FOUND'; el.click(); return 'CLICKED'; })()`); }
  async function bodyText() { return evaluate(`document.body.innerText.slice(0,6000)`); }
  async function setById(id, value) { return evaluate(`(() => { const el=document.getElementById(${JSON.stringify(id)}); if(!el) return 'NO'; const proto=el.tagName==='TEXTAREA'?HTMLTextAreaElement.prototype:HTMLInputElement.prototype; const set=Object.getOwnPropertyDescriptor(proto,'value').set; set.call(el, ${JSON.stringify(value)}); el.dispatchEvent(new Event('input',{bubbles:true})); el.dispatchEvent(new Event('change',{bubbles:true})); return 'OK'; })()`); }
  async function setByLabel(label, value) { return evaluate(`(() => { const labels=[...document.querySelectorAll('label')]; const l=labels.find(x => (x.innerText||'').trim().toLowerCase().includes(${JSON.stringify(label.toLowerCase())})); if(!l) return 'NO_LABEL'; let el=l.querySelector('input,textarea,select'); if(!el){ const id=l.getAttribute('for'); if(id) el=document.getElementById(id); } if(!el){ el=l.parentElement.querySelector('input,textarea,select'); } if(!el) return 'NO_INPUT'; const proto=el.tagName==='TEXTAREA'?HTMLTextAreaElement.prototype:(el.tagName==='SELECT'?HTMLSelectElement.prototype:HTMLInputElement.prototype); const set=Object.getOwnPropertyDescriptor(proto,'value').set; set.call(el, ${JSON.stringify(value)}); el.dispatchEvent(new Event('input',{bubbles:true})); el.dispatchEvent(new Event('change',{bubbles:true})); return 'OK'; })()`); }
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
    await setById('setup-owner-name','Phase6 Owner');
    await setById('setup-username','owner6');
    await setById('setup-password','StrongPass!123');
    await setById('setup-password-confirm','StrongPass!123');
    await clickText('Create clinic');
    await sleep(2500);
    await screenshot('02-dashboard.png');
    results.steps.push({ step:'setup', body: (await bodyText()).slice(0,300) });

    // add medicine in settings
    await clickNav('Settings'); await sleep(1200);
    await setByLabel('Display name','Amoxicillin');
    await setByLabel('Generic name','amoxicillin');
    await setByLabel('Strength','500mg');
    await setByLabel('Form','capsule');
    await setByLabel('Route','oral');
    await setByLabel('Default instructions','Complete course');
    // find save/add medicine button
    await clickText('Add medicine');
    await sleep(1200);
    // prescription settings
    await setByLabel('Paper size','A5');
    await setByLabel('Footer text','Bring this prescription on follow-up. Review warnings before dispensing.');
    await clickText('Save'); // save prescription settings button - may need to be specific
    await sleep(1000);
    await screenshot('03-settings-medicine.png');
    results.steps.push({ step:'settings', body: (await bodyText()).slice(0,1500) });

    // create patient
    await clickNav('Patients'); await sleep(1000);
    await setByLabel('Full name','Ali Rx Patient');
    await setByLabel('Phone','03001234567');
    await setByLabel('Date of birth','1990-01-01');
    // gender select
    await evaluate(`(() => { const labels=[...document.querySelectorAll('label')]; const l=labels.find(x=>(x.innerText||'').toLowerCase().includes('gender')); if(!l) return 'no'; let el=l.querySelector('select'); if(!el) el=l.parentElement.querySelector('select'); if(!el) return 'no'; const set=Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set; set.call(el,'male'); el.dispatchEvent(new Event('change',{bubbles:true})); return 'ok'; })()`);
    await clickText('Save patient');
    await sleep(1500);
    // add allergy alert
    await evaluate(`(() => { const el=[...document.querySelectorAll('button,div,td,a,tr')].find(e=> (e.innerText||'').includes('Ali Rx Patient')); if(el){el.click(); return 'ok';} return 'no'; })()`);
    await sleep(1000);
    await evaluate(`(() => { const labels=[...document.querySelectorAll('label')]; const byL=(t,v)=>{ const l=labels.find(x=>(x.innerText||'').trim().toLowerCase().includes(t.toLowerCase())); if(!l) return 'no'; let el=l.querySelector('input,textarea,select'); if(!el){const id=l.getAttribute('for'); if(id) el=document.getElementById(id);} if(!el) el=l.parentElement.querySelector('input,textarea,select'); if(!el) return 'no'; const proto=el.tagName==='TEXTAREA'?HTMLTextAreaElement.prototype:(el.tagName==='SELECT'?HTMLSelectElement.prototype:HTMLInputElement.prototype); const set=Object.getOwnPropertyDescriptor(proto,'value').set; set.call(el,v); el.dispatchEvent(new Event('input',{bubbles:true})); el.dispatchEvent(new Event('change',{bubbles:true})); return 'ok'; }; return [byL('Alert type','allergy'), byL('Alert text','amoxicillin')]; })()`);
    await clickText('Add alert');
    await sleep(1000);
    await screenshot('04-patient-allergy.png');
    results.steps.push({ step:'patient', body: (await bodyText()).slice(0,1000) });

    // appointment
    await clickNav('Appointments'); await sleep(1000);
    await evaluate(`(() => { const sel=[...document.querySelectorAll('select')].find(s=>[...s.options].some(o=>o.text.includes('Ali Rx Patient'))); if(!sel) return 'no'; const opt=[...sel.options].find(o=>o.text.includes('Ali Rx Patient')); Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set.call(sel,opt.value); sel.dispatchEvent(new Event('change',{bubbles:true})); return 'ok'; })()`);
    await setByLabel('Date','2030-01-20');
    await setByLabel('Time','09:00');
    await setByLabel('Reason','Fever');
    await clickText('Book');
    await sleep(1500);
    results.steps.push({ step:'appointment', body: (await bodyText()).slice(0,500) });

    // encounter
    await clickNav('Encounters'); await sleep(1000);
    await evaluate(`(() => { const sel=[...document.querySelectorAll('select')].find(s=>[...s.options].some(o=>o.text.includes('Ali Rx Patient'))); if(!sel) return 'no'; const opt=[...sel.options].find(o=>o.text.includes('Ali Rx Patient')); Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set.call(sel,opt.value); sel.dispatchEvent(new Event('change',{bubbles:true})); return 'ok'; })()`);
    await sleep(500);
    await clickText('Start encounter');
    await sleep(1200);
    await setByLabel('Chief complaint','Fever and cough');
    await setByLabel('Diagnosis','Upper respiratory infection');
    await setByLabel('Plan','Rest and medication');
    await clickText('Save draft');
    await sleep(1200);
    await clickText('Finalize encounter');
    await sleep(800);
    // confirm
    await evaluate(`(() => { const btn=[...document.querySelectorAll('button')].find(b=>(b.innerText||'').toLowerCase().includes('confirm') || (b.innerText||'').toLowerCase().includes('finalize')); if(btn){btn.click(); return btn.innerText;} return 'no'; })()`);
    await sleep(1500);
    await screenshot('05-encounter-finalized.png');
    results.steps.push({ step:'encounter', body: (await bodyText()).slice(0,800) });

    // prescription
    await clickNav('Prescriptions'); await sleep(1200);
    await evaluate(`(() => { const sel=[...document.querySelectorAll('select')].find(s=>[...s.options].some(o=>o.text.includes('Ali Rx Patient'))); if(!sel) return 'no'; const opt=[...sel.options].find(o=>o.text.includes('Ali Rx Patient')); Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set.call(sel,opt.value); sel.dispatchEvent(new Event('change',{bubbles:true})); return 'ok'; })()`);
    await sleep(1200);
    // select encounter
    await evaluate(`(() => { const labels=[...document.querySelectorAll('label')]; const l=labels.find(x=>(x.innerText||'').toLowerCase().includes('encounter')); if(!l) return 'no'; let el=l.querySelector('select')||l.parentElement.querySelector('select'); if(!el) return 'no'; const opt=[...el.options].find(o=>o.value && !o.text.toLowerCase().includes('select')); if(!opt) return 'no opt'; Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set.call(el,opt.value); el.dispatchEvent(new Event('change',{bubbles:true})); return 'ok'; })()`);
    await sleep(800);
    await setByLabel('Diagnosis','Upper respiratory infection');
    await setByLabel('Advice','Rest, fluids');
    await setByLabel('Follow-up','Review in 5 days');
    // pick medicine
    await evaluate(`(() => { const sel=[...document.querySelectorAll('select')].find(s=>[...s.options].some(o=>o.text.toLowerCase().includes('amoxicillin'))); if(!sel) return 'no'; const opt=[...sel.options].find(o=>o.text.toLowerCase().includes('amoxicillin')); Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set.call(sel,opt.value); sel.dispatchEvent(new Event('change',{bubbles:true})); return 'ok'; })()`);
    await sleep(500);
    await setByLabel('Dose','1');
    await setByLabel('Frequency','TDS');
    await setByLabel('Duration','5 days');
    await setByLabel('Instructions','Complete course');
    await clickText('Save draft');
    await sleep(1500);
    await screenshot('06-prescription-draft-warning.png');
    results.steps.push({ step:'prescription_draft', body: (await bodyText()).slice(0,2000) });

    await clickText('Finalize prescription');
    await sleep(800);
    await evaluate(`(() => { const btn=[...document.querySelectorAll('button')].find(b=>(b.innerText||'').toLowerCase().includes('confirm finalize') || ((b.innerText||'').toLowerCase().includes('finalize') && !b.innerText.toLowerCase().includes('encounter'))); if(btn){btn.click(); return btn.innerText;} return 'no'; })()`);
    await sleep(1500);
    await screenshot('07-prescription-finalized.png');
    results.steps.push({ step:'prescription_finalized', body: (await bodyText()).slice(0,2000) });

    await clickText('Print');
    await sleep(1200);
    await screenshot('08-prescription-print.png');
    results.steps.push({ step:'print', body: (await bodyText()).slice(0,2000) });

    await evaluate(`(() => { const btn=[...document.querySelectorAll('button')].find(b=>(b.innerText||'').trim().toLowerCase()==='close' || (b.innerText||'').toLowerCase().includes('close')); if(btn){btn.click(); return 'ok';} return 'no'; })()`);
    await sleep(400);
    await clickText('Amend');
    await sleep(500);
    await evaluate(`(() => { const labels=[...document.querySelectorAll('label')]; const l=labels.find(x=>(x.innerText||'').toLowerCase().includes('amendment reason')); if(!l) return 'no'; let el=l.querySelector('input,textarea')||l.parentElement.querySelector('input,textarea'); if(!el) return 'no'; const proto=el.tagName==='TEXTAREA'?HTMLTextAreaElement.prototype:HTMLInputElement.prototype; Object.getOwnPropertyDescriptor(proto,'value').set.call(el,'Dose adjusted after review - changed to 7 days'); el.dispatchEvent(new Event('input',{bubbles:true})); el.dispatchEvent(new Event('change',{bubbles:true})); return 'ok'; })()`);
    await clickText('Save amendment');
    await sleep(1500);
    await screenshot('09-prescription-amended.png');
    results.steps.push({ step:'amended', body: (await bodyText()).slice(0,2000) });

    // Urdu
    await evaluate(`(() => { const btn=[...document.querySelectorAll('button')].find(b=>/urdu|اردو/i.test((b.innerText||''))); if(btn){btn.click(); return 'clicked';} return 'no'; })()`);
    await sleep(1000);
    await screenshot('10-prescriptions-urdu.png');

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
