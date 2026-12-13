import { useEffect, useState } from 'react';
import { translate, type Locale } from '../../lib/i18n';
import { statusLabel } from '../../lib/labels';
import { hasPermission, PERMISSIONS, type CommunicationLogDto, type PreparedMessageDto, type ReminderQueueDto, type SessionUser, type WhatsappTemplateDto } from '../../lib/contracts';
import { invokeCommand } from '../../lib/invoke';
import { AppCommandError } from '../../lib/errors';
import { ErrorNotice } from '../../components/ErrorNotice';

type Props = { sessionUser: SessionUser; locale: Locale };
export function RemindersPage({ sessionUser, locale }: Props) {
  const t = (k: any) => translate(locale, k);
  const canManage = hasPermission(sessionUser, PERMISSIONS.remindersManage);
  const canTemplates = hasPermission(sessionUser, PERMISSIONS.templatesManage);
  const [reminders, setReminders] = useState<ReminderQueueDto[]>([]);
  const [templates, setTemplates] = useState<WhatsappTemplateDto[]>([]);
  const [log, setLog] = useState<CommunicationLogDto[]>([]);
  const [prepared, setPrepared] = useState<PreparedMessageDto | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [error, setError] = useState<AppCommandError | null>(null);
  const [manualPhone, setManualPhone] = useState('');
  const [manualMessage, setManualMessage] = useState('');
  const [busy, setBusy] = useState(false);
  const [tplName, setTplName] = useState(''); const [tplPurpose, setTplPurpose] = useState('appointment_reminder'); const [tplLang, setTplLang] = useState('en'); const [tplBody, setTplBody] = useState('Hello {{patientName}}, this is {{clinicName}}.');

  async function load() {
    setError(null);
    const [r, tpl, l] = await Promise.all([
      canManage ? invokeCommand<ReminderQueueDto[]>('list_reminders_v2', { status: null }) : Promise.resolve([]),
      canManage ? invokeCommand<WhatsappTemplateDto[]>('list_whatsapp_templates', undefined) : Promise.resolve([]),
      canManage ? invokeCommand<CommunicationLogDto[]>('list_communication_log', undefined) : Promise.resolve([]),
    ]);
    setReminders(r); setTemplates(tpl); setLog(l);
  }
  useEffect(() => { void load().catch((e) => setError(AppCommandError.from(e))); }, []);

  async function prepare(reminderId: string) {
    setBusy(true); setError(null);
    try {
      const p = await invokeCommand<PreparedMessageDto>('prepare_reminder_message', { request: { reminderId, templateId: null } });
      setPrepared(p);
      setManualPhone(p.phone || '');
      setManualMessage(p.message || '');
      setNotice(t('reminders.prepared'));
      await load();
    } catch (e) { setError(AppCommandError.from(e)); }
    finally { setBusy(false); }
  }
  async function openWhatsApp() {
    if (!prepared) return;
    setBusy(true); setError(null);
    try {
      await invokeCommand('open_whatsapp_url', { request: { url: prepared.waUrl, reminderId: prepared.reminderId, patientId: prepared.patientId, templateId: prepared.templateId, phone: prepared.phone, renderedMessage: prepared.message } });
      setNotice(t('reminders.opened')); await load();
    } catch (e) { setError(AppCommandError.from(e)); }
    finally { setBusy(false); }
  }
  async function mark(status: string) {
    if (!prepared) return;
    setBusy(true); setError(null);
    try {
      await invokeCommand('mark_communication', { request: { reminderId: prepared.reminderId, patientId: prepared.patientId, templateId: prepared.templateId, phone: prepared.phone, renderedMessage: prepared.message, status, reason: '' } });
      setNotice(t('reminders.marked')); await load();
    } catch (e) { setError(AppCommandError.from(e)); }
    finally { setBusy(false); }
  }
  async function copyMsg() {
    if (!prepared) return;
    try { await navigator.clipboard.writeText(prepared.message); setNotice(t('reminders.copied')); }
    catch { setError(new AppCommandError({ schemaVersion:1, code:'COPY_FAILED', message:'Could not copy message. Please copy it manually.', retryable:false, correlationId:'ui-reminders' })); }
  }
  async function saveTemplate() {
    try { await invokeCommand('upsert_whatsapp_template', { request: { name: tplName, purpose: tplPurpose, language: tplLang, body: tplBody, isActive: true, isDefault: true } }); setTplName(''); setNotice(t('reminders.templateSaved')); await load(); }
    catch (e) { setError(AppCommandError.from(e)); }
  }

  function buildWaUrl(phone: string, message: string): string {
    const digits = (phone || '').replace(/\D/g, '');
    let normalized = digits;
    if (normalized.startsWith('00')) normalized = normalized.slice(2);
    else if (normalized.startsWith('0')) normalized = '92' + normalized.slice(1);
    return 'https://wa.me/' + normalized + '?text=' + encodeURIComponent(message);
  }
  async function openManualWhatsApp() {
    const phone = manualPhone.trim();
    const message = manualMessage.trim();
    if (!phone) { setError(new AppCommandError({ schemaVersion:1, code:'VALIDATION_FAILED', message:'Enter a WhatsApp phone number.', retryable:false, correlationId:'ui-reminders' })); return; }
    if (!message) { setError(new AppCommandError({ schemaVersion:1, code:'VALIDATION_FAILED', message:'Enter a message first.', retryable:false, correlationId:'ui-reminders' })); return; }
    const url = buildWaUrl(phone, message);
    setBusy(true); setError(null);
    try {
      await invokeCommand('open_whatsapp_url', { request: { url, reminderId: null, patientId: null, templateId: null, phone, renderedMessage: message } });
      setNotice(t('reminders.opened'));
      await load();
    } catch (e) { setError(AppCommandError.from(e)); }
    finally { setBusy(false); }
  }

  return <div className="page page--wide">
    <header className="page__header">
      <div>
        <p className="eyebrow">{translate(locale, 'app.name')}</p>
        <h1>{t('reminders.title')}</h1>
        <p className="page__lede">{t('reminders.subtitle')}</p>
      </div>
    </header>
    {error && <ErrorNotice error={error} locale={locale} onRetry={() => void load()} />}
    {notice && <div className="notice notice--success">{notice}</div>}

    <section className="card">
      <div className="card__header"><div><h3>{t('reminders.queue')}</h3><p className="section-note">{t('reminders.subtitle')}</p></div></div>
      {reminders.length === 0 ? <div className="empty-state">{t('reminders.noReminders')}</div> : <ul className="compact-list">{reminders.map(r => <li key={r.id}>
        <div className="list-row">
          <div className="list-row__main">
            <strong>{r.patientName}</strong>
            <div className="list-row__meta">{r.patientNumber} | {new Date(r.dueAt).toLocaleString()} | {t('reminders.status')}: {statusLabel(locale, r.status)}</div>
            <div className="list-row__meta">{t('reminders.phone')}: {r.phone || t('reminders.noPhone')} {r.whatsappOptOut ? <span className="badge badge--warn" style={{marginInlineStart:8}}>{t('reminders.optedOut')}</span> : null}</div>
            {!r.phone && <div className="list-row__meta muted">{t('reminders.needPhone')}</div>}
          </div>
          <div className="list-row__actions"><button type="button" className="button button--primary" disabled={busy || !r.phone || r.whatsappOptOut} onClick={() => void prepare(r.id)}>{t('reminders.prepare')}</button></div>
        </div>
      </li>)}</ul>}
    </section>

    {prepared && <section className="card">
      <div className="card__header"><div><h3>{t('reminders.preview')}</h3><p className="section-note">{t('reminders.previewHint')}</p></div></div>
      <div className="form-grid">
        <label>{t('reminders.patient')}<input readOnly value={prepared.patientName} /></label>
        <label>{t('reminders.phone')}<input value={prepared.phone} onChange={e=>setPrepared({ ...prepared, phone: e.target.value, waUrl: buildWaUrl(e.target.value, prepared.message) })} /></label>
        <label className="full-width">{t('reminders.manualMessage')}<textarea rows={5} value={prepared.message} onChange={e=>setPrepared({ ...prepared, message: e.target.value, waUrl: buildWaUrl(prepared.phone, e.target.value) })} /></label>
      </div>
      <p className="section-note">{t('reminders.link')}: <span className="mono" style={{wordBreak:'break-all'}}>{prepared.waUrl}</span></p>
      <div className="actions">
        <button className="button button--primary" disabled={busy} onClick={() => void openWhatsApp()}>{t('reminders.openWhatsApp')}</button>
        <button className="button button--secondary" disabled={busy} onClick={() => void copyMsg()}>{t('reminders.copy')}</button>
      </div>
      <div className="actions">
        <button className="button button--secondary" disabled={busy} onClick={() => void mark('manually_sent')}>{t('reminders.markSent')}</button>
        <button className="button button--secondary" disabled={busy} onClick={() => void mark('skipped')}>{t('reminders.markSkipped')}</button>
        <button className="button button--danger" disabled={busy} onClick={() => void mark('failed')}>{t('reminders.markFailed')}</button>
      </div>
    </section>}

    <section className="card">
      <div className="card__header"><div><h3>{t('reminders.manualTitle')}</h3><p className="section-note">{t('reminders.manualHint')}</p></div></div>
      <div className="form-grid">
        <label>{t('reminders.manualNumber')}<input value={manualPhone} onChange={e=>setManualPhone(e.target.value)} placeholder="03001234567" /></label>
        <label className="full-width">{t('reminders.manualMessage')}<textarea rows={4} value={manualMessage} onChange={e=>setManualMessage(e.target.value)} placeholder={t('reminders.manualMessage')} /></label>
      </div>
      <p className="section-note">{t('reminders.manualTip')}</p>
      <div className="actions"><button type="button" className="button button--secondary" disabled={busy} onClick={() => void openManualWhatsApp()}>{t('reminders.manualOpen')}</button></div>
    </section>

    {canTemplates && <section className="card">
      <div className="card__header"><div><h3>{t('reminders.templates')}</h3><p className="section-note">{t('reminders.templatesHint')}</p></div></div>
      <div className="form-grid">
        <label>{t('reminders.templateName')}<input value={tplName} onChange={e=>setTplName(e.target.value)} placeholder={t('reminders.templateNamePh')} /></label>
        <label>{t('reminders.purpose')}<select value={tplPurpose} onChange={e=>setTplPurpose(e.target.value)}><option value="appointment_reminder">appointment_reminder</option><option value="follow_up">follow_up</option></select></label>
        <label>{t('reminders.language')}<select value={tplLang} onChange={e=>setTplLang(e.target.value)}><option value="en">en</option><option value="ur">ur</option></select></label>
        <label className="full-width">{t('reminders.body')}<textarea rows={4} value={tplBody} onChange={e=>setTplBody(e.target.value)} /></label>
      </div>
      <p className="section-note">Variables: {'{{patientName}} {{clinicName}} {{clinicPhone}} {{appointmentDate}} {{appointmentTime}} {{followUpDate}}'}</p>
      <div className="actions"><button className="button button--primary" onClick={() => void saveTemplate()} disabled={!tplName.trim() || !tplBody.trim()}>{t('reminders.saveTemplate')}</button></div>
      {templates.length === 0 ? <div className="empty-state">{t('reminders.noTemplates')}</div> : <ul className="compact-list">{templates.map(tp => <li key={tp.id}><div className="list-row"><div className="list-row__main"><strong>{tp.name}</strong><div className="list-row__meta">{tp.purpose} | {tp.language}</div></div><span className={tp.isActive ? 'badge' : 'badge badge--muted'}>{tp.isActive ? t('common.activeLabel') : t('common.inactiveLabel')}</span></div></li>)}</ul>}
    </section>}

    <section className="card">
      <div className="card__header"><div><h3>{t('reminders.log')}</h3><p className="section-note">{t('reminders.logHint')}</p></div></div>
      {log.length === 0 ? <div className="empty-state">{t('reminders.noLog')}</div> : <ul className="compact-list">{log.map(l => <li key={l.id}><div className="list-row"><div className="list-row__main"><strong>{statusLabel(locale, l.status)}</strong><div className="list-row__meta">{l.phone || '-'} | {new Date(l.createdAt).toLocaleString()}{l.reason ? (' | ' + l.reason) : ''}</div></div></div></li>)}</ul>}
    </section>
  </div>;
}
