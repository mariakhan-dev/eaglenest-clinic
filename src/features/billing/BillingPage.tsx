import { useEffect, useState } from 'react';
import { translate, type Locale } from '../../lib/i18n';
import { hasPermission, PERMISSIONS, type InvoiceDto, type PatientDto, type PaymentDto, type ServiceDto, type SessionUser } from '../../lib/contracts';
import { invokeCommand } from '../../lib/invoke';
import { AppCommandError } from '../../lib/errors';
import { ErrorNotice } from '../../components/ErrorNotice';
import { formatMoneyMinor } from '../../lib/format';
import type { ClinicProfile, InvoicePrintSettingsDto } from '../../lib/contracts';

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
  const [notes, setNotes] = useState('');
  const [discountMinor, setDiscountMinor] = useState(0);
  const [items, setItems] = useState([emptyItem()]);
  const [balance, setBalance] = useState<number | null>(null);
  const [serviceName, setServiceName] = useState(''); const [serviceCategory, setServiceCategory] = useState('consultation'); const [serviceCode, setServiceCode] = useState(''); const [servicePrice, setServicePrice] = useState(0);
  const [payAmount, setPayAmount] = useState(0); const [payMethod, setPayMethod] = useState('cash'); const [payNotes, setPayNotes] = useState(''); const [payInvoiceId, setPayInvoiceId] = useState('');
  const [voidReason, setVoidReason] = useState('');
  const [error, setError] = useState<AppCommandError | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [clinic, setClinic] = useState<ClinicProfile | null>(null);
  const [printSettings, setPrintSettings] = useState<InvoicePrintSettingsDto | null>(null);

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
    try {
      await invokeCommand<ServiceDto>('upsert_service', { input: { name: serviceName, category: serviceCategory, code: serviceCode, defaultPriceMinor: servicePrice, isActive: true } });
      setServiceName(''); setServiceCode(''); setServicePrice(0);
      setNotice(t('billing.serviceSaved')); await load(patientId || undefined);
    } catch (e) { setError(AppCommandError.from(e)); }
  }
  async function saveDraft() {
    try {
      await invokeCommand<InvoiceDto>('save_invoice_draft', { request: { patientId, notes, discountMinor, items } });
      setNotes(''); setDiscountMinor(0); setItems([emptyItem()]);
      setNotice(t('billing.saved')); await load(patientId || undefined);
    } catch (e) { setError(AppCommandError.from(e)); }
  }
  async function post(id: string) {
    try { await invokeCommand<InvoiceDto>('post_invoice', { request: { invoiceId: id } }); setNotice(t('billing.posted')); await load(patientId || undefined); }
    catch (e) { setError(AppCommandError.from(e)); }
  }
  async function voidDraft(id: string) {
    try { await invokeCommand('void_invoice_draft', { request: { invoiceId: id, reason: voidReason || 'Voided by user' } }); setVoidReason(''); setNotice(t('billing.voided')); await load(patientId || undefined); }
    catch (e) { setError(AppCommandError.from(e)); }
  }
  async function receivePayment() {
    try {
      const payment = await invokeCommand<PaymentDto>('receive_payment', { request: { patientId, amountMinor: payAmount, method: payMethod, notes: payNotes, invoiceId: payInvoiceId || null } });
      setPayAmount(0); setPayNotes(''); setPayInvoiceId('');
      setNotice(t('billing.paymentReceived')); await load(patientId || undefined);
      printReceipt(payment);
    } catch (e) { setError(AppCommandError.from(e)); }
  }

  function printInvoice(inv: InvoiceDto) {
    const win = window.open('', '_blank', 'width=900,height=900');
    if (!win) return;
    const paper = printSettings?.invoice.paper ?? 'A4';
    const margin = printSettings?.invoice.marginMm ?? '12';
    const footer = printSettings?.invoice.footer ?? '';
    const clinicName = clinic?.name || 'EagleNest Clinic';
    const clinicMeta = [clinic?.phone, clinic?.address, clinic?.registrationText].filter(Boolean).join(' | ');
    const date = new Date(inv.postedAt ?? inv.createdAt).toLocaleString();
    const rows = inv.items.map(i => '<tr><td>' + i.description + '</td><td>' + i.quantity + '</td><td>' + formatMoneyMinor(i.unitPriceMinor) + '</td><td>' + formatMoneyMinor(i.lineTotalMinor) + '</td></tr>').join('');
    const html = '<!doctype html><html><head><meta charset="utf-8"><title>Invoice</title>'
      + '<style>body{font-family:Arial,sans-serif;margin:' + margin + 'mm;color:#111;} h1{margin:0;font-size:22px;} .muted{color:#555;font-size:12px;} table{width:100%;margin-top:12px;border-collapse:collapse;} th,td{padding:8px;border-bottom:1px solid #ddd;text-align:left;} th{background:#f5f5f5;} .totals{margin-top:12px;max-width:320px;margin-left:auto;} .totals div{display:flex;justify-content:space-between;padding:4px 0;} .total{font-size:18px;font-weight:700;} .footer{margin-top:18px;font-size:11px;color:#555;} @media print{@page{size:' + paper + ';margin:' + margin + 'mm;}}</style></head><body>'
      + '<h1>' + clinicName + '</h1><div class="muted">' + clinicMeta + '</div>'
      + '<h2>Invoice ' + (inv.invoiceNo ?? 'DRAFT') + '</h2>'
      + '<div class="muted">Date: ' + date + ' | Patient: ' + inv.patientName + ' (' + inv.patientNumber + ') | Status: ' + inv.status + '</div>'
      + '<table><thead><tr><th>Description</th><th>Qty</th><th>Unit</th><th>Line total</th></tr></thead><tbody>' + rows + '</tbody></table>'
      + '<div class="totals"><div><span>Subtotal</span><span>' + formatMoneyMinor(inv.subtotalMinor) + '</span></div><div><span>Discount</span><span>' + formatMoneyMinor(inv.discountMinor) + '</span></div><div class="total"><span>Total</span><span>' + formatMoneyMinor(inv.totalMinor) + '</span></div><div><span>Paid</span><span>' + formatMoneyMinor(inv.paidMinor) + '</span></div><div><span>Due</span><span>' + formatMoneyMinor(inv.dueMinor) + '</span></div></div>'
      + (inv.notes ? '<p><strong>Notes:</strong> ' + inv.notes + '</p>' : '')
      + (footer ? '<div class="footer">' + footer + '</div>' : '')
      + '<div class="footer muted">Printed from local record. ' + new Date().toLocaleString() + '</div>'
      + '</body></html>';
    win.document.write(html); win.document.close(); win.focus(); setTimeout(() => { win.print(); win.close(); }, 300);
  }

  function printReceipt(payment: PaymentDto) {
    const win = window.open('', '_blank', 'width=700,height=800');
    if (!win) return;
    const paper = printSettings?.receipt.paper ?? 'A5';
    const margin = printSettings?.receipt.marginMm ?? '10';
    const footer = printSettings?.receipt.footer ?? '';
    const clinicName = clinic?.name || 'EagleNest Clinic';
    const clinicMeta = [clinic?.phone, clinic?.address, clinic?.registrationText].filter(Boolean).join(' | ');
    const date = new Date(payment.receivedAt).toLocaleString();
    const html = '<!doctype html><html><head><meta charset="utf-8"><title>Receipt</title>'
      + '<style>body{font-family:Arial,sans-serif;margin:' + margin + 'mm;color:#111;} h1{margin:0;font-size:20px;} .muted{color:#555;font-size:12px;} table{width:100%;margin-top:12px;border-collapse:collapse;} td{padding:6px;border-bottom:1px solid #ddd;} .total{font-size:18px;font-weight:700;} .footer{margin-top:18px;font-size:11px;color:#555;} @media print{@page{size:' + paper + ';margin:' + margin + 'mm;}}</style></head><body>'
      + '<h1>' + clinicName + '</h1><div class="muted">' + clinicMeta + '</div>'
      + '<h2>Payment Receipt</h2>'
      + '<table>'
      + '<tr><td>Receipt</td><td>' + (payment.receiptNo ?? payment.id) + '</td></tr>'
      + '<tr><td>Date</td><td>' + date + '</td></tr>'
      + '<tr><td>Patient</td><td>' + payment.patientName + ' (' + payment.patientNumber + ')</td></tr>'
      + '<tr><td>Method</td><td>' + payment.method + '</td></tr>'
      + '<tr><td>Amount</td><td class="total">' + formatMoneyMinor(payment.amountMinor) + '</td></tr>'
      + '<tr><td>Notes</td><td>' + (payment.notes || '-') + '</td></tr>'
      + '</table>'
      + (footer ? '<div class="footer">' + footer + '</div>' : '')
      + '<div class="footer muted">Printed from local record. ' + new Date().toLocaleString() + '</div>'
      + '</body></html>';
    win.document.write(html); win.document.close(); win.focus(); setTimeout(() => { win.print(); win.close(); }, 300);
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
    {notice && <p className="notice">{notice}</p> }
    {canServices && <section className="card"><h3>{t('billing.services')}</h3>
      <div className="form-grid">
        <label>{t('billing.serviceName')}<input value={serviceName} onChange={e=>setServiceName(e.target.value)} /></label>
        <label>{t('billing.category')}<input value={serviceCategory} onChange={e=>setServiceCategory(e.target.value)} /></label>
        <label>{t('billing.code')}<input value={serviceCode} onChange={e=>setServiceCode(e.target.value)} /></label>
        <label>{t('billing.priceMinor')}<input type="number" value={servicePrice} onChange={e=>setServicePrice(Number(e.target.value))} /></label>
      </div>
      <div className="actions"><button className="button button--primary" onClick={() => void saveService()} disabled={!serviceName.trim()}>{t('billing.saveService')}</button></div>
      <ul className="compact-list">{services.map(s => <li key={s.id}><strong>{s.name}</strong> <span className="muted">{s.code} ? {formatMoneyMinor(s.defaultPriceMinor)} ? {s.isActive ? t('billing.active') : t('common.inactive')}</span></li>)}</ul>
    </section>}

    <section className="card"><h3>{t('billing.invoices')}</h3>
      <div className="form-grid">
        <label>{t('billing.patient')}<select value={patientId} onChange={e=>setPatientId(e.target.value)}><option value="">{t('billing.selectPatient')}</option>{patients.map(p => <option key={p.id} value={p.id}>{p.fullName} ({p.patientNumber})</option>)}</select></label>
        <label>{t('billing.discountMinor')}<input type="number" value={discountMinor} onChange={e=>setDiscountMinor(Number(e.target.value))} /></label>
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
      {balance !== null && <p><strong>{t('billing.balance')}:</strong> {formatMoneyMinor(balance)}</p>}
      {invoices.length === 0 ? <p className="muted">{t('billing.noInvoices')}</p> : <ul className="compact-list">{invoices.map(inv => <li key={inv.id}>
        <strong>{inv.invoiceNo ?? 'DRAFT'}</strong> ? {inv.patientName} ? {t('billing.status')}: {inv.status} ? {t('billing.total')}: {formatMoneyMinor(inv.totalMinor)} ? {t('billing.paid')}: {formatMoneyMinor(inv.paidMinor)} ? {t('billing.due')}: {formatMoneyMinor(inv.dueMinor)}
        <div className="muted">{inv.items.map((i) => `${i.description} x${i.quantity}`).join(', ')}</div>
        <div className="actions">
          {inv.status === 'draft' && <><button className="button button--secondary" onClick={()=>void post(inv.id)}>{t('billing.post')}</button><input className="input--narrow" placeholder={t('billing.voidReason')} value={voidReason} onChange={e=>setVoidReason(e.target.value)} /><button className="button button--danger" onClick={()=>void voidDraft(inv.id)}>{t('billing.void')}</button></>}
          {(inv.status === 'posted' || inv.status === 'void') && <button className="button button--secondary" onClick={()=>printInvoice(inv)}>{t('billing.printInvoice')}</button>}
        </div>
      </li>)}</ul>}
    </section>

    <section className="card"><h3>{t('billing.payments')}</h3>
      <div className="form-grid">
        <label>{t('billing.amountMinor')}<input type="number" min={1} value={payAmount} onChange={e=>setPayAmount(Number(e.target.value))} /></label>
        <label>{t('billing.method')}<select value={payMethod} onChange={e=>setPayMethod(e.target.value)}><option value="cash">Cash</option><option value="bank">Bank</option><option value="card">Card</option><option value="other">Other</option></select></label>
        <label>{t('billing.allocateToInvoice')}<select value={payInvoiceId} onChange={e=>setPayInvoiceId(e.target.value)}><option value="">{t('billing.none')}</option>{invoices.filter(i=>i.status==='posted' && i.dueMinor>0 && (!patientId || i.patientId===patientId)).map(i=><option key={i.id} value={i.id}>{i.invoiceNo ?? i.id} ? due {i.dueMinor}</option>)}</select></label>
        <label className="full-width">{t('billing.notes')}<input value={payNotes} onChange={e=>setPayNotes(e.target.value)} /></label>
      </div>
      <div className="actions"><button className="button button--primary" onClick={() => void receivePayment()} disabled={!patientId || payAmount <= 0}>{t('billing.receive')}</button></div>
      {payments.length === 0 ? <p className="muted">{t('billing.noPayments')}</p> : <ul className="compact-list">{payments.map(p => <li key={p.id}><strong>{p.receiptNo ?? p.id}</strong> ? {p.patientName} ? {formatMoneyMinor(p.amountMinor)} ? {p.method} ? {p.status} <button className="button button--secondary" style={{marginInlineStart:8}} onClick={()=>printReceipt(p)}>{t('billing.printReceipt')}</button></li>)}</ul>}
    </section>
  </div>;
}
