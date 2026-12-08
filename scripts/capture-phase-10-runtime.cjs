// Phase 10 runtime evidence (manual WhatsApp only)
const fs = require('fs');
const path = require('path');
const http = require('http');
const port = Number(process.argv[2] || 9238);
const outDir = process.argv[3];
if (!outDir) { console.error('usage'); process.exit(2); }
fs.mkdirSync(outDir, { recursive: true });
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
function getJson(url) { return new Promise((resolve, reject) => { http.get(url, (res) => { let data=''; res.on('data', c => data+=c); res.on('end', () => { try { resolve(JSON.parse(data)); } catch (e) { reject(e); } }); }).on('error', reject); }); }
(async () => {
  const deadline = Date.now() + 60000; let pages;
  while (Date.now() < deadline) { try { pages = await getJson('http://127.0.0.1:' + port + '/json/list'); if (pages && pages.length) break; } catch {} await sleep(500); }
  if (!pages || !pages.length) { console.error('NO_DEBUG_TARGET'); process.exit(3); }
  const page = pages.find((item) => item.type === 'page') || pages[0];
  const ws = new WebSocket(page.webSocketDebuggerUrl);
  let id = 0; const pending = new Map();
  ws.onmessage = (event) => { const msg = JSON.parse(event.data); if (msg.id && pending.has(msg.id)) { const { resolve, reject } = pending.get(msg.id); pending.delete(msg.id); if (msg.error) reject(new Error(msg.error.message)); else resolve(msg.result); } };
  await new Promise((resolve, reject) => { ws.onopen = resolve; ws.onerror = reject; });
  function send(method, params = {}, sessionId) { const msg = { id: ++id, method, params }; if (sessionId) msg.sessionId = sessionId; ws.send(JSON.stringify(msg)); return new Promise((resolve, reject) => pending.set(id, { resolve, reject })); }
  async function evaluate(expression) { const r = await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true }); if (r.exceptionDetails) throw new Error(r.exceptionDetails.text + ' ' + JSON.stringify(r.exceptionDetails.exception || {})); return r.result.value; }
  async function screenshot(name) { const r = await send('Page.captureScreenshot', { format: 'png' }); fs.writeFileSync(path.join(outDir, name), Buffer.from(r.data, 'base64')); return name; }
  async function clickText(text) { const t = JSON.stringify(text.toLowerCase()); const tl = JSON.stringify(text); return evaluate("(() => { const els=[...document.querySelectorAll('button,a,input[type=submit],label,[role=tab]')]; const el=els.find(e => (e.innerText||e.value||'').trim().toLowerCase().includes(" + t + ")); if(!el) return 'NOT_FOUND:'+ " + tl + "; el.click(); return 'CLICKED:'+ " + tl + "; })()"); }
  async function clickNav(label) { const t = JSON.stringify(label.toLowerCase()); return evaluate("(() => { const els=[...document.querySelectorAll('button.nav__item--button,a,button')]; const el=els.find(e => (e.innerText||'').trim().toLowerCase().includes(" + t + ")); if(!el) return 'NOT_FOUND'; el.click(); return 'CLICKED'; })()"); }
  async function bodyText() { return evaluate("document.body.innerText.slice(0,12000)"); }
  async function setById(idv, value) { const i = JSON.stringify(idv); const v = JSON.stringify(value); return evaluate("(() => { const el=document.getElementById(" + i + "); if(!el) return 'NO:'+ " + i + "; const proto=el.tagName==='TEXTAREA'?HTMLTextAreaElement.prototype:HTMLInputElement.prototype; const set=Object.getOwnPropertyDescriptor(proto,'value').set; set.call(el, " + v + "); el.dispatchEvent(new Event('input',{bubbles:true})); el.dispatchEvent(new Event('change',{bubbles:true})); return 'OK'; })()"); }
  async function setByLabel(label, value) { const l = JSON.stringify(label.toLowerCase()); const ll = JSON.stringify(label); const v = JSON.stringify(value); return evaluate("(() => { const labels=[...document.querySelectorAll('label')]; const lab=labels.find(x => (x.innerText||'').trim().toLowerCase().includes(" + l + ")); if(!lab) return 'NO_LABEL:'+ " + ll + "; let el=lab.querySelector('input,textarea,select'); if(!el){ const id=lab.getAttribute('for'); if(id) el=document.getElementById(id); } if(!el){ el=lab.parentElement && lab.parentElement.querySelector('input,textarea,select'); } if(!el) return 'NO_INPUT:'+ " + ll + "; const proto=el.tagName==='TEXTAREA'?HTMLTextAreaElement.prototype:(el.tagName==='SELECT'?HTMLSelectElement.prototype:HTMLInputElement.prototype); const set=Object.getOwnPropertyDescriptor(proto,'value').set; set.call(el, " + v + "); el.dispatchEvent(new Event('input',{bubbles:true})); el.dispatchEvent(new Event('change',{bubbles:true})); return 'OK'; })()"); }
  async function selectOptionByLabel(label, optionText) { const l = JSON.stringify(label.toLowerCase()); const o = JSON.stringify(optionText.toLowerCase()); return evaluate("(() => { const labels=[...document.querySelectorAll('label')]; const lab=labels.find(x => (x.innerText||'').trim().toLowerCase().includes(" + l + ")); if(!lab) return 'NO_LABEL'; let el=lab.querySelector('select'); if(!el){ const id=lab.getAttribute('for'); if(id) el=document.getElementById(id); } if(!el) return 'NO_SELECT'; const opt=[...el.options].find(x => (x.textContent||'').toLowerCase().includes(" + o + ")); if(!opt) return 'NO_OPTION'; const set=Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set; set.call(el,opt.value); el.dispatchEvent(new Event('change',{bubbles:true})); return 'OK'; })()"); }
  async function tauriInvoke(cmd, args) { const c = JSON.stringify(cmd); const a = JSON.stringify(args || {}); return evaluate("(() => window.__TAURI_INTERNALS__.invoke(" + c + ", " + a + ").then(v => JSON.stringify({ok:true,value:v})).catch(e => JSON.stringify({ok:false,error:String(e && e.message || e)})))()"); }

  const results = { steps: [], assertions: {} };
  try {
    await send('Runtime.enable'); await send('Page.enable');
    await sleep(3000);
    await screenshot('01-setup.png');

    await setById('setup-clinic-name','EagleNest Clinic');
    await setById('setup-clinic-phone','+92 300 1234567');
    await setById('setup-clinic-address','Lahore');
    await setById('setup-clinic-registration','REG-1');
    await setById('setup-owner-name','Phase10 Owner');
    await setById('setup-username','owner10');
    await setById('setup-password','StrongPass!123');
    await setById('setup-password-confirm','StrongPass!123');
    await clickText('Create clinic');
    await sleep(2500);
    await screenshot('02-dashboard.png');

    // Create real data through the actual Tauri backend (same app runtime / isolated DB).
    const patient = await tauriInvoke('create_patient', { request: { fullName:'Reminder Patient', phone:'03001234567', gender:'male', dateOfBirth:'1990-01-01', guardianName:'', address:'', notes:'' } });
    results.steps.push({ step:'create_patient', result: patient });
    const patientObj = JSON.parse(patient);
    const patientId = patientObj && patientObj.value && patientObj.value.id;
    const followup = await tauriInvoke('create_follow_up', { request: { patientId, doctorId:null, dueDate:'2030-01-20', reason:'Checkup', priority:'normal', notes:'' } });
    results.steps.push({ step:'create_follow_up', result: followup });

    // Show reminders queue in UI
    await clickNav('Reminders / WhatsApp'); await sleep(1800);
    await screenshot('03-reminders-queue.png');
    results.steps.push({ step:'queue', body:(await bodyText()).slice(0,3000) });

    // Save template through UI
    await setByLabel('Template name','Follow up EN');
    await selectOptionByLabel('Purpose','follow_up');
    await selectOptionByLabel('Language','en');
    await setByLabel('Message body','Hello {{patientName}}, this is {{clinicName}}. Please visit on {{followUpDate}}. {{clinicPhone}}');
    results.steps.push({ step:'save_template', action: await clickText('Save template') }); await sleep(1500);
    await screenshot('04-template-saved.png');

    // Prepare via UI button in queue row
    results.steps.push({ step:'prepare', action: await clickText('Prepare message') }); await sleep(1800);
    await screenshot('05-prepared.png');
    const preview = await evaluate("(() => { const t=[...document.querySelectorAll('textarea')].find(x=>x.readOnly && (x.value||'').includes('Reminder Patient')); return t ? t.value : ''; })()");
    const link = await evaluate("(() => { const t=document.body.innerText||''; const i=t.indexOf('https://wa.me/'); if(i<0) return ''; return t.slice(i).split(/\\s/)[0]; })()");
    results.assertions.previewHasName = typeof preview === 'string' && preview.includes('Reminder Patient');
    results.assertions.previewHasClinic = typeof preview === 'string' && preview.includes('EagleNest Clinic');
    results.assertions.noUnresolvedPlaceholders = typeof preview === 'string' && preview.length>0 && !preview.includes('{{');
    results.assertions.waLink = link;
    results.assertions.waLinkIsWaMe = typeof link === 'string' && link.startsWith('https://wa.me/92');
    results.assertions.hasManualOpenButton = (await bodyText()).toLowerCase().includes('open whatsapp');
    results.assertions.manualOnlyNote = (await bodyText()).toLowerCase().includes('nothing is sent automatically');
    results.steps.push({ step:'prepared_state', body:(await bodyText()).slice(0,4000), preview, link });

    // Manual outcome recorded (do NOT auto-send / do NOT claim sent). We do not click Open WhatsApp.
    results.steps.push({ step:'mark_sent', action: await clickText('Mark manually sent') }); await sleep(1500);
    await screenshot('06-marked-sent.png');
    results.steps.push({ step:'marked_sent', body:(await bodyText()).slice(0,4000) });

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
