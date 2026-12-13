import { useEffect, useState } from 'react';
import { ErrorNotice } from '../../components/ErrorNotice';
import type { EncounterDto, EncounterSnapshotDto, PatientDto, SaveEncounterDraftRequest, VitalsDto } from '../../lib/contracts';
import { AppCommandError } from '../../lib/errors';
import { invokeCommand } from '../../lib/invoke';
import { translate, type Locale } from '../../lib/i18n';
import { statusLabel } from '../../lib/labels';

interface Props { locale: Locale; }
const emptyVitals: VitalsDto = { temperature: '', pulse: '', bp: '', spo2: '', weight: '', height: '', bmi: '' };
const emptyDraft = (patientId = ''): SaveEncounterDraftRequest => ({ encounterId: null, patientId, appointmentId: null, doctorId: null, expectedRevision: null, chiefComplaint: '', history: '', examination: '', assessment: '', diagnosis: '', plan: '', advice: '', notes: '', vitals: { ...emptyVitals }, followUpDate: null, followUpReason: '' });

export function EncountersPage({ locale }: Props) {
  const [patients, setPatients] = useState<PatientDto[]>([]);
  const [patientId, setPatientId] = useState('');
  const [list, setList] = useState<EncounterDto[]>([]);
  const [selected, setSelected] = useState<EncounterDto | null>(null);
  const [snapshots, setSnapshots] = useState<EncounterSnapshotDto[]>([]);
  const [draft, setDraft] = useState<SaveEncounterDraftRequest>(emptyDraft());
  const [busy, setBusy] = useState(false); const [error, setError] = useState<AppCommandError | null>(null);
  const [notice, setNotice] = useState<string | null>(null); const [saveState, setSaveState] = useState<'idle'|'saving'|'saved'|'failed'>('idle');
  const [amendReason, setAmendReason] = useState(''); const [completeAppointment, setCompleteAppointment] = useState(true);

  async function loadList(pid: string) { setList(await invokeCommand<EncounterDto[]>('list_encounters', { patientId: pid || null })); }
  async function loadSnapshots(id: string) { setSnapshots(await invokeCommand<EncounterSnapshotDto[]>('list_encounter_snapshots', { encounterId: id })); }

  useEffect(() => { (async () => { try { const rows = await invokeCommand<PatientDto[]>('list_patients', { search: null, includeArchived: false }); setPatients(rows); if (rows[0]) { setPatientId(rows[0].id); setDraft(d=>({ ...d, patientId: rows[0].id })); } } catch (e) { setError(AppCommandError.from(e)); } })(); }, []);
  useEffect(() => { if (patientId) void loadList(patientId).catch((e)=>setError(AppCommandError.from(e))); }, [patientId]);

  // Autosave active draft after edits.
  useEffect(() => {
    if (!draft.encounterId || !patientId || (selected && selected.status !== 'draft')) return;
    setSaveState('saving');
    const t = window.setTimeout(async () => {
      try { const saved = await invokeCommand<EncounterDto>('save_encounter_draft', { request: draft }); setSelected(saved); setDraft(d=>({ ...d, encounterId: saved.id, expectedRevision: saved.revision })); setSaveState('saved'); await loadList(patientId); }
      catch (e) { setSaveState('failed'); setError(AppCommandError.from(e)); }
    }, 1200);
    return () => window.clearTimeout(t);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [draft.chiefComplaint,draft.history,draft.examination,draft.assessment,draft.diagnosis,draft.plan,draft.advice,draft.notes,draft.followUpDate,draft.followUpReason,JSON.stringify(draft.vitals)]);

  function openNew() { setSelected(null); setSnapshots([]); setAmendReason(''); setSaveState('idle'); setNotice(null); setDraft(emptyDraft(patientId)); }
  function openEncounter(enc: EncounterDto) {
    setSelected(enc); setNotice(null); setSaveState('idle'); setAmendReason('');
    setDraft({ encounterId: enc.id, patientId: enc.patientId, appointmentId: enc.appointmentId, doctorId: enc.doctorId, expectedRevision: enc.revision, chiefComplaint: enc.chiefComplaint, history: enc.history, examination: enc.examination, assessment: enc.assessment, diagnosis: enc.diagnosis, plan: enc.plan, advice: enc.advice, notes: enc.notes, vitals: enc.vitals, followUpDate: enc.followUpDate, followUpReason: enc.followUpReason });
    void loadSnapshots(enc.id).catch((e)=>setError(AppCommandError.from(e)));
  }

  async function createOrSave() {
    setBusy(true); setError(null);
    try {
      const req = draft.encounterId ? draft : { ...draft, encounterId: null, expectedRevision: null, patientId };
      const saved = await invokeCommand<EncounterDto>('save_encounter_draft', { request: req });
      setSelected(saved); setDraft(d=>({ ...d, encounterId: saved.id, expectedRevision: saved.revision, patientId: saved.patientId })); setSaveState('saved');
      setNotice(draft.encounterId ? translate(locale,'encounters.saved') : translate(locale,'encounters.draftCreated'));
      await loadList(patientId);
    } catch(e) { setSaveState('failed'); setError(AppCommandError.from(e)); } finally { setBusy(false); }
  }
  async function finalize() {
    if (!selected) return; if (!window.confirm(translate(locale,'encounters.finalizeConfirm'))) return;
    setBusy(true); setError(null);
    try { const saved = await invokeCommand<EncounterDto>('finalize_encounter', { request: { encounterId: selected.id, expectedRevision: selected.revision, completeAppointment } }); setSelected(saved); setNotice(translate(locale,'encounters.finalized')); await loadList(patientId); await loadSnapshots(saved.id); }
    catch(e){ setError(AppCommandError.from(e)); } finally { setBusy(false); }
  }
  async function amend() {
    if (!selected) return; setBusy(true); setError(null);
    try { const saved = await invokeCommand<EncounterDto>('amend_encounter', { request: { encounterId: selected.id, reason: amendReason, chiefComplaint: draft.chiefComplaint, history: draft.history, examination: draft.examination, assessment: draft.assessment, diagnosis: draft.diagnosis, plan: draft.plan, advice: draft.advice, notes: draft.notes, vitals: draft.vitals, followUpDate: draft.followUpDate ?? null, followUpReason: draft.followUpReason } }); setSelected(saved); setAmendReason(''); setNotice(translate(locale,'encounters.amended')); await loadList(patientId); await loadSnapshots(saved.id); }
    catch(e){ setError(AppCommandError.from(e)); } finally { setBusy(false); }
  }

  const setV = (k: keyof VitalsDto, value: string) => setDraft(d=>({ ...d, vitals: { ...d.vitals, [k]: value } }));
  const readOnly = !!selected && selected.status !== 'draft';
  const v = draft.vitals;
  return (
    <div className="page">
      <header className="page__header page__header--row"><div><p className="eyebrow">{translate(locale, 'app.name')}</p><h1>{translate(locale, 'encounters.title')}</h1><p className="page__lede">{translate(locale, 'encounters.subtitle')}</p></div>
        <button type="button" className="button button--secondary" onClick={openNew}>{translate(locale,'encounters.new')}</button></header>
      {error && <ErrorNotice error={error} locale={locale} onRetry={() => { setError(null); if (patientId) void loadList(patientId); }} />}
      {notice && !error && <p className="notice">{notice}</p>}

      <div className="split-grid">
        <section className="card"><div className="card__header"><h2>{translate(locale,'encounters.list')}</h2></div>
          <label className="field"><span className="field__label">{translate(locale,'appointments.patient')}</span>
            <select value={patientId} onChange={(e)=>{ setPatientId(e.target.value); setDraft(d=>({...d,patientId:e.target.value})); }}>
              <option value="">{translate(locale,'appointments.selectPatient')}</option>
              {patients.map(p=><option key={p.id} value={p.id}>{p.fullName} ({p.patientNumber})</option>)}
            </select></label>
                    <ul className="list">
            {list.length === 0 ? <li className="muted">{translate(locale, 'encounters.empty')}</li> : list.map((enc) => (
              <li key={enc.id}>
                <button type="button" className={`list__button ${selected?.id === enc.id ? 'list__button--active' : ''}`} onClick={() => openEncounter(enc)}>
                  <span><strong>{enc.patientName}</strong> <span className="muted">rev {enc.revision}</span></span>
                  <span className={`badge ${enc.status === 'draft' ? 'badge--warn' : 'badge--ok'}`}>{statusLabel(locale, enc.status)}</span>
                </button>
              </li>
            ))}
          </ul>
        </section>

        <section className="card">
          <div className="card__header"><h2>{selected ? translate(locale,'encounters.edit') : translate(locale,'encounters.newDraft')}</h2><span className="muted">{saveState==='saving'?translate(locale,'encounters.saving'):saveState==='saved'?translate(locale,'encounters.savedAuto'):saveState==='failed'?translate(locale,'encounters.saveFailed'):''}</span></div>
          <div className="form-grid">
            <label className="field field--full"><span className="field__label">{translate(locale,'encounters.chiefComplaint')}</span><textarea value={draft.chiefComplaint} disabled={readOnly} onChange={(e)=>setDraft({...draft,chiefComplaint:e.target.value})} rows={2} /></label>
            <label className="field field--full"><span className="field__label">{translate(locale,'encounters.history')}</span><textarea value={draft.history} disabled={readOnly} onChange={(e)=>setDraft({...draft,history:e.target.value})} rows={3} /></label>
            <label className="field field--full"><span className="field__label">{translate(locale,'encounters.examination')}</span><textarea value={draft.examination} disabled={readOnly} onChange={(e)=>setDraft({...draft,examination:e.target.value})} rows={2} /></label>
            <label className="field"><span className="field__label">{translate(locale,'encounters.diagnosis')}</span><input value={draft.diagnosis} disabled={readOnly} onChange={(e)=>setDraft({...draft,diagnosis:e.target.value})} /></label>
            <label className="field"><span className="field__label">{translate(locale,'encounters.plan')}</span><input value={draft.plan} disabled={readOnly} onChange={(e)=>setDraft({...draft,plan:e.target.value})} /></label>
            <label className="field field--full"><span className="field__label">{translate(locale,'encounters.notes')}</span><textarea value={draft.notes} disabled={readOnly} onChange={(e)=>setDraft({...draft,notes:e.target.value})} rows={2} /></label>
          </div>
          <h3 className="card__subtitle" style={{marginTop:12}}>{translate(locale,'encounters.vitals')}</h3>
          <div className="form-grid">
            <label className="field"><span className="field__label">{translate(locale,'encounters.temp')}</span><input value={v.temperature} disabled={readOnly} onChange={(e)=>setV('temperature',e.target.value)} /></label>
            <label className="field"><span className="field__label">{translate(locale,'encounters.pulse')}</span><input value={v.pulse} disabled={readOnly} onChange={(e)=>setV('pulse',e.target.value)} /></label>
            <label className="field"><span className="field__label">{translate(locale,'encounters.bp')}</span><input value={v.bp} disabled={readOnly} onChange={(e)=>setV('bp',e.target.value)} /></label>
            <label className="field"><span className="field__label">{translate(locale,'encounters.spo2')}</span><input value={v.spo2} disabled={readOnly} onChange={(e)=>setV('spo2',e.target.value)} /></label>
            <label className="field"><span className="field__label">{translate(locale,'encounters.weight')}</span><input value={v.weight} disabled={readOnly} onChange={(e)=>setV('weight',e.target.value)} /></label>
            <label className="field"><span className="field__label">{translate(locale,'encounters.height')}</span><input value={v.height} disabled={readOnly} onChange={(e)=>setV('height',e.target.value)} /></label>
          </div>
          <div className="form-grid" style={{marginTop:8}}>
            <label className="field"><span className="field__label">{translate(locale,'followups.dueDate')}</span><input type="date" value={draft.followUpDate ?? ''} disabled={readOnly} onChange={(e)=>setDraft({...draft, followUpDate: e.target.value || null})} /></label>
            <label className="field"><span className="field__label">{translate(locale,'followups.reason')}</span><input value={draft.followUpReason} disabled={readOnly} onChange={(e)=>setDraft({...draft, followUpReason:e.target.value})} /></label>
          </div>
          {!readOnly ? (
            <div className="button-row" style={{marginTop:12}}>
              <button type="button" className="button button--primary" disabled={busy || !patientId} onClick={()=>void createOrSave()}>{busy?translate(locale,'common.saving'):translate(locale,'encounters.saveDraft')}</button>
              {selected && <label className="muted" style={{display:'flex',gap:8,alignItems:'center'}}><input type="checkbox" checked={completeAppointment} onChange={(e)=>setCompleteAppointment(e.target.checked)} /> {translate(locale,'encounters.completeAppointment')}</label>}
              {selected && <button type="button" className="button button--secondary" disabled={busy} onClick={()=>void finalize()}>{translate(locale,'encounters.finalize')}</button>}
            </div>
          ) : <p className="muted" style={{marginTop:12}}>{translate(locale,'encounters.readOnly')}</p>}

          {selected && selected.status !== 'draft' && (
            <div style={{marginTop:16}}>
              <h3 className="card__subtitle">{translate(locale,'encounters.amendTitle')}</h3>
              <p className="muted">{translate(locale,'encounters.amendHint')}</p>
              <label className="field field--full"><span className="field__label">{translate(locale,'encounters.amendReason')}</span><input value={amendReason} onChange={(e)=>setAmendReason(e.target.value)} /></label>
              <div className="button-row"><button type="button" className="button button--secondary" disabled={busy || amendReason.trim().length < 3} onClick={()=>void amend()}>{translate(locale,'encounters.amend')}</button></div>
            </div>
          )}

          {snapshots.length > 0 && (<div style={{marginTop:16}}><h3 className="card__subtitle">{translate(locale,'encounters.snapshots')}</h3>
                      <ul className="list">
            {list.length === 0 ? <li className="muted">{translate(locale, 'encounters.empty')}</li> : list.map((enc) => (
              <li key={enc.id}>
                <button type="button" className={`list__button ${selected?.id === enc.id ? 'list__button--active' : ''}`} onClick={() => openEncounter(enc)}>
                  <span><strong>{enc.patientName}</strong> <span className="muted">rev {enc.revision}</span></span>
                  <span className={`badge ${enc.status === 'draft' ? 'badge--warn' : 'badge--ok'}`}>{statusLabel(locale, enc.status)}</span>
                </button>
              </li>
            ))}
          </ul></div>)}
        </section>
      </div>
    </div>
  );
}


