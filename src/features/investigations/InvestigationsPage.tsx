import { useEffect, useState } from 'react';
import { invokeCommand } from '../../lib/invoke';
import type { ClinicalDocumentDto, InvestigationCatalogDto, InvestigationOrderDto, PatientDto, ReferralDto } from '../../lib/contracts';
import { AppCommandError } from '../../lib/errors';
import { ErrorNotice } from '../../components/ErrorNotice';
import { translate, type Locale } from '../../lib/i18n';
import { docKindLabel, statusLabel } from '../../lib/labels';

interface Props { locale: Locale; }

export function InvestigationsPage({ locale }: Props) {
  const t = (k: any) => translate(locale, k);
  const [patients, setPatients] = useState<PatientDto[]>([]);
  const [patientId, setPatientId] = useState('');
  const [orders, setOrders] = useState<InvestigationOrderDto[]>([]);
  const [catalog, setCatalog] = useState<InvestigationCatalogDto[]>([]);
  const [docs, setDocs] = useState<ClinicalDocumentDto[]>([]);
  const [refs, setRefs] = useState<ReferralDto[]>([]);
  const [error, setError] = useState<AppCommandError | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [newItemName, setNewItemName] = useState('');
  const [indication, setIndication] = useState('');
  const [docTitle, setDocTitle] = useState('');
  const [docBody, setDocBody] = useState('');
  const [docKind, setDocKind] = useState('custom');
  const [refTo, setRefTo] = useState('');
  const [refReason, setRefReason] = useState('');
  const [resultSummary, setResultSummary] = useState('');
  const [selectedOrder, setSelectedOrder] = useState<InvestigationOrderDto|null>(null);

  async function load(pid: string) {
    const [o,c,d,r] = await Promise.all([
      invokeCommand<InvestigationOrderDto[]>('list_investigation_orders', { patientId: pid || null }),
      invokeCommand<InvestigationCatalogDto[]>('list_investigation_catalog', { includeInactive: false }),
      invokeCommand<ClinicalDocumentDto[]>('list_clinical_documents', { patientId: pid || null }),
      invokeCommand<ReferralDto[]>('list_referrals', { patientId: pid || null }),
    ]);
    setOrders(o); setCatalog(c); setDocs(d); setRefs(r);
  }
  useEffect(()=>{ (async()=>{ try{ const p = await invokeCommand<PatientDto[]>('list_patients', { search: null, includeArchived: false }); setPatients(p); if(p[0]){ setPatientId(p[0].id); await load(p[0].id);} else { await load(''); } } catch(e){ setError(AppCommandError.from(e)); } })(); }, []);
  useEffect(()=>{ if(patientId) void load(patientId).catch(e=>setError(AppCommandError.from(e))); }, [patientId]);

  async function addCatalog(){
    if(!newItemName.trim()) return; setBusy(true); setError(null);
    try{ await invokeCommand('upsert_investigation_catalog', { input:{ id:null, name:newItemName, category:'laboratory', code:'', defaultInstruction:'', specimen:'', isActive:true }}); setNewItemName(''); setNotice('Saved.'); await load(patientId);} catch(e){ setError(AppCommandError.from(e)); } finally{ setBusy(false); }
  }
  async function createOrder(){
    if(!patientId || !newItemName.trim()) return; setBusy(true); setError(null);
    try{ await invokeCommand('create_investigation_order', { request:{ patientId, encounterId:null, doctorId:null, clinicalIndication:indication, notes:'', items:[{ catalogId:null, itemName:newItemName, instruction:'' }] }}); setIndication(''); setNewItemName(''); setNotice('Order created.'); await load(patientId);} catch(e){ setError(AppCommandError.from(e)); } finally{ setBusy(false); }
  }
  async function addResult(){
    if(!selectedOrder) return; setBusy(true); setError(null);
    try{ await invokeCommand('add_investigation_result', { request:{ orderId:selectedOrder.id, itemId:selectedOrder.items[0]?.id ?? null, summary:resultSummary, observedAt:'', externalFacility:'', notes:'', abnormalFlag:'', attachmentName:'', attachmentPath:'', attachmentMime:'', attachmentSize:0, attachmentSha256:'' }}); setResultSummary(''); setNotice('Result recorded (review required).'); await load(patientId);} catch(e){ setError(AppCommandError.from(e)); } finally{ setBusy(false); }
  }
  async function markReviewed(orderId:string){
    setBusy(true); setError(null); try{ await invokeCommand('review_investigation_order', { request:{ orderId }}); setNotice('Marked reviewed.'); await load(patientId);} catch(e){ setError(AppCommandError.from(e)); } finally{ setBusy(false); }
  }
  async function createDoc(){
    if(!patientId || !docTitle.trim()) return; setBusy(true); setError(null);
    try{ await invokeCommand('create_clinical_document', { request:{ patientId, encounterId:null, templateId:null, kind:docKind, title:docTitle, body:docBody }}); setDocTitle(''); setDocBody(''); setNotice('Document draft saved.'); await load(patientId);} catch(e){ setError(AppCommandError.from(e)); } finally{ setBusy(false); }
  }
  async function finalizeDoc(id:string){
    if(!window.confirm('Finalize this document? A snapshot will be saved.')) return;
    setBusy(true); setError(null); try{ await invokeCommand('finalize_clinical_document', { request:{ documentId:id }}); setNotice('Document finalized.'); await load(patientId);} catch(e){ setError(AppCommandError.from(e)); } finally{ setBusy(false); }
  }
  async function createReferral(){
    if(!patientId || !refTo.trim()) return; setBusy(true); setError(null);
    try{ await invokeCommand('create_referral', { request:{ patientId, encounterId:null, referredTo:refTo, specialty:'', reason:refReason, urgency:'routine', summary:'' }}); setRefTo(''); setRefReason(''); setNotice('Referral saved.'); await load(patientId);} catch(e){ setError(AppCommandError.from(e)); } finally{ setBusy(false); }
  }

  return <div className="page">
    <div className="page__header"><div><p className="eyebrow">{t('sidebar.clinic')}</p><h2 className="page__title">{t('investigations.title')}</h2><p className="page__subtitle">{t('investigations.subtitle')}</p></div></div>
    {error && <ErrorNotice error={error} locale={locale} onRetry={()=>{ setError(null); void load(patientId); }} />}
    {notice && <div className="notice notice--success"><p className="notice__detail">{notice}</p></div>}
    <div className="grid grid--2">
      <section className="card"><h3 className="card__title">{t('investigations.orders')}</h3>
        <label className="field"><span className="field__label">{t('appointments.patient')}</span>
          <select value={patientId} onChange={e=>setPatientId(e.target.value)}><option value="">{t('appointments.selectPatient')}</option>{patients.map(p=><option key={p.id} value={p.id}>{p.fullName} ({p.patientNumber})</option>)}</select></label>
        <div className="form-grid">
          <label className="field"><span className="field__label">{t('investigations.testName')}</span><input value={newItemName} onChange={e=>setNewItemName(e.target.value)} /></label>
          <label className="field"><span className="field__label">{t('investigations.indication')}</span><input value={indication} onChange={e=>setIndication(e.target.value)} /></label>
        </div>
        <div className="button-row"><button className="button button--secondary" disabled={busy} onClick={()=>void addCatalog()}>{t('investigations.saveCatalog')}</button><button className="button button--primary" disabled={busy||!patientId} onClick={()=>void createOrder()}>{t('investigations.createOrder')}</button></div>
        <ul className="list" style={{marginTop:12}}>{orders.map(o=><li key={o.id}><button className="list__button" onClick={()=>setSelectedOrder(o)}><span className="list__title">{o.patientName} — {statusLabel(locale, o.status)}</span><span className="list__meta">{o.items.map(i=>i.itemName).join(', ')} · {o.orderedAt}</span></button></li>)}{orders.length===0 && <li className="list__empty">{t('investigations.noOrders')}</li>}</ul>
      </section>
      <section className="card"><h3 className="card__title">{t('investigations.results')}</h3>
        {selectedOrder ? <div>
          <p className="card__meta">{selectedOrder.items.map(i=>i.itemName).join(', ')} — {statusLabel(locale, selectedOrder.status)}</p>
          <label className="field field--full"><span className="field__label">{t('investigations.resultSummary')}</span><textarea value={resultSummary} onChange={e=>setResultSummary(e.target.value)} rows={3} /></label>
          <div className="button-row"><button className="button button--primary" disabled={busy} onClick={()=>void addResult()}>{t('investigations.addResult')}</button><button className="button button--secondary" disabled={busy} onClick={()=>void markReviewed(selectedOrder.id)}>{t('investigations.markReviewed')}</button></div>
          <ul className="list" style={{marginTop:8}}>{selectedOrder.results.map(r=><li key={r.id} className="list__item"><span className="list__title">{r.summary || t('investigations.attachment')} {r.abnormalFlag ? [] : ''}</span><span className="list__meta">{r.receivedAt} {r.reviewedAt ? '✓ ' + t('investigations.reviewed') : '· ' + t('investigations.pendingReview')}</span></li>)} </ul>
        </div> : <p className="card__meta">{t('investigations.selectOrder')}</p>}
        <div className="divider" />
        <h4 className="card__subtitle">{t('investigations.catalog')}</h4>
        <ul className="list">{catalog.map(c=><li key={c.id} className="list__item"><span className="list__title">{c.name}</span><span className="list__meta">{c.category} {c.specimen}</span></li>)}{catalog.length===0 && <li className="list__empty">{t('investigations.noCatalog')}</li>}</ul>
      </section>
      <section className="card"><h3 className="card__title">{t('investigations.documents')}</h3>
        <div className="form-grid">
          <label className="field"><span className="field__label">{t('investigations.docKind')}</span><select value={docKind} onChange={e=>setDocKind(e.target.value)}><option value="referral">{t('investigations.kind.referral')}</option><option value="certificate">{t('investigations.kind.certificate')}</option><option value="visit_summary">{t('investigations.kind.visit_summary')}</option><option value="instruction">{t('investigations.kind.instruction')}</option><option value="custom">{t('investigations.kind.custom')}</option></select></label>
          <label className="field"><span className="field__label">{t('investigations.docTitle')}</span><input value={docTitle} onChange={e=>setDocTitle(e.target.value)} /></label>
          <label className="field field--full"><span className="field__label">{t('investigations.docBody')}</span><textarea value={docBody} onChange={e=>setDocBody(e.target.value)} rows={4} /></label>
        </div>
        <div className="button-row"><button className="button button--primary" disabled={busy||!patientId} onClick={()=>void createDoc()}>{t('investigations.saveDraft')}</button></div>
        <ul className="list" style={{marginTop:12}}>{docs.map(d=><li key={d.id} className="list__item"><span className="list__title">{d.title} — {statusLabel(locale, d.status)}</span><span className="list__meta">{docKindLabel(locale, d.kind)} · rev {d.revision}</span>{d.status==='draft' && <button className="button button--secondary" disabled={busy} onClick={()=>void finalizeDoc(d.id)}>{t('investigations.finalize')}</button>}</li>)}{docs.length===0 && <li className="list__empty">{t('investigations.noDocs')}</li>}</ul>
      </section>
      <section className="card"><h3 className="card__title">{t('investigations.referrals')}</h3>
        <div className="form-grid">
          <label className="field"><span className="field__label">{t('investigations.referredTo')}</span><input value={refTo} onChange={e=>setRefTo(e.target.value)} /></label>
          <label className="field"><span className="field__label">{t('investigations.reason')}</span><input value={refReason} onChange={e=>setRefReason(e.target.value)} /></label>
        </div>
        <div className="button-row"><button className="button button--primary" disabled={busy||!patientId} onClick={()=>void createReferral()}>{t('investigations.createReferral')}</button></div>
        <ul className="list" style={{marginTop:12}}>{refs.map(r=><li key={r.id} className="list__item"><span className="list__title">{r.referredTo} — {statusLabel(locale, r.status)}</span><span className="list__meta">{r.reason} · {r.createdAt}</span></li>)}{refs.length===0 && <li className="list__empty">{t('investigations.noReferrals')}</li>}</ul>
      </section>
    </div>
  </div>;
}
