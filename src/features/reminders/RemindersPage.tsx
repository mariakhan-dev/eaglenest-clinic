import { useEffect, useState } from 'react';
import { translate, type Locale } from '../../lib/i18n';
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
    try { const p = await invokeCommand<PreparedMessageDto>('prepare_reminder_message', { request: { reminderId, templateId: null } }); setPrepared(p); setNotice(t('reminders.prepared')); await load(); }
    catch (e) { setError(AppCommandError.from(e)); }
  }
  async function openWhatsApp() {
    if (!prepared) return;
    try {
      await invokeCommand('open_whatsapp_url', { request: { url: prepared.waUrl, reminderId: prepared.reminderId, patientId: prepared.patientId, templateId: prepared.templateId, phone: prepared.phone, renderedMessage: prepared.message } });
      setNotice(t('reminders.opened')); await load();
    } catch (e) { setError(AppCommandError.from(e)); }
  }
  async function mark(status: string) {
    if (!prepared) return;
    try { await invokeCommand('mark_communication', { request: { reminderId: prepared.reminderId, patientId: prepared.patientId, templateId: prepared.templateId, phone: prepared.phone, renderedMessage: prepared.message, status, reason: '' } }); setNotice(t('reminders.marked')); await load(); }
    catch (e) { setError(AppCommandError.from(e)); }
  }
  async function copyMsg() { if (!prepared) return; await navigator.clipboard.writeText(prepared.message); setNotice(t('reminders.copied')); }
  async function saveTemplate() {
    try { await invokeCommand('upsert_whatsapp_template', { request: { name: tplName, purpose: tplPurpose, language: tplLang, body: tplBody, isActive: true, isDefault: true } }); setTplName(''); setNotice(t('reminders.templateSaved')); await load(); }
    catch (e) { setError(AppCommandError.from(e)); }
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

    <section className="card"><h3>{t('reminders.queue')}</h3>
      {reminders.length === 0 ? <p className="muted">{t('reminders.noReminders')}</p> : <ul className="compact-list">{reminders.map(r => <li key={r.id}>
        <strong>{r.patientName}</strong> ({r.patientNumber}) ? {r.dueAt} ? {t('reminders.status')}: {r.status}
        <div className="muted">{r.phone || t('reminders.noPhone')} {r.whatsappOptOut ? (' ? ' + t('reminders.optedOut')) : ''}</div>
        <div className="actions"><button className="button button--primary" disabled={!r.phone || r.whatsappOptOut} onClick={() => void prepare(r.id)}>{t('reminders.prepare')}</button></div>
      </li>)}</ul>}
    </section>

    {prepared && <section className="card"><h3>{t('reminders.preview')}</h3>
      <p><strong>{prepared.patientName}</strong> ? {t('reminders.phone')}: {prepared.phone}</p>
      <textarea rows={5} readOnly value={prepared.message} style={{width:'100%'}} />
      <p className="muted">Link: {prepared.waUrl}</p>
      <div className="actions">
        <button className="button button--primary" onClick={() => void openWhatsApp()}>{t('reminders.openWhatsApp')}</button>
        <button onClick={() => void mark('manually_sent')}>{t('reminders.markSent')}</button>
        <button onClick={() => void mark('skipped')}>{t('reminders.markSkipped')}</button>
        <button className="button button--danger" onClick={() => void mark('failed')}>{t('reminders.markFailed')}</button>
        <button onClick={() => void copyMsg()}>{t('reminders.copy')}</button>
      </div>
      <p className="muted">{t('reminders.subtitle')}</p>
    </section>}

    {canTemplates && <section className="card"><h3>{t('reminders.templates')}</h3>
      <div className="form-grid">
        <label>{t('reminders.templateName')}<input value={tplName} onChange={e=>setTplName(e.target.value)} /></label>
        <label>{t('reminders.purpose')}<select value={tplPurpose} onChange={e=>setTplPurpose(e.target.value)}><option value="appointment_reminder">appointment_reminder</option><option value="follow_up">follow_up</option></select></label>
        <label>{t('reminders.language')}<select value={tplLang} onChange={e=>setTplLang(e.target.value)}><option value="en">en</option><option value="ur">ur</option></select></label>
        <label className="full-width">{t('reminders.body')}<textarea rows={4} value={tplBody} onChange={e=>setTplBody(e.target.value)} /></label>
      </div>
      <p className="muted">Variables: {'{{patientName}} {{clinicName}} {{clinicPhone}} {{appointmentDate}} {{appointmentTime}} {{followUpDate}}'}</p>
      <div className="actions"><button className="button button--primary" onClick={() => void saveTemplate()} disabled={!tplName.trim() || !tplBody.trim()}>{t('reminders.saveTemplate')}</button></div>
      <ul className="compact-list">{templates.map(tp => <li key={tp.id}><strong>{tp.name}</strong> ? {tp.purpose} ? {tp.language} ? {tp.isActive ? 'active' : 'inactive'}</li>)}</ul>
    </section>}

    <section className="card"><h3>{t('reminders.log')}</h3>
      {log.length === 0 ? <p className="muted">{t('reminders.noLog')}</p> : <ul className="compact-list">{log.map(l => <li key={l.id}><strong>{l.status}</strong> ? {l.phone} ? {l.createdAt}{l.reason ? (' ? ' + l.reason) : ''}</li>)}</ul>}
    </section>
  </div>;
}
