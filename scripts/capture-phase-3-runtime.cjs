// Phase 3 native runtime evidence: setup through UI, then Patients/Appointments/Queue flows.
const fs = require('fs');
const path = require('path');
const http = require('http');

const port = Number(process.argv[2] || 9231);
const outDir = process.argv[3];
if (!outDir) { console.error('usage: node capture-phase-3-runtime.cjs <port> <outDir>'); process.exit(2); }
fs.mkdirSync(outDir, { recursive: true });
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
function getJson(url) {
  return new Promise((resolve, reject) => {
    http.get(url, (res) => { let data=''; res.on('data', c => data+=c); res.on('end', () => { try { resolve(JSON.parse(data)); } catch (e) { reject(e); } }); }).on('error', reject);
  });
}
(async () => {
  const deadline = Date.now() + 40000;
  let pages;
  while (Date.now() < deadline) { try { pages = await getJson(`http://127.0.0.1:${port}/json/list`); if (pages && pages.length) break; } catch {} await sleep(500); }
  if (!pages || !pages.length) { console.error('NO_DEBUG_TARGET'); process.exit(3); }
  const page = pages.find((item) => item.type === 'page') || pages[0];
  const ws = new WebSocket(page.webSocketDebuggerUrl);
  let id = 0; const pending = new Map(); const events = [];
  ws.onmessage = (event) => { const msg = JSON.parse(event.data); if (msg.id && pending.has(msg.id)) { pending.get(msg.id)(msg); pending.delete(msg.id); } else if (msg.method) events.push(msg); };
  const send = (method, params={}) => { const messageId = ++id; ws.send(JSON.stringify({id: messageId, method, params})); return new Promise((resolve)=>pending.set(messageId, resolve)); };
  async function evaluate(expression, awaitPromise=false) {
    const response = await send('Runtime.evaluate', { expression, awaitPromise, returnByValue: true });
    if (response.result && response.result.exceptionDetails) throw new Error(JSON.stringify(response.result.exceptionDetails));
    return response.result && response.result.result ? response.result.result.value : undefined;
  }
  async function bodyText() { return (await evaluate('document.body ? document.body.innerText : ""')) || ''; }
  async function waitForText(text, timeout=30000) { const until = Date.now()+timeout; while (Date.now()<until) { if ((await bodyText()).includes(text)) return true; await sleep(400); } return false; }
  async function screenshot(name) {
    const size = await evaluate('({width: document.documentElement.scrollWidth, height: document.documentElement.scrollHeight})');
    await send('Emulation.setDeviceMetricsOverride', { width: Math.max(1200, size.width), height: Math.max(800, size.height), deviceScaleFactor: 1, mobile: false });
    await sleep(300);
    const shot = await send('Page.captureScreenshot', { format: 'png', fromSurface: true, captureBeyondViewport: true });
    if (shot.result && shot.result.data) fs.writeFileSync(path.join(outDir, name), Buffer.from(shot.result.data, 'base64'));
    await send('Emulation.clearDeviceMetricsOverride');
  }
  async function clickText(text) {
    return evaluate(`(() => { const el = Array.from(document.querySelectorAll('button, [role="button"], a')).find(e => e.textContent.trim() === ${JSON.stringify(text)} || e.textContent.trim().includes(${JSON.stringify(text)})); if (!el) return false; el.click(); return true; })()`);
  }
  async function clickExact(text) {
    return evaluate(`(() => { const el = Array.from(document.querySelectorAll('button')).find(e => e.textContent.trim() === ${JSON.stringify(text)}); if (!el) return false; el.click(); return true; })()`);
  }
  async function setField(id, value) {
    return evaluate(`(() => {
      const el = document.getElementById(${JSON.stringify(id)});
      if (!el) throw new Error('missing ' + ${JSON.stringify(id)});
      const proto = el instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype : (el instanceof HTMLSelectElement ? HTMLSelectElement.prototype : HTMLInputElement.prototype);
      const setter = Object.getOwnPropertyDescriptor(proto, 'value').set;
      setter.call(el, ${JSON.stringify(value)});
      el.dispatchEvent(new Event('input', {bubbles:true}));
      el.dispatchEvent(new Event('change', {bubbles:true}));
      return true;
    })()`);
  }

  await new Promise((resolve) => (ws.onopen = resolve));
  await send('Page.enable'); await send('Runtime.enable'); await send('Log.enable');

  if (!await waitForText('Set up this clinic')) { console.error('SETUP_NOT_FOUND'); process.exit(4); }
  await screenshot('setup.png');
  fs.writeFileSync(path.join(outDir,'setup-ui.txt'), await bodyText(), 'utf8');

  await evaluate(`(() => {
    const set = (id, value) => { const el=document.getElementById(id); const proto = el instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype; const setter = Object.getOwnPropertyDescriptor(proto,'value').set; setter.call(el,value); el.dispatchEvent(new Event('input',{bubbles:true})); el.dispatchEvent(new Event('change',{bubbles:true})); };
    set('setup-clinic-name','EagleNest Clinic'); set('setup-clinic-phone','+92 300 1234567'); set('setup-clinic-address','12 Mall Road, Lahore'); set('setup-clinic-registration','PMDC-12345');
    set('setup-owner-name','Dr Ayesha Khan'); set('setup-username','owner'); set('setup-password','Clinic2026!'); set('setup-password-confirm','Clinic2026!');
    document.querySelector('form.auth-card button[type="submit"]').click(); return true;
  })()`);
  if (!await waitForText('Clinic overview', 40000)) { console.error('DASHBOARD_NOT_REACHED'); fs.writeFileSync(path.join(outDir,'fail.txt'), await bodyText()); process.exit(6); }
  await sleep(800); await screenshot('dashboard.png');
  fs.writeFileSync(path.join(outDir,'dashboard-ui.txt'), await bodyText(), 'utf8');

  // Patients
  await clickExact('Patients');
  if (!await waitForText('Register patients, search the registry', 20000)) { console.error('PATIENTS_NOT_REACHED'); }
  await sleep(500);
  await clickExact('Register patient');
  await sleep(300);
  await setField('patient-name', 'Ayesha Bibi');
  await setField('patient-phone', '+92 300 1111111');
  await setField('patient-gender', 'female');
  await setField('patient-dob', '1990-04-12');
  await setField('patient-address', '12 Mall Road, Lahore');
  await setField('patient-notes', 'First visit');
  await evaluate(`(() => { const btn = Array.from(document.querySelectorAll('button')).find(b => b.textContent.trim()==='Save'); btn.click(); return !!btn; })()`);
  await waitForText('P-1001', 20000);
  await sleep(800);
  // open detail
  await evaluate(`(() => { const row = Array.from(document.querySelectorAll('tbody tr')).find(r => r.textContent.includes('Ayesha Bibi')); if(row) row.click(); return !!row; })()`);
  await sleep(800);
  await setField('undefined', 'ignored').catch(()=>{});
  // add alert via UI
  await evaluate(`(() => { const input = Array.from(document.querySelectorAll('input')).find(i => i.closest('label')?.textContent.includes('Alert details')); if(!input) return false; const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set; setter.call(input,'Penicillin'); input.dispatchEvent(new Event('input',{bubbles:true})); return true; })()`);
  await clickExact('Add alert');
  await sleep(800);
  await screenshot('patients.png');
  fs.writeFileSync(path.join(outDir,'patients-ui.txt'), await bodyText(), 'utf8');

  // Appointments
  await clickExact('Appointments');
  if (!await waitForText('Book visits and manage the day list', 20000)) console.error('APPOINTMENTS_NOT_REACHED');
  await sleep(800);
  // select patient and doctor
  await evaluate(`(() => {
    const setSel = (id, needle) => { const el=document.getElementById(id); if(!el) return false; const opt=Array.from(el.options).find(o=>o.textContent.includes(needle)); if(!opt) return false; const setter=Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set; setter.call(el,opt.value); el.dispatchEvent(new Event('change',{bubbles:true})); return true; };
    return {p:setSel('appt-patient','Ayesha Bibi'), d:setSel('appt-doctor','Dr Ayesha Khan')};
  })()`);
  await setField('appt-time','09:30');
  await setField('appt-reason','Fever and cough');
  await clickExact('Book appointment');
  await waitForText('09:30', 20000);
  await sleep(800);
  await screenshot('appointments.png');
  fs.writeFileSync(path.join(outDir,'appointments-ui.txt'), await bodyText(), 'utf8');

  // check in
  await evaluate(`(() => { const btn = Array.from(document.querySelectorAll('button')).find(b => b.textContent.trim()==='Check in'); if(btn) btn.click(); return !!btn; })()`);
  await sleep(1200);

  // Queue
  await clickExact('Queue');
  if (!await waitForText("Manage today's walk-ins", 20000)) console.error('QUEUE_NOT_REACHED');
  await sleep(1000);
  await screenshot('queue.png');
  fs.writeFileSync(path.join(outDir,'queue-ui.txt'), await bodyText(), 'utf8');

  // add walk-in
  await evaluate(`(() => {
    const setSel = (id, needle) => { const el=document.getElementById(id); if(!el) return false; const opt=Array.from(el.options).find(o=>o.textContent.includes(needle)); if(!opt) return false; const setter=Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set; setter.call(el,opt.value); el.dispatchEvent(new Event('change',{bubbles:true})); return true; };
    return {p:setSel('walkin-patient','Ayesha Bibi'), d:setSel('walkin-doctor','Dr Ayesha Khan')};
  })()`);
  // need another patient for walk-in? same patient has active appointment today; create another via invoke then reload
  const probe = await evaluate(`(async () => {
    const invoke = window.__TAURI_INTERNALS__ && window.__TAURI_INTERNALS__.invoke;
    const call = async (name, args) => { try { return {ok:true, value: await invoke(name,args)}; } catch(error){ return {ok:false, error}; } };
    const results = {};
    results.patient2 = await call('create_patient', { request: { fullName:'Bilal Ahmed', phone:'+92 300 2222222', gender:'male', dateOfBirth:'1985-01-10', guardianName:'', address:'Lahore', notes:'' } });
    results.patients = await call('list_patients', { search: null, includeArchived: false });
    results.appointments = await call('list_appointments', { date: null });
    results.queue = await call('get_queue', { date: null });
    results.staff = await call('list_appointment_staff');
    results.audit = await call('list_audit', { search: 'patient', outcome: null, limit: 20 });
    return results;
  })()`, true);

  // reload queue page to pick up patient2
  await evaluate('location.reload()');
  await waitForText('Clinic overview', 20000).catch(()=>{});
  await sleep(1000);
  await clickExact('Queue');
  await waitForText("Manage today's walk-ins", 20000);
  await sleep(800);
  await evaluate(`(() => {
    const setSel = (id, needle) => { const el=document.getElementById(id); if(!el) return false; const opt=Array.from(el.options).find(o=>o.textContent.includes(needle)); if(!opt) return false; const setter=Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set; setter.call(el,opt.value); el.dispatchEvent(new Event('change',{bubbles:true})); return true; };
    return {p:setSel('walkin-patient','Bilal Ahmed'), d:setSel('walkin-doctor','Dr Ayesha Khan')};
  })()`);
  await clickExact('Add walk-in');
  await sleep(1200);
  await screenshot('queue-after-walkin.png');
  fs.writeFileSync(path.join(outDir,'queue-ui.txt'), await bodyText(), 'utf8');

  const probe2 = await evaluate(`(async () => {
    const invoke = window.__TAURI_INTERNALS__ && window.__TAURI_INTERNALS__.invoke;
    const call = async (name, args) => { try { return {ok:true, value: await invoke(name,args)}; } catch(error){ return {ok:false, error}; } };
    return { queue: await call('get_queue', { date: null }), appointments: await call('list_appointments', { date: null }), audit: await call('list_audit', { search: null, outcome: null, limit: 30 }) };
  })()`, true);

  fs.writeFileSync(path.join(outDir,'runtime-results.json'), JSON.stringify({ probe, probe2 }, null, 2));
  fs.writeFileSync(path.join(outDir,'final-ui.txt'), await bodyText(), 'utf8');
  const problems = events.filter((event) => event.method === 'Runtime.exceptionThrown' || event.method === 'Log.entryAdded');
  fs.writeFileSync(path.join(outDir,'cdp-events.json'), JSON.stringify(problems, null, 2));
  console.log('runtime_capture=ok mode=phase-3');
  ws.close();
})().catch((e)=>{ console.error(e); process.exit(1); });
