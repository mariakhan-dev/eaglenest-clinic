// Phase 5 runtime evidence v2: deterministic command flow through real Tauri window + UI screenshots.
const fs = require('fs');
const path = require('path');
const http = require('http');
const port = Number(process.argv[2] || 9233);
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
  let id = 0; const pending = new Map(); const events = [];
  ws.onmessage = (event) => { const msg = JSON.parse(event.data); if (msg.id && pending.has(msg.id)) { pending.get(msg.id)(msg); pending.delete(msg.id); } else if (msg.method) events.push(msg); };
  const send = (method, params={}) => { const messageId = ++id; ws.send(JSON.stringify({id: messageId, method, params})); return new Promise((resolve)=>pending.set(messageId, resolve)); };
  async function evaluate(expression, awaitPromise=false) { const response = await send('Runtime.evaluate', { expression, awaitPromise, returnByValue: true }); if (response.result && response.result.exceptionDetails) throw new Error(JSON.stringify(response.result.exceptionDetails)); return response.result && response.result.result ? response.result.result.value : undefined; }
  async function bodyText() { return (await evaluate('document.body ? document.body.innerText : ""')) || ''; }
  async function waitForText(text, timeout=30000) { const until = Date.now()+timeout; while (Date.now()<until) { if ((await bodyText()).includes(text)) return true; await sleep(400); } return false; }
  async function screenshot(name) { const size = await evaluate('({width: document.documentElement.scrollWidth, height: Math.max(document.documentElement.scrollHeight, 900)})'); await send('Emulation.setDeviceMetricsOverride', { width: Math.max(1280, size.width), height: Math.max(900, size.height), deviceScaleFactor: 1, mobile: false }); await sleep(300); const shot = await send('Page.captureScreenshot', { format: 'png', fromSurface: true, captureBeyondViewport: true }); if (shot.result && shot.result.data) fs.writeFileSync(path.join(outDir, name), Buffer.from(shot.result.data, 'base64')); await send('Emulation.clearDeviceMetricsOverride'); }
  async function clickExact(text) { return evaluate(`(() => { const el = Array.from(document.querySelectorAll('button, .nav__item')).find(e => e.textContent.trim() === ${JSON.stringify(text)}); if (!el) return false; el.click(); return true; })()`); }

  await new Promise((resolve) => (ws.onopen = resolve));
  await send('Page.enable'); await send('Runtime.enable'); await send('Log.enable');
  await evaluate('window.confirm = () => true; window.alert = () => true; true;');

  if (!await waitForText('Set up this clinic', 40000)) { fs.writeFileSync(path.join(outDir,'fail-ui.txt'), await bodyText(), 'utf8'); console.error('SETUP_NOT_FOUND'); process.exit(4); }
  await screenshot('01-setup.png');
  await evaluate(`(() => { const set=(id,value)=>{const el=document.getElementById(id); const proto=el instanceof HTMLTextAreaElement?HTMLTextAreaElement.prototype:HTMLInputElement.prototype; const setter=Object.getOwnPropertyDescriptor(proto,'value').set; setter.call(el,value); el.dispatchEvent(new Event('input',{bubbles:true})); el.dispatchEvent(new Event('change',{bubbles:true}));}; set('setup-clinic-name','EagleNest Clinic'); set('setup-clinic-phone','+92 300 1234567'); set('setup-clinic-address','12 Mall Road, Lahore'); set('setup-clinic-registration','PMDC-12345'); set('setup-owner-name','Dr Ayesha Khan'); set('setup-username','owner'); set('setup-password','Clinic2026!'); set('setup-password-confirm','Clinic2026!'); document.querySelector('form.auth-card button[type="submit"]').click(); return true; })()`);
  if (!await waitForText('Clinic overview', 40000)) { console.error('DASHBOARD_NOT_REACHED'); process.exit(6); }
  await sleep(800); await screenshot('02-dashboard.png');

  // Deterministic flow via real Tauri invoke bridge.
  const flow = await evaluate(`(async () => {
    const inv = window.__TAURI__?.core?.invoke || window.__TAURI_INTERNALS__?.invoke;
    if (!inv) throw new Error('no invoke');
    const patient = await inv('create_patient', { request: { fullName:'Ayesha Bibi', phone:'+92 300 1111111', gender:'female', dateOfBirth:'1990-04-12', guardianName:'', address:'Lahore', notes:'Phase 5 runtime' } });
    const staff = await inv('list_appointment_staff');
    const doctorId = staff[0].id;
    const appt = await inv('create_appointment', { request: { patientId: patient.id, doctorId, serviceDate:'2026-12-06', startTime:'09:30', durationMinutes:15, appointmentType:'Consultation', reason:'Fever' } });
    const checkedIn = await inv('check_in_appointment', { appointmentId: appt.id });
    const draft = await inv('save_encounter_draft', { request: { encounterId:null, patientId: patient.id, appointmentId: appt.id, doctorId, expectedRevision:null, chiefComplaint:'Fever and cough', history:'2 days', examination:'Throat redness', assessment:'Viral', diagnosis:'Viral URI', plan:'Rest', advice:'Fluids', notes:'No red flags', vitals:{temperature:'38', pulse:'92', bp:'120/80', spo2:'98', weight:'70', height:'170', bmi:''}, followUpDate:'2026-12-20', followUpReason:'Review if not better' } });
    const autosaved = await inv('save_encounter_draft', { request: { encounterId:draft.id, patientId: patient.id, appointmentId: appt.id, doctorId, expectedRevision:draft.revision, chiefComplaint:'Fever and cough', history:'2 days', examination:'Throat redness', assessment:'Viral', diagnosis:'Viral upper respiratory infection', plan:'Rest', advice:'Fluids', notes:'No red flags', vitals:{temperature:'38.2', pulse:'94', bp:'120/80', spo2:'98', weight:'70', height:'170', bmi:''}, followUpDate:'2026-12-20', followUpReason:'Review if not better' } });
    const finalized = await inv('finalize_encounter', { request: { encounterId: autosaved.id, expectedRevision: autosaved.revision, completeAppointment: true } });
    const amended = await inv('amend_encounter', { request: { encounterId: finalized.id, reason:'Corrected diagnosis wording', chiefComplaint: finalized.chiefComplaint, history: finalized.history, examination: finalized.examination, assessment: finalized.assessment, diagnosis:'Acute viral URI', plan: finalized.plan, advice: finalized.advice, notes: finalized.notes, vitals: finalized.vitals, followUpDate: finalized.followUpDate, followUpReason: finalized.followUpReason } });
    const snapshots = await inv('list_encounter_snapshots', { encounterId: amended.id });
    const encounters = await inv('list_encounters', { patientId: patient.id });
    const followups = await inv('list_follow_ups', { status: null });
    const reminders = await inv('list_reminders', { status: null });
    const queue = await inv('get_queue', { date: '2026-12-06' });
    const audit = await inv('list_audit', { actionPrefix: null, outcome: null, limit: 200 });
    return { patient, appointment: appt, checkedIn, draft, autosaved, finalized, amended, snapshots, encounters, followups, reminders, queue, audit: audit.map(a => ({action:a.action, summary:a.summary, outcome:a.outcome, targetType:a.targetType})) };
  })()`, true);

  // Show UI screens for screenshots (real data rendered).
  await clickExact('Encounters'); await waitForText('Draft, finalize, and amend clinical encounters', 20000); await sleep(1000);
  // select patient and open encounter
  await evaluate(`(() => { const sel = Array.from(document.querySelectorAll('select')).find(s => (s.closest('label')?.textContent||'').includes('Patient')); if(sel){ const opt=Array.from(sel.options).find(o=>(o.textContent||'').includes('Ayesha Bibi')); if(opt){ const setter=Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set; setter.call(sel,opt.value); sel.dispatchEvent(new Event('change',{bubbles:true})); return true; } } return false; })()`);
  await sleep(1000);
  await evaluate(`(() => { const btn = Array.from(document.querySelectorAll('.list__button')).find(b => (b.textContent||'').includes('Ayesha Bibi')); if(btn) btn.click(); return !!btn; })()`);
  await sleep(1200);
  await screenshot('03-encounter-reopened-amended.png');

  await clickExact('Queue'); await waitForText("Manage today's walk-ins", 20000); await sleep(1000);
  await screenshot('04-queue-after-finalize.png');

  await clickExact('Follow-ups'); await waitForText('Track due visits', 20000); await sleep(1000);
  await screenshot('05-followups-created.png');

  // reload to prove historical snapshot reopens
  await send('Page.reload', { ignoreCache: true });
  await sleep(3000);
  await waitForText('Clinic overview', 40000).catch(()=>{});
  await clickExact('Encounters'); await waitForText('Draft, finalize, and amend clinical encounters', 20000); await sleep(1000);
  await evaluate(`(() => { const sel = Array.from(document.querySelectorAll('select')).find(s => (s.closest('label')?.textContent||'').includes('Patient')); if(sel){ const opt=Array.from(sel.options).find(o=>(o.textContent||'').includes('Ayesha Bibi')); if(opt){ const setter=Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set; setter.call(sel,opt.value); sel.dispatchEvent(new Event('change',{bubbles:true})); return true; } } return false; })()`);
  await sleep(1000);
  await evaluate(`(() => { const btn = Array.from(document.querySelectorAll('.list__button')).find(b => (b.textContent||'').includes('Ayesha Bibi')); if(btn) btn.click(); return !!btn; })()`);
  await sleep(1200);
  await screenshot('06-encounter-reopened-after-reload.png');

  fs.writeFileSync(path.join(outDir, 'runtime-results.json'), JSON.stringify({ flow, eventCount: events.length }, null, 2));
  fs.writeFileSync(path.join(outDir, 'cdp-events.json'), JSON.stringify(events.slice(-50), null, 2));
  console.log('ok');
  ws.close();
})().catch((e)=>{ console.error(e); process.exit(1); });
