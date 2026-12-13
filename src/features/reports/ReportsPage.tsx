import { useEffect, useMemo, useState } from 'react';
import { ErrorNotice } from '../../components/ErrorNotice';
import type { Locale } from '../../lib/i18n';
import { translate } from '../../lib/i18n';
import { invokeCommand } from '../../lib/invoke';
import { AppCommandError } from '../../lib/errors';
import { formatMoneyMinor } from '../../lib/format';
import { statusLabel } from '../../lib/labels';
import type { InvoicePrintSettingsDto, ReportExportDto, ReportRowDto, ReportsSummaryDto, SessionUser } from '../../lib/contracts';
import { hasPermission } from '../../lib/contracts';

type Props = { sessionUser: SessionUser; locale: Locale };
type Kind = 'appointments' | 'invoices' | 'payments' | 'expenses';

function todayIso(): string {
  const d = new Date();
  const pad = (n: number) => String(n).padStart(2, '0');
  return d.getFullYear() + '-' + pad(d.getMonth() + 1) + '-' + pad(d.getDate());
}
function daysAgoIso(days: number): string {
  const d = new Date();
  d.setDate(d.getDate() - days);
  const pad = (n: number) => String(n).padStart(2, '0');
  return d.getFullYear() + '-' + pad(d.getMonth() + 1) + '-' + pad(d.getDate());
}
function monthStartIso(): string {
  const d = new Date();
  const pad = (n: number) => String(n).padStart(2, '0');
  return d.getFullYear() + '-' + pad(d.getMonth() + 1) + '-01';
}

export function ReportsPage({ sessionUser, locale }: Props) {
  const t = (k: Parameters<typeof translate>[1]) => translate(locale, k);
  const canExport = hasPermission(sessionUser, 'reports.export');
  const canFinance = hasPermission(sessionUser, 'reports.finance');
  const [from, setFrom] = useState(daysAgoIso(30));
  const [to, setTo] = useState(todayIso());
  const [kind, setKind] = useState<Kind>('appointments');
  const [summary, setSummary] = useState<ReportsSummaryDto | null>(null);
  const [rows, setRows] = useState<ReportRowDto[]>([]);
  const [printSettings, setPrintSettings] = useState<InvoicePrintSettingsDto | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<AppCommandError | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const kinds: { key: Kind; label: string; finance?: boolean }[] = useMemo(() => [
    { key: 'appointments', label: t('reports.kind.appointments') },
    { key: 'invoices', label: t('reports.kind.invoices'), finance: true },
    { key: 'payments', label: t('reports.kind.payments'), finance: true },
    { key: 'expenses', label: t('reports.kind.expenses'), finance: true },
  ], [locale]);

  async function load(rangeFrom = from, rangeTo = to) {
    setLoading(true); setError(null);
    try {
      const [s, ps] = await Promise.all([
        invokeCommand<ReportsSummaryDto>('get_reports_summary', { from: rangeFrom, to: rangeTo }),
        invokeCommand<InvoicePrintSettingsDto>('get_print_settings').catch(() => null),
      ]);
      setSummary(s); setPrintSettings(ps);
      const safeKind = (kinds.find(k => k.key === kind && (!k.finance || s.finance))?.key) ?? 'appointments';
      if (safeKind !== kind) setKind(safeKind);
      const r = await invokeCommand<ReportRowDto[]>('list_report_rows', { kind: safeKind, from: rangeFrom, to: rangeTo });
      setRows(r);
    } catch (e) { setError(AppCommandError.from(e)); }
    finally { setLoading(false); }
  }

  function applyRange(nextFrom: string, nextTo: string) {
    setFrom(nextFrom);
    setTo(nextTo);
    void load(nextFrom, nextTo);
  }

  async function loadRows(nextKind: Kind) {
    setKind(nextKind); setError(null);
    try { setRows(await invokeCommand<ReportRowDto[]>('list_report_rows', { kind: nextKind, from, to })); }
    catch (e) { setError(AppCommandError.from(e)); }
  }

  useEffect(() => { void load(); }, []);

  async function exportCsv() {
    setError(null); setNotice(null);
    try {
      const result = await invokeCommand<ReportExportDto>('export_report_csv', { kind, from, to });
      const blob = new Blob([result.csv], { type: 'text/csv;charset=utf-8;' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url; a.download = result.filename; a.click();
      URL.revokeObjectURL(url);
      setNotice(t('reports.exported'));
    } catch (e) { setError(AppCommandError.from(e)); }
  }

  function printReport() {
    const el = document.getElementById('report-print-area');
    if (!el) return;
    const win = window.open('', '_blank', 'width=1000,height=800');
    if (!win) return;
    const paper = printSettings?.invoice.paper ?? 'A4';
    const margin = printSettings?.invoice.marginMm ?? '12';
    const html = '<!doctype html><html><head><meta charset="utf-8"><title>' + t('reports.title') + '</title>'
      + '<style>body{font-family:Arial,sans-serif;margin:' + margin + 'mm;color:#111;} h1{margin:0 0 4px;font-size:20px;} .muted{color:#555;font-size:12px;} table{width:100%;border-collapse:collapse;margin-top:12px;font-size:12px;} th,td{border:1px solid #ccc;padding:6px;text-align:left;vertical-align:top;} .kpis{display:flex;flex-wrap:wrap;gap:10px;margin:12px 0;} .kpi{border:1px solid #ddd;padding:8px 10px;min-width:140px;} .kpi strong{display:block;font-size:16px;} @media print{@page{size:' + paper + ';margin:' + margin + 'mm;}}</style>'
      + '</head><body>' + el.innerHTML + '</body></html>';
    win.document.write(html); win.document.close(); win.focus(); setTimeout(() => { win.print(); win.close(); }, 300);
  }

  const finance = summary?.finance ?? null;

  return <div className="page page--wide">
    <header className="page__header">
      <div>
        <p className="eyebrow">{translate(locale, 'app.name')}</p>
        <h1>{t('reports.title')}</h1>
        <p className="page__lede">{t('reports.subtitle')}</p>
      </div>
    </header>

    {error && <ErrorNotice error={error} locale={locale} onRetry={() => void load()} />}
    {notice && <div className="notice notice--success">{notice}</div>}

    <section className="card">
      <div className="card__header">
        <div>
          <h3>{t('reports.filters')}</h3>
          <p className="section-note">{t('reports.filtersHint')}</p>
        </div>
        <div className="actions">
          <button className="button button--primary" onClick={() => void load()} disabled={loading}>{t('reports.refresh')}</button>
          {canExport && <button className="button button--secondary" onClick={() => void exportCsv()} disabled={loading}>{t('reports.exportCsv')}</button>}
          <button className="button button--secondary" onClick={printReport} disabled={loading || !summary}>{t('reports.print')}</button>
        </div>
      </div>
      <div className="form-grid">
        <label>{t('reports.from')}<input type="date" value={from} onChange={e => setFrom(e.target.value)} /></label>
        <label>{t('reports.to')}<input type="date" value={to} onChange={e => setTo(e.target.value)} /></label>
        <label>{t('reports.kind')}<select value={kind} onChange={e => void loadRows(e.target.value as Kind)}>
          {kinds.filter(k => !k.finance || canFinance || summary?.finance).map(k => <option key={k.key} value={k.key}>{k.label}</option>)}
        </select></label>
      </div>
      <div className="quick-range" role="group" aria-label={t('reports.quickRange')}>
        <span className="section-note">{t('reports.quickRange')}:</span>
        <button type="button" className="button button--small button--secondary" onClick={() => applyRange(todayIso(), todayIso())}>{t('reports.range.today')}</button>
        <button type="button" className="button button--small button--secondary" onClick={() => applyRange(daysAgoIso(6), todayIso())}>{t('reports.range.last7')}</button>
        <button type="button" className="button button--small button--secondary" onClick={() => applyRange(daysAgoIso(29), todayIso())}>{t('reports.range.last30')}</button>
        <button type="button" className="button button--small button--secondary" onClick={() => applyRange(monthStartIso(), todayIso())}>{t('reports.range.thisMonth')}</button>
      </div>
      <p className="section-note">{t('reports.basis')}</p>
    </section>

    {loading && <section className="card"><p className="muted" role="status">{t('common.loading')}</p></section>}

    {summary && <div id="report-print-area" className="stack">
      <section className="card">
        <div className="card__header">
          <div>
            <h3>{t('reports.summary')}</h3>
            <p className="section-note">{summary.clinicName || translate(locale, 'app.name')} | {t('reports.generatedAt')}: {new Date(summary.generatedAt).toLocaleString()} | {t('reports.timezone')}: {summary.range.timezone} | {t('reports.range')}: {summary.range.from} — {summary.range.to}</p>
          </div>
        </div>
        <div className="kpi-grid">
          <div className="card kpi-card"><span className="muted">{t('reports.kpi.appointments')}</span><strong>{summary.ops.appointments}</strong></div>
          <div className="card kpi-card"><span className="muted">{t('reports.kpi.completed')}</span><strong>{summary.ops.completed}</strong></div>
          <div className="card kpi-card"><span className="muted">{t('reports.kpi.cancelledNoShow')}</span><strong>{summary.ops.cancelled + summary.ops.noShow}</strong></div>
          <div className="card kpi-card"><span className="muted">{t('reports.kpi.newPatients')}</span><strong>{summary.ops.newPatients}</strong></div>
          <div className="card kpi-card"><span className="muted">{t('reports.kpi.followupsDue')}</span><strong>{summary.ops.followupsDue}</strong></div>
          <div className="card kpi-card"><span className="muted">{t('reports.kpi.remindersPending')}</span><strong>{summary.ops.remindersPending}</strong></div>
        </div>
      </section>

      {finance && <section className="card">
        <div className="card__header">
          <div>
            <h3>{t('reports.finance')}</h3>
            <p className="section-note">{summary.financeBasis}</p>
          </div>
        </div>
        <div className="kpi-grid">
          <div className="card kpi-card"><span className="muted">{t('reports.kpi.invoiced')}</span><strong>{formatMoneyMinor(finance.invoicedMinor)}</strong><span className="muted">{finance.postedInvoiceCount} {t('reports.postedInvoices')}</span></div>
          <div className="card kpi-card"><span className="muted">{t('reports.kpi.collected')}</span><strong>{formatMoneyMinor(finance.collectedMinor)}</strong></div>
          <div className="card kpi-card"><span className="muted">{t('reports.kpi.expenses')}</span><strong>{formatMoneyMinor(finance.expensesMinor)}</strong><span className="muted">{finance.expenseCount} {t('reports.postedExpenses')}</span></div>
          <div className="card kpi-card"><span className="muted">{t('reports.kpi.net')}</span><strong>{formatMoneyMinor(finance.operationalNetMinor)}</strong></div>
          <div className="card kpi-card"><span className="muted">{t('reports.kpi.outstanding')}</span><strong>{formatMoneyMinor(finance.outstandingDueMinor)}</strong><span className="muted">{t('reports.outstandingNote')}</span></div>
        </div>
      </section>}

      <section className="card">
        <div className="card__header">
          <div>
            <h3>{t('reports.details')}: {kinds.find(k=>k.key===kind)?.label}</h3>
            <p className="section-note">{t('reports.details')}</p>
          </div>
        </div>
        {rows.length === 0 ? <div className="empty-state">{t('reports.noRows')}</div> : <div className="table-wrap"><table className="data-table">
          <thead><tr><th>{t('reports.col.date')}</th><th>{t('reports.col.reference')}</th><th>{t('reports.col.patient')}</th><th>{t('reports.col.description')}</th><th>{t('reports.col.amount')}</th><th>{t('reports.col.status')}</th></tr></thead>
          <tbody>{rows.map(r => <tr key={r.id}>
            <td>{r.date ? new Date(r.date).toLocaleString() : '-'}</td>
            <td>{r.reference || '-'}</td>
            <td>{r.patient || '-'}</td>
            <td>{r.description || '-'}</td>
            <td>{r.kind === 'appointment' ? '-' : formatMoneyMinor(r.amountMinor)}</td>
            <td>{statusLabel(locale, r.status)}</td>
          </tr>)}</tbody>
        </table></div>}
      </section>
    </div>}
  </div>;
}
