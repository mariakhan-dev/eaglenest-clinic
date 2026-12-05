// Phase 4 native runtime evidence: setup through UI, then patient edit/reschedule + follow-ups/schedule/reminders/calendar.
const fs = require('fs');
const path = require('path');
const http = require('http');

const port = Number(process.argv[2] || 9231);
const outDir = process.argv[3];
if (!outDir) { console.error('usage: node capture-phase-4-runtime.cjs <port> <outDir>'); process.exit(2); }
fs.mkdirSync(outDir, { recursive: true });
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
function getJson(url) {
  return new Promise((resolve, reject) => {
    http.get(url, (res) => { let data=''; res.on('data', c => data+=c); res.on('end', () => { try { resolve(JSON.parse(data)); } catch (e) { reject(e); } }); }).on('error', reject);
  });
}
(async () => {
  const deadline = Date.now() + 60000;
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
    await send('Emulation.setDeviceMetricsOverride', { width: Math.max(1280, size.width), height: Math.max(820, size.height), deviceScaleFactor: 1, mobile: false });
    await sleep(300);
    const shot = await send('Page.captureScreenshot', { format: 'png', fromSurface: true, captureBeyondViewport: true });
    if (shot.result && shot.result.data) fs.writeFileSync(path.join(outDir, name), Buffer.from(shot.result.data, 'base64'));
    await send('Emulation.clearDeviceMetricsOverride');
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

  if (!await waitForText('Set up this clinic', 40000)) { fs.writeFileSync(path.join(outDir,'fail-ui.txt'), await bodyText(), 'utf8'); await screenshot('fail.png').catch(()=>{}); console.error('SETUP_NOT_FOUND'); process.exit(4); }
  await screenshot('setup.png');

  await evaluate(`(() => {
    const set = (id, value) => { const el=document.getElementById(id); const proto = el instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype; const setter = Object.getOwnPropertyDescriptor(proto,'value').set; setter.call(el,value); el.dispatchEvent(new Event('input',{bubbles:true})); el.dispatchEvent(new Event('change',{bubbles:true})); };
    set('setup-clinic-name','EagleNest Clinic'); set('setup-clinic-phone','+92 300 1234567'); set('setup-clinic-address','12 Mall Road, Lahore'); set('setup-clinic-registration','PMDC-12345');
    set('setup-owner-name','Dr Ayesha Khan'); set('setup-username','owner'); set('setup-password','Clinic2026!'); set('setup-password-confirm','Clinic2026!');
    document.querySelector('form.auth-card button[type="submit"]').click(); return true;
  })()`);
  if (!await waitForText('Clinic overview', 40000)) { console.error('DASHBOARD_NOT_REACHED'); fs.writeFileSync(path.join(outDir,'fail.txt'), await bodyText()); process.exit(6); }
  await sleep(800); await screenshot('dashboard.png');

  // Patients - create then edit (required evidence)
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
  await evaluate(`(() => { const row = Array.from(document.querySelectorAll('tbody tr')).find(r => r.textContent.includes('Ayesha Bibi')); if(row) row.click(); return !!row; })()`);
  await sleep(800);
  await evaluate(`(() => { const input = Array.from(document.querySelectorAll('input')).find(i => i.closest('label')?.textContent.includes('Alert details')); if(!input) return false; const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set; setter.call(input,'Penicillin'); input.dispatchEvent(new Event('input',{bubbles:true})); return true; })()`);
  await clickExact('Add alert');
  await sleep(800);
  // edit patient
  await clickExact('Edit details');
  await sleep(400);
  await evaluate(`(() => { const labels = Array.from(document.querySelectorAll('label')); const name = labels.find(l => l.textContent.includes('Full name'))?.querySelector('input'); if(!name) return false; const s=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set; s.call(name,'Ayesha Khan Bibi'); name.dispatchEvent(new Event('input',{bubbles:true})); name.dispatchEvent(new Event('change',{bubbles:true})); const phone = labels.find(l => l.textContent.includes('Phone'))?.querySelector('input'); if(phone){ s.call(phone,'+92 300 9999999'); phone.dispatchEvent(new Event('input',{bubbles:true})); phone.dispatchEvent(new Event('change',{bubbles:true})); } return true; })()`);
  await evaluate(`(() => { const btn = Array.from(document.querySelectorAll('button')).find(b => b.textContent.trim()==='Save' && b.closest('form')?.textContent.includes('Edit details')); if(btn){btn.click(); return true;} const btn2 = Array.from(document.querySelectorAll('button')).find(b => b.textContent.trim()==='Save'); if(btn2) btn2.click(); return !!btn2; })()`);
  await waitForText('Ayesha Khan Bibi', 20000);
  await sleep(800);
  await screenshot('patients-edit.png');
  fs.writeFileSync(path.join(outDir,'patients-ui.txt'), await bodyText(), 'utf8');

  // Appointments - book then reschedule (required evidence)
  await clickExact('Appointments');
  if (!await waitForText('Book visits and manage the day list', 20000)) console.error('APPOINTMENTS_NOT_REACHED');
  await sleep(800);
  await evaluate(`(() => {
    const setSel = (id, needle) => { const el=document.getElementById(id); if(!el) return false; const opt=Array.from(el.options).find(o=>o.textContent.includes(needle)); if(!opt) return false; const setter=Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set; setter.call(el,opt.value); el.dispatchEvent(new Event('change',{bubbles:true})); return true; };
    return {p:setSel('appt-patient','Ayesha Khan Bibi'), d:setSel('appt-doctor','Dr Ayesha Khan')};
  })()`);
  await setField('appt-time','09:30');
  await setField('appt-reason','Fever and cough');
  await clickExact('Book appointment');
  await waitForText('09:30', 20000);
  await sleep(800);
  await screenshot('appointments-booked.png');
  // reschedule
  await clickExact('Reschedule');
  await sleep(400);
  await setField('resched-time', '10:15');
  await evaluate(`(() => { const btn = Array.from(document.querySelectorAll('form button')).find(b => b.textContent.trim()==='Reschedule'); if(btn) btn.click(); return !!btn; })()`);
  await waitForText('10:15', 20000);
  await sleep(800);
  await screenshot('appointments-rescheduled.png');
  fs.writeFileSync(path.join(outDir,'appointments-ui.txt'), await bodyText(), 'utf8');

  // Week view
  await evaluate(`(() => { const btn = Array.from(document.querySelectorAll('button')).find(b => b.textContent.trim()==='Week'); if(btn) btn.click(); return !!btn; })()`);
  await sleep(800);
  await screenshot('appointments-week.png');

  // check in and queue
  await evaluate(`(() => { const btn = Array.from(document.querySelectorAll('button')).find(b => b.textContent.trim()==='Day'); if(btn) btn.click(); return !!btn; })()`);
  await sleep(400);
  await evaluate(`(() => { const btn = Array.from(document.querySelectorAll('button')).find(b => b.textContent.trim()==='Check in'); if(btn) btn.click(); return !!btn; })()`);
  await sleep(1200);

  await clickExact('Queue');
  if (!await waitForText("Manage today's walk-ins", 20000)) console.error('QUEUE_NOT_REACHED');
  await sleep(1000);
  await screenshot('queue.png');

  // Follow-ups / closures / leave / reminders (Phase 4)
  await clickExact('Follow-ups');
  if (!await waitForText('Follow-ups & reminders', 20000)) console.error('FOLLOWUPS_NOT_REACHED');
  await sleep(800);
  // create closure
  await evaluate(`(() => {
    const labels = Array.from(document.querySelectorAll('label'));
    const date = labels.find(l => l.textContent.includes('Closure date'))?.querySelector('input');
    const reason = labels.find(l => l.textContent.includes('Reason') && l.closest('form')?.textContent.includes('Add closure'))?.querySelector('input');
    const s=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set;
    if(date){ s.call(date,'2026-12-25'); date.dispatchEvent(new Event('input',{bubbles:true})); date.dispatchEvent(new Event('change',{bubbles:true})); }
    if(reason){ s.call(reason,'Quaid Day'); reason.dispatchEvent(new Event('input',{bubbles:true})); reason.dispatchEvent(new Event('change',{bubbles:true})); }
    const btn = Array.from(document.querySelectorAll('button')).find(b=>b.textContent.trim()==='Add closure'); if(btn) btn.click();
    return !!date;
  })()`);
  await sleep(800);
  // add leave
  await evaluate(`(() => {
    const labels = Array.from(document.querySelectorAll('label'));
    const doc = labels.find(l => l.textContent.includes('Doctor / staff') && l.closest('form')?.textContent.includes('Add leave'))?.querySelector('select');
    if(doc){ const opt=Array.from(doc.options).find(o=>o.textContent.includes('Dr Ayesha Khan')); if(opt){ const s=Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set; s.call(doc,opt.value); doc.dispatchEvent(new Event('change',{bubbles:true})); } }
    const date = labels.find(l => l.textContent.includes('Leave date'))?.querySelector('input');
    const reason = labels.find(l => l.textContent.includes('Reason') && l.closest('form')?.textContent.includes('Add leave'))?.querySelector('input');
    const si=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set;
    if(date){ si.call(date,'2026-12-26'); date.dispatchEvent(new Event('input',{bubbles:true})); date.dispatchEvent(new Event('change',{bubbles:true})); }
    if(reason){ si.call(reason,'Conference'); reason.dispatchEvent(new Event('input',{bubbles:true})); reason.dispatchEvent(new Event('change',{bubbles:true})); }
    const btn = Array.from(document.querySelectorAll('button')).find(b=>b.textContent.trim()==='Add leave'); if(btn) btn.click();
    return !!date;
  })()`);
  await sleep(800);
  // create follow-up
  await evaluate(`(() => {
    const labels = Array.from(document.querySelectorAll('label'));
    const patient = labels.find(l => l.textContent.includes('Patient') && l.closest('form')?.textContent.includes('Create follow-up'))?.querySelector('select');
    if(patient){ const opt=Array.from(patient.options).find(o=>o.textContent.includes('Ayesha Khan Bibi')); if(opt){ const s=Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set; s.call(patient,opt.value); patient.dispatchEvent(new Event('change',{bubbles:true})); } }
    const due = labels.find(l => l.textContent.includes('Due date'))?.querySelector('input');
    const reason = labels.find(l => l.textContent.includes('Reason') && l.closest('form')?.textContent.includes('Create follow-up'))?.querySelector('input');
    const si=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set;
    if(due){ si.call(due,'2026-12-12'); due.dispatchEvent(new Event('input',{bubbles:true})); due.dispatchEvent(new Event('change',{bubbles:true})); }
    if(reason){ si.call(reason,'BP review'); reason.dispatchEvent(new Event('input',{bubbles:true})); reason.dispatchEvent(new Event('change',{bubbles:true})); }
    const btn = Array.from(document.querySelectorAll('button')).find(b=>b.textContent.trim()==='Create follow-up'); if(btn) btn.click();
    return !!due;
  })()`);
  await waitForText('BP review', 20000);
  await sleep(1000);
  await screenshot('followups.png');
  fs.writeFileSync(path.join(outDir,'followups-ui.txt'), await bodyText(), 'utf8');

  const probe = await evaluate(`(async () => {
    const invoke = window.__TAURI_INTERNALS__ && window.__TAURI_INTERNALS__.invoke;
    const call = async (name, args) => { try { return {ok:true, value: await invoke(name,args)}; } catch(error){ return {ok:false, error}; } };
    return {
      patients: await call('list_patients', { search: null, includeArchived: false }),
      appointments: await call('list_appointments', { date: null }),
      queue: await call('get_queue', { date: null }),
      followups: await call('list_follow_ups', { status: null }),
      reminders: await call('list_reminders', { status: null }),
      closures: await call('list_closures', { from: '2026-12-01', to: '2026-12-31' }),
      leave: await call('list_leave', { from: '2026-12-01', to: '2026-12-31' }),
      audit: await call('list_audit', { search: null, outcome: null, limit: 50 }),
    };
  })()`, true);

  fs.writeFileSync(path.join(outDir,'runtime-results.json'), JSON.stringify({ probe }, null, 2));
  fs.writeFileSync(path.join(outDir,'final-ui.txt'), await bodyText(), 'utf8');
  const problems = events.filter((event) => event.method === 'Runtime.exceptionThrown' || event.method === 'Log.entryAdded');
  fs.writeFileSync(path.join(outDir,'cdp-events.json'), JSON.stringify(problems, null, 2));
  console.log('runtime_capture=ok mode=phase-4');
  ws.close();
})().catch((e)=>{ console.error(e); process.exit(1); });
