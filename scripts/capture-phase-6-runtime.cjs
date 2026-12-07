// Phase 6 runtime evidence: command flow + same-session screenshots (no reload).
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
  async function clickText(text) { return evaluate(`(() => { const els=[...document.querySelectorAll('button,a,input[type=submit]')]; const el=els.find(e => (e.innerText||e.value||'').trim().toLowerCase().includes(${JSON.stringify(text.toLowerCase())})); if(!el) return 'NOT_FOUND:'+${JSON.stringify(text)}; el.click(); return 'CLICKED:'+${JSON.stringify(text)}; })()`); }
  async function clickNav(label) { return evaluate(`(() => { const els=[...document.querySelectorAll('a,button,[role=link]')]; const el=els.find(e => (e.innerText||'').trim().toLowerCase().includes(${JSON.stringify(label.toLowerCase())})); if(!el) return 'NOT_FOUND'; el.click(); return 'CLICKED'; })()`); }
  async function bodyText() { return evaluate(`document.body.innerText.slice(0,6000)`); }
  async function invoke(cmd, args={}) { return evaluate(`(async()=>{ try { const inv = window.__TAURI__?.core?.invoke || window.__TAURI_INTERNALS__?.invoke; if(!inv) throw new Error('no invoke bridge'); const r = await inv(${JSON.stringify(cmd)}, ${JSON.stringify(args)}); return {ok:true, r}; } catch(e){ return {ok:false, e:String(e && (e.message||e.code||JSON.stringify(e)) || e), raw:e}; } })()`); }

  const results = { steps: [] };
  try {
    await send('Runtime.enable'); await send('Page.enable');
    await sleep(3000);
    await screenshot('01-bootstrap.png');

    const boot = await invoke('complete_setup', { request: { clinicName: 'EagleNest Clinic', clinicPhone: '+92 300 1234567', clinicAddress: 'Lahore', registrationText: 'REG-1', ownerName: 'Phase6 Owner', username: 'owner6', password: 'StrongPass!123', passwordConfirm: 'StrongPass!123' } });
    results.steps.push({ step: 'bootstrap', ...boot });
    const login = await invoke('login', { username: 'owner6', password: 'StrongPass!123' });
    results.steps.push({ step: 'login', ok: login.ok, user: login.r?.displayName, userId: login.r?.id, err: login.e });
    await sleep(1000);

    const med = await invoke('upsert_medicine', { request: { id: null, displayName:'Amoxicillin', genericName:'amoxicillin', form:'capsule', strength:'500mg', defaultRoute:'oral', defaultFrequency:'TDS', defaultDuration:'5 days', defaultInstructions:'Complete course', isActive:true } });
    results.steps.push({ step:'create_medicine', ok: med.ok, id: med.r?.id, name: med.r?.displayName, err: med.e });
    await invoke('set_setting', { key:'prescription.paperSize', value:'A5' });
    await invoke('set_setting', { key:'prescription.footer', value:'Bring this prescription on follow-up. Review warnings before dispensing.' });

    const patient = await invoke('create_patient', { request:{ fullName:'Ali Rx Patient', phone:'03001234567', dateOfBirth:'1990-01-01', gender:'male', notes:'', guardianName:'', guardianPhone:'', address:'', initialAlerts:[{kind:'allergy', text:'amoxicillin'}] } });
    results.steps.push({ step:'create_patient', ok: patient.ok, id: patient.r?.id, err: patient.e });
    const appt = await invoke('create_appointment', { request:{ patientId: patient.r?.id, doctorId: login.r?.id, serviceDate:'2030-01-20', startTime:'09:00', durationMinutes:15, appointmentType:'consultation', reason:'Fever' }, correlationId:'p6-appt' });
    results.steps.push({ step:'create_appointment', ok: appt.ok, id: appt.r?.id, err: appt.e });
    const encStart = await invoke('start_encounter', { request:{ patientId: patient.r?.id, appointmentId: appt.r?.id, doctorId: login.r?.id, chiefComplaint:'Fever and cough' }, correlationId:'p6-enc-start' });
    const encDraft = await invoke('save_encounter_draft', { request:{ encounterId: encStart.r?.id, expectedRevision: encStart.r?.revision, doctorId: login.r?.id, chiefComplaint:'Fever and cough', historyNotes:'2 days fever', examinationNotes:'Throat inflamed', diagnosis:'Upper respiratory infection', planNotes:'Rest and antibiotics', followUpNotes:'Review in 5 days', vitals:[{kind:'temperature_c', value:'38.2'}] }, correlationId:'p6-enc-draft' });
    const encFinal = await invoke('finalize_encounter', { request:{ encounterId: encStart.r?.id, expectedRevision: encDraft.r?.revision } });
    results.steps.push({ step:'encounter_finalized', ok: encFinal.ok, id: encFinal.r?.id, status: encFinal.r?.status, err: encFinal.e });

    const rxDraft = await invoke('save_prescription_draft', { request:{ prescriptionId:null, encounterId: encFinal.r?.id, expectedRevision:null, diagnosisText:'Upper respiratory infection', advice:'Rest, fluids', followUpText:'Review in 5 days', notes:'', items:[{ medicineId: med.r?.id, medicineName:'Amoxicillin', genericName:'amoxicillin', strength:'500mg', form:'capsule', dose:'1', route:'oral', frequency:'TDS', duration:'5 days', quantity:'15', timing:'after food', instructions:'Complete course' }] } });
    results.steps.push({ step:'prescription_draft', ok: rxDraft.ok, id: rxDraft.r?.id, status: rxDraft.r?.status, revision: rxDraft.r?.revision, warnings: rxDraft.r?.warnings, items: rxDraft.r?.items?.length, err: rxDraft.e });
    const rxFinal = await invoke('finalize_prescription', { request:{ prescriptionId: rxDraft.r?.id, expectedRevision: rxDraft.r?.revision } });
    results.steps.push({ step:'prescription_finalized', ok: rxFinal.ok, id: rxFinal.r?.id, status: rxFinal.r?.status, prescriptionNo: rxFinal.r?.prescriptionNo, snapshotId: rxFinal.r?.currentSnapshotId, err: rxFinal.e });
    const rxPrint = await invoke('get_prescription_print', { prescriptionId: rxFinal.r?.id });
    results.steps.push({ step:'prescription_print', ok: rxPrint.ok, paperSize: rxPrint.r?.paperSize, footer: rxPrint.r?.footer, rxNo: rxPrint.r?.prescription?.prescriptionNo, status: rxPrint.r?.prescription?.status, hasItems: rxPrint.r?.prescription?.items?.length, err: rxPrint.e });
    const rxAmend = await invoke('amend_prescription', { request:{ prescriptionId: rxFinal.r?.id, reason:'Dose adjusted after review - changed to 7 days', diagnosisText:'Upper respiratory infection', advice:'Rest, fluids', followUpText:'Review in 7 days', notes:'Amended', items:[{ medicineId: med.r?.id, medicineName:'Amoxicillin', genericName:'amoxicillin', strength:'500mg', form:'capsule', dose:'1', route:'oral', frequency:'TDS', duration:'7 days', quantity:'21', timing:'after food', instructions:'Complete full course' }] } });
    results.steps.push({ step:'prescription_amended', ok: rxAmend.ok, id: rxAmend.r?.id, status: rxAmend.r?.status, snapshotId: rxAmend.r?.currentSnapshotId, err: rxAmend.e });
    const snapshots = await invoke('list_prescription_snapshots', { prescriptionId: rxFinal.r?.id });
    const kinds = Array.isArray(snapshots.r) ? snapshots.r.map(s=>({kind:s.kind, version:s.version, reason:s.reason, snapshotId:s.id})) : snapshots.r;
    results.steps.push({ step:'snapshots', ok: snapshots.ok, count: Array.isArray(snapshots.r)?snapshots.r.length:null, kinds, err: snapshots.e });

    // Reload UI and login to show real screens
    await evaluate(`location.reload()`); await sleep(3000);
    await evaluate(`(() => {
      const set=(id,v)=>{ const el=document.getElementById(id); if(!el) return 'no-'+id; const proto=el.tagName==='TEXTAREA'?HTMLTextAreaElement.prototype:HTMLInputElement.prototype; const setter=Object.getOwnPropertyDescriptor(proto,'value').set; setter.call(el,v); el.dispatchEvent(new Event('input',{bubbles:true})); el.dispatchEvent(new Event('change',{bubbles:true})); return 'ok'; };
      set('login-username','owner6'); set('login-password','StrongPass!123');
      const btn=[...document.querySelectorAll('button')].find(b=>(b.innerText||'').toLowerCase().includes('sign in'));
      if(btn) btn.click(); return 'ok';
    })()`);
    await sleep(3000);
    await screenshot('02-dashboard.png');
    results.steps.push({ step:'ui_after_login', body: (await bodyText()).slice(0,500) });

    await clickNav('Settings'); await sleep(1500);
    await screenshot('03-settings-medicine-catalog.png');
    results.steps.push({ step:'ui_settings', body: (await bodyText()).slice(0,2000) });

    await clickNav('Patients'); await sleep(1000);
    await evaluate(`(() => { const el=[...document.querySelectorAll('button,div,td,a,tr')].find(e=> (e.innerText||'').includes('Ali Rx Patient')); if(el){el.click(); return 'ok';} return 'no'; })()`);
    await sleep(1200);
    await screenshot('04-patient-allergy-alert.png');
    results.steps.push({ step:'ui_patient', body: (await bodyText()).slice(0,1000) });

    await clickNav('Prescriptions'); await sleep(1500);
    await evaluate(`(() => { const sels=[...document.querySelectorAll('select')]; const sel=sels.find(s=>[...s.options].some(o=>o.text.includes('Ali Rx Patient'))); if(!sel) return 'no'; const opt=[...sel.options].find(o=>o.text.includes('Ali Rx Patient')); const set=Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set; set.call(sel,opt.value); sel.dispatchEvent(new Event('change',{bubbles:true})); return 'ok'; })()`);
    await sleep(1500);
    await evaluate(`(() => { const el=[...document.querySelectorAll('button')].find(e=> { const t=(e.innerText||''); return t.includes('RX-') || t.toLowerCase().includes('amended'); }); if(el){el.click(); return el.innerText.slice(0,80);} return 'no'; })()`);
    await sleep(1200);
    await screenshot('05-prescription-amended-ui.png');
    results.steps.push({ step:'ui_prescription', body: (await bodyText()).slice(0,2500) });

    await clickText('Print');
    await sleep(1500);
    await screenshot('06-prescription-print-preview.png');
    results.steps.push({ step:'ui_print', body: (await bodyText()).slice(0,2500) });

    await evaluate(`(() => { const btn=[...document.querySelectorAll('button')].find(b=>(b.innerText||'').toLowerCase().includes('close')); if(btn) btn.click(); return 'ok'; })()`);
    await sleep(500);
    await evaluate(`(() => { const btn=[...document.querySelectorAll('button')].find(b=>/urdu|اردو/i.test((b.innerText||''))); if(btn){btn.click(); return 'clicked';} return 'no'; })()`);
    await sleep(1200);
    await screenshot('07-prescriptions-urdu.png');
    results.steps.push({ step:'ui_urdu', body: (await bodyText()).slice(0,1000) });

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
