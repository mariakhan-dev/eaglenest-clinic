import { useEffect, useState } from 'react';
import { ErrorNotice } from '../../components/ErrorNotice';
import type { EncounterDto, MedicineDto, PatientDto, PrescriptionDto, PrescriptionItemInput, PrescriptionPrintDto, SavePrescriptionDraftRequest } from '../../lib/contracts';
import { AppCommandError } from '../../lib/errors';
import { invokeCommand } from '../../lib/invoke';
import { translate, type Locale } from '../../lib/i18n';
import { statusLabel } from '../../lib/labels';

interface Props { locale: Locale; }
const emptyItem = (): PrescriptionItemInput => ({ medicineId: null, medicineName: '', genericName: '', strength: '', form: '', dose: '', route: '', frequency: '', duration: '', quantity: '', timing: '', instructions: '' });

export function PrescriptionsPage({ locale }: Props) {
  const [patients, setPatients] = useState<PatientDto[]>([]);
  const [patientId, setPatientId] = useState('');
  const [encounters, setEncounters] = useState<EncounterDto[]>([]);
  const [encounterId, setEncounterId] = useState('');
  const [medicines, setMedicines] = useState<MedicineDto[]>([]);
  const [list, setList] = useState<PrescriptionDto[]>([]);
  const [selected, setSelected] = useState<PrescriptionDto | null>(null);
  const [items, setItems] = useState<PrescriptionItemInput[]>([emptyItem()]);
  const [diagnosisText, setDiagnosisText] = useState('');
  const [advice, setAdvice] = useState('');
  const [followUpText, setFollowUpText] = useState('');
  const [notes, setNotes] = useState('');
  const [busy, setBusy] = useState(false); const [error, setError] = useState<AppCommandError | null>(null); const [notice, setNotice] = useState<string|null>(null);
  const [amendReason, setAmendReason] = useState('');
  const [printData, setPrintData] = useState<PrescriptionPrintDto | null>(null);

  async function loadAll(pid: string, eid: string) {
    const [rxs, meds] = await Promise.all([
      invokeCommand<PrescriptionDto[]>('list_prescriptions', { patientId: pid || null, encounterId: eid || null }),
      invokeCommand<MedicineDto[]>('list_medicines', { search: null, includeInactive: false }),
    ]);
    setList(rxs); setMedicines(meds);
  }
  useEffect(() => { (async()=>{ try { const p = await invokeCommand<PatientDto[]>('list_patients', { search: null, includeArchived: false }); setPatients(p); if(p[0]) setPatientId(p[0].id); } catch(e){ setError(AppCommandError.from(e)); } })(); }, []);
  useEffect(() => { if(!patientId) return; (async()=>{ try { const enc = await invokeCommand<EncounterDto[]>('list_encounters', { patientId }); const finalized = enc.filter(e=>e.status==='finalized' || e.status==='amended'); setEncounters(finalized); setEncounterId(finalized[0]?.id ?? ''); await loadAll(patientId, finalized[0]?.id ?? ''); } catch(e){ setError(AppCommandError.from(e)); } })(); }, [patientId]);
  useEffect(() => { if(patientId) void loadAll(patientId, encounterId).catch(e=>setError(AppCommandError.from(e))); }, [encounterId]); // eslint-disable-line

  function openNew() { setSelected(null); setItems([emptyItem()]); setDiagnosisText(''); setAdvice(''); setFollowUpText(''); setNotes(''); setNotice(null); setPrintData(null); }
  function openRx(rx: PrescriptionDto) { setSelected(rx); setEncounterId(rx.encounterId); setDiagnosisText(rx.diagnosisText); setAdvice(rx.advice); setFollowUpText(rx.followUpText); setNotes(rx.notes); setItems(rx.items.length? rx.items.map(i=>({medicineId:i.medicineId, medicineName:i.medicineName, genericName:i.genericName, strength:i.strength, form:i.form, dose:i.dose, route:i.route, frequency:i.frequency, duration:i.duration, quantity:i.quantity, timing:i.timing, instructions:i.instructions})) : [emptyItem()]); setPrintData(null); setNotice(null); }

  function addItem() { setItems(v=>[...v, emptyItem()]); }
  function setItem(i:number, patch: Partial<PrescriptionItemInput>) { setItems(v=>v.map((it,idx)=>idx===i?{...it,...patch}:it)); }
  function removeItem(i:number) { setItems(v=>v.length===1?v:v.filter((_,idx)=>idx!==i)); }
  function pickMedicine(i:number, medId:string) { const m=medicines.find(x=>x.id===medId); if(!m) return; setItem(i,{medicineId:m.id, medicineName:m.displayName, genericName:m.genericName, strength:m.strength, form:m.form, route:m.route, instructions:m.defaultInstructions}); }

  async function saveDraft() {
    if(!encounterId) { setError(new AppCommandError({ schemaVersion: 1, code:'VALIDATION_FAILED', message: translate(locale,'prescriptions.needEncounter'), retryable:false, correlationId:'local' })); return; }
    setBusy(true); setError(null);
    try {
      const req: SavePrescriptionDraftRequest = { prescriptionId: selected?.id ?? null, encounterId, expectedRevision: selected?.revision ?? null, diagnosisText, advice, followUpText, notes, items: items.filter(i=>i.medicineName.trim()) };
      const saved = await invokeCommand<PrescriptionDto>('save_prescription_draft', { request: req });
      setSelected(saved); openRx(saved); setNotice(translate(locale,'prescriptions.saved')); await loadAll(patientId, encounterId);
    } catch(e){ setError(AppCommandError.from(e)); } finally { setBusy(false); }
  }
  async function finalize() {
    if(!selected) return; if(!window.confirm(translate(locale,'prescriptions.finalizeConfirm'))) return;
    setBusy(true); setError(null);
    try { const saved = await invokeCommand<PrescriptionDto>('finalize_prescription', { request: { prescriptionId: selected.id, expectedRevision: selected.revision } }); setSelected(saved); openRx(saved); setNotice(translate(locale,'prescriptions.finalized')); await loadAll(patientId, encounterId); }
    catch(e){ setError(AppCommandError.from(e)); } finally { setBusy(false); }
  }
  async function amend() {
    if(!selected) return; setBusy(true); setError(null);
    try { const saved = await invokeCommand<PrescriptionDto>('amend_prescription', { request: { prescriptionId: selected.id, reason: amendReason, diagnosisText, advice, followUpText, notes, items: items.filter(i=>i.medicineName.trim()) } }); setSelected(saved); openRx(saved); setAmendReason(''); setNotice(translate(locale,'prescriptions.amended')); await loadAll(patientId, encounterId); }
    catch(e){ setError(AppCommandError.from(e)); } finally { setBusy(false); }
  }
  async function loadPrint() {
    if(!selected) return; setBusy(true); setError(null);
    try { setPrintData(await invokeCommand<PrescriptionPrintDto>('get_prescription_print', { prescriptionId: selected.id })); }
    catch(e){ setError(AppCommandError.from(e)); } finally { setBusy(false); }
  }

  const readOnly = !!selected && selected.status !== 'draft';
  return (
    <div className="page">
      <header className="page__header page__header--row"><div><p className="eyebrow">{translate(locale,'app.name')}</p><h1>{translate(locale,'prescriptions.title')}</h1><p className="page__lede">{translate(locale,'prescriptions.subtitle')}</p></div>
        <button type="button" className="button button--secondary" onClick={openNew}>{translate(locale,'prescriptions.new')}</button></header>
      {error && <ErrorNotice error={error} locale={locale} onRetry={() => { setError(null); if(patientId) void loadAll(patientId, encounterId); }} />}
      {notice && !error && <p className="notice">{notice}</p>}
      <div className="split-grid">
        <section className="card"><div className="card__header"><h2>{translate(locale,'prescriptions.list')}</h2></div>
          <label className="field"><span className="field__label">{translate(locale,'appointments.patient')}</span>
            <select value={patientId} onChange={(e)=>setPatientId(e.target.value)}><option value="">{translate(locale,'appointments.selectPatient')}</option>{patients.map(p=><option key={p.id} value={p.id}>{p.fullName} ({p.patientNumber})</option>)}</select></label>
          <label className="field"><span className="field__label">{translate(locale,'prescriptions.encounter')}</span>
            <select value={encounterId} onChange={(e)=>setEncounterId(e.target.value)}><option value="">{translate(locale,'prescriptions.selectEncounter')}</option>{encounters.map(e=><option key={e.id} value={e.id}>{e.diagnosis || e.chiefComplaint || e.id.slice(0,8)} ({statusLabel(locale, e.status)})</option>)}</select></label>
          <ul className="list">{list.length===0 ? <li className="muted">{translate(locale,'prescriptions.empty')}</li> : list.map(rx => (
            <li key={rx.id}><button type="button" className={'list__button ' + (selected?.id===rx.id?'list__button--active':'')} onClick={()=>openRx(rx)}><span><strong>{rx.prescriptionNo || translate(locale,'prescriptions.draft')}</strong> <span className="muted">rev {rx.revision}</span></span><span className={'badge ' + (rx.status==='draft'?'badge--warn':'badge--ok')}>{statusLabel(locale, rx.status)}</span></button></li>
          ))}</ul>
        </section>
        <section className="card">
          <div className="card__header"><h2>{selected ? (selected.prescriptionNo || translate(locale,'prescriptions.draft')) : translate(locale,'prescriptions.newDraft')}</h2></div>
          {selected?.warnings?.length ? <div className="notice notice--warn"><strong>{translate(locale,'prescriptions.warnings')}</strong><ul>{selected.warnings.map((w,i)=><li key={i}>{w.message} - {w.medicineName} / {w.alertText}</li>)}</ul></div> : null}
          <div className="form-grid">
            <label className="field field--full"><span className="field__label">{translate(locale,'prescriptions.diagnosis')}</span><input value={diagnosisText} disabled={readOnly} onChange={(e)=>setDiagnosisText(e.target.value)} /></label>
            <label className="field field--full"><span className="field__label">{translate(locale,'prescriptions.advice')}</span><textarea value={advice} disabled={readOnly} onChange={(e)=>setAdvice(e.target.value)} rows={2} /></label>
            <label className="field"><span className="field__label">{translate(locale,'prescriptions.followUp')}</span><input value={followUpText} disabled={readOnly} onChange={(e)=>setFollowUpText(e.target.value)} /></label>
            <label className="field"><span className="field__label">{translate(locale,'prescriptions.notes')}</span><input value={notes} disabled={readOnly} onChange={(e)=>setNotes(e.target.value)} /></label>
          </div>
          <h3 className="card__subtitle" style={{marginTop:12}}>{translate(locale,'prescriptions.items')}</h3>
          {items.map((it, idx) => (
            <div key={idx} className="form-grid" style={{borderTop:'1px solid #eee', paddingTop:8, marginTop:8}}>
              <label className="field"><span className="field__label">{translate(locale,'prescriptions.pickMedicine')}</span>
                <select value={it.medicineId ?? ''} disabled={readOnly} onChange={(e)=>pickMedicine(idx, e.target.value)}><option value="">{translate(locale,'prescriptions.customMedicine')}</option>{medicines.map(m=><option key={m.id} value={m.id}>{m.displayName} {m.strength}</option>)}</select></label>
              <label className="field"><span className="field__label">{translate(locale,'prescriptions.medicineName')}</span><input value={it.medicineName} disabled={readOnly} onChange={(e)=>setItem(idx,{medicineName:e.target.value})} /></label>
              <label className="field"><span className="field__label">{translate(locale,'prescriptions.dose')}</span><input value={it.dose} disabled={readOnly} onChange={(e)=>setItem(idx,{dose:e.target.value})} /></label>
              <label className="field"><span className="field__label">{translate(locale,'prescriptions.frequency')}</span><input value={it.frequency} disabled={readOnly} onChange={(e)=>setItem(idx,{frequency:e.target.value})} /></label>
              <label className="field"><span className="field__label">{translate(locale,'prescriptions.duration')}</span><input value={it.duration} disabled={readOnly} onChange={(e)=>setItem(idx,{duration:e.target.value})} /></label>
              <label className="field"><span className="field__label">{translate(locale,'prescriptions.instructions')}</span><input value={it.instructions} disabled={readOnly} onChange={(e)=>setItem(idx,{instructions:e.target.value})} /></label>
              {!readOnly && <div className="field"><span className="field__label">&nbsp;</span><button type="button" className="button button--secondary" onClick={()=>removeItem(idx)}>{translate(locale,'prescriptions.remove')}</button></div>}
            </div>
          ))}
          {!readOnly && <div className="button-row" style={{marginTop:8}}><button type="button" className="button button--secondary" onClick={addItem}>{translate(locale,'prescriptions.addItem')}</button></div>}
          {!readOnly && <div className="button-row" style={{marginTop:12}}><button type="button" className="button button--primary" disabled={busy || !encounterId} onClick={()=>void saveDraft()}>{busy?translate(locale,'common.saving'):translate(locale,'prescriptions.saveDraft')}</button>{selected && <button type="button" className="button button--secondary" disabled={busy} onClick={()=>void finalize()}>{translate(locale,'prescriptions.finalize')}</button>}</div>}
          {selected && selected.status !== 'draft' && <p className="muted" style={{marginTop:12}}>{translate(locale,'prescriptions.readOnly')}</p>}
          {selected && selected.status !== 'draft' && (
            <div style={{marginTop:12}}><h3 className="card__subtitle">{translate(locale,'prescriptions.amendTitle')}</h3>
              <label className="field field--full"><span className="field__label">{translate(locale,'prescriptions.amendReason')}</span><input value={amendReason} onChange={(e)=>setAmendReason(e.target.value)} /></label>
              <div className="button-row"><button type="button" className="button button--secondary" disabled={busy || amendReason.trim().length<3} onClick={()=>void amend()}>{translate(locale,'prescriptions.amend')}</button><button type="button" className="button button--secondary" disabled={busy} onClick={()=>void loadPrint()}>{translate(locale,'prescriptions.printPreview')}</button></div>
            </div>
          )}
          {selected && selected.status !== 'draft' && !printData && <div className="button-row" style={{marginTop:8}}><button type="button" className="button button--secondary" disabled={busy} onClick={()=>void loadPrint()}>{translate(locale,'prescriptions.printPreview')}</button></div>}
          {printData && (
            <div className="card" style={{marginTop:12}}>
              <div className="card__header"><h3>{translate(locale,'prescriptions.printPreview')}</h3><button type="button" className="button button--secondary" onClick={()=>window.print()}>{translate(locale,'prescriptions.print')}</button></div>
              <div className="print-rx" style={{background:'#fff', color:'#000', padding:16, border:'1px solid #ccc'}}>
                <div style={{display:'flex', justifyContent:'space-between', gap:16}}>
                  <div><h2 style={{margin:0}}>{printData.clinicName || 'Clinic'}</h2><div>{printData.clinicAddress}</div><div>{printData.clinicPhone}</div><div>{printData.clinicRegistration}</div></div>
                  <div style={{textAlign:'right'}}><div><strong>{printData.prescription.prescriptionNo || 'DRAFT'}</strong></div><div>{printData.encounterDate || ''}</div><div>{printData.paperSize}</div></div>
                </div>
                <hr />
                <div><strong>{translate(locale,'prescriptions.patient')}:</strong> {printData.prescription.patientName} ({printData.prescription.patientNumber}) {printData.patientAge != null ? printData.patientAge + 'y' : ''} {printData.patientGender ? ' / ' + printData.patientGender : ''}</div>
                <div><strong>{translate(locale,'prescriptions.doctor')}:</strong> {printData.prescription.doctorName || '-'}</div>
                {printData.prescription.diagnosisText && <div><strong>{translate(locale,'prescriptions.diagnosis')}:</strong> {printData.prescription.diagnosisText}</div>}
                <h3 style={{marginTop:12}}>Rx</h3>
                <ol>{printData.prescription.items.map((it, i)=>(<li key={i} style={{marginBottom:6}}><strong>{it.medicineName}</strong> {it.strength} {it.form} {it.dose} {it.frequency} {it.duration} <div style={{fontSize:12}}>{[it.route,it.timing,it.instructions].filter(Boolean).join(' | ')}</div></li>))}</ol>
                {printData.prescription.advice && <div><strong>{translate(locale,'prescriptions.advice')}:</strong> {printData.prescription.advice}</div>}
                {printData.prescription.followUpText && <div><strong>{translate(locale,'prescriptions.followUp')}:</strong> {printData.prescription.followUpText}</div>}
                {printData.footer && <div style={{marginTop:16, fontSize:12}}>{printData.footer}</div>}
                <div style={{marginTop:24, fontSize:11, color:'#444'}}>{translate(locale,'prescriptions.snapshotNote')}</div>
              </div>
            </div>
          )}
        </section>
      </div>
    </div>
  );
}

