import { useEffect, useState } from 'react';
import { translate, type Locale } from '../../lib/i18n';
import { hasPermission, PERMISSIONS, type InvoiceDto, type PatientDto, type PaymentDto, type ServiceDto, type SessionUser, type ClinicProfile, type InvoicePrintSettingsDto } from '../../lib/contracts';
import { invokeCommand } from '../../lib/invoke';
import { AppCommandError } from '../../lib/errors';
import { ErrorNotice } from '../../components/ErrorNotice';
import { formatMoneyMinor } from '../../lib/format';
import { statusLabel, methodLabel } from '../../lib/labels';
import { printHtml } from '../../lib/print';

type Props = { sessionUser: SessionUser; locale: Locale };
const emptyItem = () => ({ serviceId: null as string | null, description: '', quantity: 1, unitPriceMinor: 0 });

export function BillingPage({ sessionUser, locale }: Props) {
  const t = (k: any) => translate(locale, k);
  const canServices = hasPermission(sessionUser, PERMISSIONS.settingsManage);
  const [patients, setPatients] = useState<PatientDto[]>([]);
  const [services, setServices] = useState<ServiceDto[]>([]);
  const [invoices, setInvoices] = useState<InvoiceDto[]>([]);
  const [payments, setPayments] = useState<PaymentDto[]>([]);
  const [patientId, setPatientId] = useState('');
  const [patientQuery, setPatientQuery] = useState('');
  const [notes, setNotes] = useState('');
  const [discountMinor, setDiscountMinor] = useState(0);
  const [items, setItems] = useState([emptyItem()]);
  const [balance, setBalance] = useState<number | null>(null);
  const [serviceName, setServiceName] = useState(''); const [serviceCategory, setServiceCategory] = useState('consultation'); const [serviceCode, setServiceCode] = useState(''); const [servicePrice, setServicePrice] = useState(0);
  const [payAmount, setPayAmount] = useState(0); const [payMethod, setPayMethod] = useState('cash'); const [payNotes, setPayNotes] = useState(''); const [payInvoiceId, setPayInvoiceId] = useState('');
  const [voidReason, setVoidReason] = useState('');
  const [voidFor, setVoidFor] = useState<string | null>(null);
  const [error, setError] = useState<AppCommandError | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [clinic, setClinic] = useState<ClinicProfile | null>(null);
  const [printSettings, setPrintSettings] = useState<InvoicePrintSettingsDto | null>(null);
  const selectedPatient = patients.find((p) => p.id === patientId) ?? null;

  async function load(pid?: string) {
    setError(null);
    const [pats, svcs, invs, pays] = await Promise.all([
      invokeCommand<PatientDto[]>('list_patients', { search: null, includeArchived: false }),
      invokeCommand<ServiceDto[]>('list_services', { includeInactive: true }),
      invokeCommand<InvoiceDto[]>('list_invoices', { patientId: pid ?? null }),
      invokeCommand<PaymentDto[]>('list_payments', { patientId: pid ?? null }),
    ]);
    setPatients(pats); setServices(svcs); setInvoices(invs); setPayments(pays);
    if (pid) setBalance(await invokeCommand<number>('get_patient_balance', { patientId: pid })); else setBalance(null);
  }
  useEffect(() => { void load(patientId || undefined).catch((e) => setError(AppCommandError.from(e))); }, [patientId]);
  useEffect(() => { void (async () => { try { const [c, ps] = await Promise.all([invokeCommand<ClinicProfile>('get_clinic_profile').catch(()=>null), invokeCommand<InvoicePrintSettingsDto>('get_print_settings').catch(()=>null)]); setClinic(c); setPrintSettings(ps);} catch {} })(); }, []);

  async function saveService() {
    try { await invokeCommand<ServiceDto>('upsert_service', { input: { name: serviceName, category: serviceCategory, code: serviceCode, defaultPriceMinor: servicePrice, isActive: true } }); setServiceName(''); setServiceCode(''); setServicePrice(0); setNotice(t('billing.serviceSaved')); await load(patientId || undefined); } catch (e) { setError(AppCommandError.from(e)); }
  }
  async function saveDraft() {
    try { await invokeCommand<InvoiceDto>('save_invoice_draft', { request: { patientId, notes, discountMinor, items } }); setNotes(''); setDiscountMinor(0); setItems([emptyItem()]); setNotice(t('billing.saved')); await load(patientId || undefined); } catch (e) { setError(AppCommandError.from(e)); }
  }
  async function post(id: string) {
    try { await invokeCommand<InvoiceDto>('post_invoice', { request: { invoiceId: id } }); setNotice(t('billing.posted')); await load(patientId || undefined); } catch (e) { setError(AppCommandError.from(e)); }
  }
  async function voidDraft(id: string) {
    try { await invokeCommand('void_invoice_draft', { request: { invoiceId: id, reason: voidReason || t('billing.voidDefaultReason') } }); setVoidReason(''); setVoidFor(null); setNotice(t('billing.voided')); await load(patientId || undefined); } catch (e) { setError(AppCommandError.from(e)); }
  }
  function takePayment(inv: InvoiceDto) {
    setPatientId(inv.patientId);
    setPayInvoiceId(inv.id);
    setPayAmount(inv.dueMinor > 0 ? inv.dueMinor : 0);
    setNotice(null);
    window.setTimeout(() => {
      document.getElementById('billing-payment')?.scrollIntoView({ behavior: 'smooth', block: 'start' });
      document.getElementById('payment-amount')?.focus();
    }, 50);
  }
  async function receivePayment() {
    try { const payment = await invokeCommand<PaymentDto>('receive_payment', { request: { patientId, amountMinor: payAmount, method: payMethod, notes: payNotes, invoiceId: payInvoiceId || null } }); setPayAmount(0); setPayNotes(''); setPayInvoiceId(''); setNotice(t('billing.paymentReceived')); await load(patientId || undefined); printReceipt(payment); } catch (e) { setError(AppCommandError.from(e)); }
  }

  function printInvoice(inv: InvoiceDto) {
    const paper = printSettings?.invoice.paper ?? 'A4';
    const margin = printSettings?.invoice.marginMm ?? '12';
    const footer = printSettings?.invoice.footer ?? '';
    const clinicName = clinic?.name || 'EagleNest Clinic';
    const clinicMeta = [clinic?.phone, clinic?.address, clinic?.registrationText].filter(Boolean).join(' | ');
    const date = new Date(inv.postedAt ?? inv.createdAt).toLocaleString();
    const rows = inv.items.map(i => '<tr><td>' + i.description + '</td><td>' + i.quantity + '</td><td>' + formatMoneyMinor(i.unitPriceMinor) + '</td><td>' + formatMoneyMinor(i.lineTotalMinor) + '</td></tr>').join('');
    const html = '<!doctype html><html><head><meta charset="utf-8"><title>' + t('billing.print.invoiceTitle') + '</title>'
      + '<style>body{font-family:Arial,sans-serif;margin:' + margin + 'mm;color:#1f2937;line-height:1.4;} .doc{max-width:900px;margin:0 auto;} .head{display:flex;justify-content:space-between;gap:16px;align-items:flex-start;border-bottom:2px solid #2e6b57;padding-bottom:12px;margin-bottom:16px;} .brand{margin:0;font-size:26px;color:#1f4f40;} .muted{color:#5b6773;font-size:12px;} .title{margin:0 0 6px;font-size:20px;color:#111827;} .meta{margin-top:6px;color:#374151;font-size:13px;} .pill{display:inline-block;padding:2px 8px;border:1px solid #d7e6df;border-radius:999px;background:#f4faf7;font-size:12px;} table.items{width:100%;margin-top:14px;border-collapse:collapse;font-size:13px;} table.items th,table.items td{padding:10px 8px;border-bottom:1px solid #e5e7eb;text-align:left;} table.items th{background:#f7faf9;color:#374151;font-weight:600;} .totals{margin-top:14px;max-width:340px;margin-left:auto;border:1px solid #e5e7eb;border-radius:10px;padding:10px 12px;background:#fafcfb;} .totals div{display:flex;justify-content:space-between;padding:5px 0;font-size:13px;} .totals .total{font-size:18px;font-weight:700;color:#1f4f40;border-top:1px solid #e5e7eb;margin-top:4px;padding-top:8px;} .notes{margin-top:14px;font-size:13px;} .footer{margin-top:18px;padding-top:10px;border-top:1px solid #e5e7eb;font-size:11px;color:#5b6773;} @media print{@page{size:' + paper + ';margin:' + margin + 'mm;} body{-webkit-print-color-adjust:exact;print-color-adjust:exact;}}</style></head><body><div class="doc">'
      + '<div class="head"><div><h1 class="brand">' + clinicName + '</h1><div class="muted">' + clinicMeta + '</div></div><div style="text-align:right"><div class="title">' + t('billing.print.invoiceTitle') + '</div><div class="pill">' + (inv.invoiceNo ?? t('billing.print.draft')) + '</div></div></div>'
      + '<div class="meta"><strong>' + t('billing.print.patient') + ':</strong> ' + inv.patientName + ' (' + inv.patientNumber + ') &nbsp; | &nbsp; <strong>' + t('billing.print.date') + ':</strong> ' + date + ' &nbsp; | &nbsp; <strong>' + t('billing.print.status') + ':</strong> ' + statusLabel(locale, inv.status) + '</div>'
      + '<table class="items"><thead><tr><th>' + t('billing.print.description') + '</th><th>' + t('billing.print.qty') + '</th><th>' + t('billing.print.unit') + '</th><th>' + t('billing.print.lineTotal') + '</th></tr></thead><tbody>' + rows + '</tbody></table>'
      + '<div class="totals"><div><span>' + t('billing.print.subtotal') + '</span><span>' + formatMoneyMinor(inv.subtotalMinor) + '</span></div><div><span>' + t('billing.print.discount') + '</span><span>' + formatMoneyMinor(inv.discountMinor) + '</span></div><div class="total"><span>' + t('billing.print.total') + '</span><span>' + formatMoneyMinor(inv.totalMinor) + '</span></div><div><span>' + t('billing.print.paid') + '</span><span>' + formatMoneyMinor(inv.paidMinor) + '</span></div><div><span>' + t('billing.print.due') + '</span><span>' + formatMoneyMinor(inv.dueMinor) + '</span></div></div>'
      + (inv.notes ? '<div class="notes"><strong>' + t('billing.print.notes') + ':</strong> ' + inv.notes + '</div>' : '')
      + (footer ? '<div class="footer">' + footer + '</div>' : '')
      + '<div class="footer">' + t('billing.print.printedFromLocal') + ' ' + new Date().toLocaleString() + '</div></div></body></html>';
    printHtml(html);
  }

  function printReceipt(payment: PaymentDto) {
    const paper = printSettings?.receipt.paper ?? 'A5';
    const margin = printSettings?.receipt.marginMm ?? '10';
    const footer = printSettings?.receipt.footer ?? '';
    const clinicName = clinic?.name || 'EagleNest Clinic';
    const clinicMeta = [clinic?.phone, clinic?.address, clinic?.registrationText].filter(Boolean).join(' | ');
    const date = new Date(payment.receivedAt).toLocaleString();
    const html = '<!doctype html><html><head><meta charset="utf-8"><title>' + t('billing.print.receipt') + '</title>'
      + '<style>body{font-family:Arial,sans-serif;margin:' + margin + 'mm;color:#1f2937;line-height:1.4;} .doc{max-width:720px;margin:0 auto;} .head{border-bottom:2px solid #2e6b57;padding-bottom:12px;margin-bottom:16px;} .brand{margin:0;font-size:24px;color:#1f4f40;} .muted{color:#5b6773;font-size:12px;} .title{margin:10px 0 0;font-size:18px;color:#111827;} .box{border:1px solid #e5e7eb;border-radius:10px;overflow:hidden;margin-top:12px;} table{width:100%;border-collapse:collapse;font-size:13px;} td{padding:10px 12px;border-bottom:1px solid #eef2f4;vertical-align:top;} tr:last-child td{border-bottom:none;} td:first-child{color:#5b6773;width:38%;} .total{font-size:20px;font-weight:700;color:#1f4f40;} .paid{margin-top:14px;padding:12px 14px;border:1px solid #d7e6df;background:#f4faf7;border-radius:10px;display:flex;justify-content:space-between;align-items:center;font-size:14px;} .footer{margin-top:18px;padding-top:10px;border-top:1px solid #e5e7eb;font-size:11px;color:#5b6773;} @media print{@page{size:' + paper + ';margin:' + margin + 'mm;} body{-webkit-print-color-adjust:exact;print-color-adjust:exact;}}</style></head><body><div class="doc">'
      + '<div class="head"><h1 class="brand">' + clinicName + '</h1><div class="muted">' + clinicMeta + '</div><div class="title">' + t('billing.print.paymentReceipt') + '</div></div>'
      + '<div class="box"><table>'
      + '<tr><td>' + t('billing.print.receipt') + '</td><td><strong>' + (payment.receiptNo ?? payment.id) + '</strong></td></tr>'
      + '<tr><td>' + t('billing.print.date') + '</td><td>' + date + '</td></tr>'
      + '<tr><td>' + t('billing.print.patient') + '</td><td>' + payment.patientName + ' (' + payment.patientNumber + ')</td></tr>'
      + '<tr><td>' + t('billing.print.method') + '</td><td>' + methodLabel(locale, payment.method) + '</td></tr>'
      + '<tr><td>' + t('billing.print.notes') + '</td><td>' + (payment.notes || '-') + '</td></tr></table></div>'
      + '<div class="paid"><span>' + t('billing.print.amount') + '</span><span class="total">' + formatMoneyMinor(payment.amountMinor) + '</span></div>'
      + (footer ? '<div class="footer">' + footer + '</div>' : '')
      + '<div class="footer">' + t('billing.print.printedFromLocal') + ' ' + new Date().toLocaleString() + '</div></div></body></html>';
    printHtml(html);
  }

  return <div className="page page--wide">
    <header className="page__header">
      <div>
        <p className="eyebrow">{translate(locale, 'app.name')}</p>
        <h1>{t('billing.title')}</h1>
        <p className="page__lede">{t('billing.subtitle')}</p>
      </div>
    </header>
    {error && <ErrorNotice error={error} locale={locale} onRetry={() => void load(patientId || undefined)} />}
    {notice && <p className="notice">{notice}</p>}

    <section className="card">
      <div className="card__header"><div><h3>{t('billing.howTitle')}</h3><p className="section-note">{t('billing.howSubtitle')}</p></div></div>
      <div className="kpi-grid">
        <div className="card kpi-card"><span className="badge">{t('billing.step1')}</span><strong style={{fontSize:'16px'}}>{t('billing.stepServices')}</strong><span className="muted">{t('billing.stepServicesHint')}</span></div>
        <div className="card kpi-card"><span className="badge">{t('billing.step2')}</span><strong style={{fontSize:'16px'}}>{t('billing.stepInvoice')}</strong><span className="muted">{t('billing.stepInvoiceHint')}</span></div>
        <div className="card kpi-card"><span className="badge">{t('billing.step3')}</span><strong style={{fontSize:'16px'}}>{t('billing.stepPayment')}</strong><span className="muted">{t('billing.stepPaymentHint')}</span></div>
      </div>
    </section>

    {canServices && <section className="card">
      <div className="card__header"><div><h3>{t('billing.services')}</h3><p className="section-note">{t('billing.servicesHint')}</p></div></div>
      <div className="form-grid">
        <label>{t('billing.serviceName')}<input value={serviceName} onChange={e=>setServiceName(e.target.value)} placeholder={t('billing.serviceNamePh')} /></label>
        <label>{t('billing.category')}<input value={serviceCategory} onChange={e=>setServiceCategory(e.target.value)} placeholder={t('billing.categoryPh')} /></label>
        <label>{t('billing.code')}<input value={serviceCode} onChange={e=>setServiceCode(e.target.value)} placeholder={t('billing.codePh')} /></label>
        <label>{t('billing.priceMinor')}<input type="number" value={servicePrice} onChange={e=>setServicePrice(Number(e.target.value))} placeholder={t('billing.pricePh')} /><span className="section-note">{t('billing.minorHint')}</span></label>
      </div>
      <div className="actions"><button className="button button--primary" onClick={() => void saveService()} disabled={!serviceName.trim()}>{t('billing.saveService')}</button></div>
      {services.length === 0 ? <div className="empty-state">{t('billing.noServices')}</div> : <ul className="compact-list">{services.map(s => <li key={s.id}><div className="list-row"><div className="list-row__main"><strong>{s.name}</strong><div className="list-row__meta">{s.code || t('billing.noCode')} | {formatMoneyMinor(s.defaultPriceMinor)}</div></div><span className={s.isActive ? 'badge' : 'badge badge--muted'}>{s.isActive ? t('billing.active') : t('common.inactive')}</span></div></li>)}</ul>}
    </section>}

    <section className="card">
      <div className="card__header"><div><h3>{t('billing.invoices')}</h3><p className="section-note">{t('billing.invoiceHint')}</p></div>{balance !== null && <div className="badge">{t('billing.balance')}: {formatMoneyMinor(balance)}</div>}</div>
      <div className="form-grid">
        <label>{t('billing.findPatient')}<input value={patientQuery} onChange={e=>setPatientQuery(e.target.value)} placeholder={t('billing.findPatientPh')} /></label>
        <label>{t('billing.patient')}<select value={patientId} onChange={e=>setPatientId(e.target.value)}><option value="">{t('billing.selectPatient')}</option>{patients.filter(p => { const q = patientQuery.trim().toLowerCase(); if (!q) return true; return (p.fullName + ' ' + p.patientNumber + ' ' + (p.phone || '')).toLowerCase().includes(q); }).map(p => <option key={p.id} value={p.id}>{p.fullName} ({p.patientNumber}){p.phone ? ' - ' + p.phone : ''}</option>)}</select></label>
        <label>{t('billing.discountMinor')}<input type="number" value={discountMinor} onChange={e=>setDiscountMinor(Number(e.target.value))} /><span className="section-note">{t('billing.discountHint')}</span></label>
        <label className="full-width">{t('billing.notes')}<input value={notes} onChange={e=>setNotes(e.target.value)} /></label>
      </div>
      <h4>{t('billing.addItem')}</h4>
      {items.map((it, idx) => <div className="form-grid" key={idx}>
        <label>{t('billing.description')}<input value={it.description} onChange={e=>{ const n=[...items]; n[idx]={...n[idx], description:e.target.value}; setItems(n); }} list="service-names" /></label>
        <label>{t('billing.qty')}<input type="number" min={1} value={it.quantity} onChange={e=>{ const n=[...items]; n[idx]={...n[idx], quantity:Number(e.target.value)}; setItems(n); }} /></label>
        <label>{t('billing.unitPrice')}<input type="number" min={0} value={it.unitPriceMinor} onChange={e=>{ const n=[...items]; n[idx]={...n[idx], unitPriceMinor:Number(e.target.value)}; setItems(n); }} /></label>
        <label>{t("billing.serviceName")}<select value={it.serviceId ?? ''} onChange={e=>{ const sid=e.target.value||null; const svc=services.find(s=>s.id===sid); const n=[...items]; n[idx]={...n[idx], serviceId:sid, description: svc?.name ?? n[idx].description, unitPriceMinor: svc?.defaultPriceMinor ?? n[idx].unitPriceMinor}; setItems(n); }}><option value="">{t('common.none')}</option>{services.filter(s=>s.isActive).map(s=><option key={s.id} value={s.id}>{s.name}</option>)}</select></label>
      </div>)}
      <datalist id="service-names">{services.map(s=><option key={s.id} value={s.name} />)}</datalist>
      <div className="actions"><button className="button button--secondary" onClick={()=>setItems([...items, emptyItem()])}>{t('billing.addItem')}</button><button className="button button--primary" onClick={() => void saveDraft()} disabled={!patientId || items.some(i=>!i.description.trim())}>{t('billing.saveDraft')}</button></div>

      {invoices.length === 0 ? <div className="empty-state">{t('billing.noInvoices')}</div> : <ul className="invoice-list">{invoices.map(inv => <li key={inv.id} className="invoice-card">
        <div className="invoice-card__head">
          <div className="invoice-card__id">
            <strong>{inv.invoiceNo ?? t('billing.print.draft')}</strong>
            <span className="muted">{inv.patientName} · {new Date(inv.createdAt).toLocaleDateString()}</span>
          </div>
          <span className={inv.status==='posted' ? 'badge badge--ok' : inv.status==='void' ? 'badge badge--danger' : 'badge badge--warn'}>{statusLabel(locale, inv.status)}</span>
        </div>
        <div className="invoice-card__chips">
          <span className="chip">{t('billing.total')}: {formatMoneyMinor(inv.totalMinor)}</span>
          <span className="chip">{t('billing.paid')}: {formatMoneyMinor(inv.paidMinor)}</span>
          <span className={inv.dueMinor > 0 ? 'chip chip--warn' : 'chip'}>{t('billing.due')}: {formatMoneyMinor(inv.dueMinor)}</span>
        </div>
        <div className="invoice-card__items">{inv.items.map((i) => i.description + ' x' + i.quantity).join(', ') || t('billing.noItems')}</div>
        <div className="invoice-card__actions">
          {inv.status === 'draft' && (voidFor === inv.id ? (
            <div className="inline-form invoice-card__void">
              <input className="input--narrow" aria-label={t('billing.voidReason')} placeholder={t('billing.voidReasonPh')} value={voidReason} onChange={e=>setVoidReason(e.target.value)} />
              <button className="button button--danger" onClick={()=>void voidDraft(inv.id)}>{t('billing.voidConfirm')}</button>
              <button className="button button--secondary" onClick={()=>{ setVoidFor(null); setVoidReason(''); }}>{t('billing.cancelVoid')}</button>
            </div>
          ) : (
            <>
              <button className="button button--primary" onClick={()=>void post(inv.id)}>{t('billing.post')}</button>
              <button className="button button--secondary" onClick={()=>{ setVoidFor(inv.id); setVoidReason(''); }}>{t('billing.void')}</button>
            </>
          ))}
          {inv.status === 'posted' && inv.dueMinor > 0 && <button className="button button--secondary" onClick={()=>takePayment(inv)}>{t('billing.takePayment')}</button>}
          {(inv.status === 'posted' || inv.status === 'void') && <button className="button" onClick={()=>printInvoice(inv)}>{t('billing.printInvoice')}</button>}
        </div>
        {inv.status === 'draft' && voidFor === inv.id && <p className="section-note">{t('billing.voidHint')}</p>}
      </li>)}</ul>}
    </section>

    <section className="card" id="billing-payment">
      <div className="card__header"><div><h3>{t('billing.payments')}</h3><p className="section-note">{t('billing.paymentHint')}</p><p className="section-note">{t('billing.patient')}: {selectedPatient ? `${selectedPatient.fullName} (${selectedPatient.patientNumber})` : t('billing.selectPatient')}</p></div></div>
      <div className="form-grid">
        <label>{t('billing.amountMinor')}<input id="payment-amount" type="number" min={1} value={payAmount} onChange={e=>setPayAmount(Number(e.target.value))} /><span className="section-note">{t('billing.amountHint')}</span></label>
        <label>{t('billing.method')}<select value={payMethod} onChange={e=>setPayMethod(e.target.value)}><option value="cash">{t('billing.method.cash')}</option><option value="bank">{t('billing.method.bank')}</option><option value="card">{t('billing.method.card')}</option><option value="other">{t('billing.method.other')}</option></select></label>
        <label>{t('billing.allocateToInvoice')}<select value={payInvoiceId} onChange={e=>{ const id = e.target.value; setPayInvoiceId(id); const inv = invoices.find(i => i.id === id); if (inv && inv.dueMinor > 0) setPayAmount(inv.dueMinor); }}><option value="">{t('billing.none')}</option>{invoices.filter(i=>i.status==='posted' && i.dueMinor>0 && (!patientId || i.patientId===patientId)).map(i=><option key={i.id} value={i.id}>{i.invoiceNo ?? i.id} | {t('billing.due')} {formatMoneyMinor(i.dueMinor)}</option>)}</select></label>
        <label className="full-width">{t('billing.notes')}<input value={payNotes} onChange={e=>setPayNotes(e.target.value)} /></label>
      </div>
      <div className="actions"><button className="button button--primary" onClick={() => void receivePayment()} disabled={!patientId || payAmount <= 0}>{t('billing.receivePayment')}</button></div>
      {payments.length === 0 ? <div className="empty-state">{t('billing.noPayments')}</div> : <ul className="compact-list">{payments.map(p => <li key={p.id}><div className="list-row"><div className="list-row__main"><strong>{p.receiptNo ?? p.id}</strong><div className="list-row__meta">{p.patientName} | {formatMoneyMinor(p.amountMinor)} | {methodLabel(locale, p.method)} | {statusLabel(locale, p.status)}</div></div><div className="list-row__actions"><button className="button button--secondary" onClick={()=>printReceipt(p)}>{t('billing.printReceipt')}</button></div></div></li>)}</ul>}
    </section>
  </div>;
}
