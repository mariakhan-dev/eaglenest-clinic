import { useEffect, useMemo, useState } from 'react';
import { ErrorNotice } from '../../components/ErrorNotice';
import type { Locale } from '../../lib/i18n';
import { translate } from '../../lib/i18n';
import { invokeCommand } from '../../lib/invoke';
import { AppCommandError } from '../../lib/errors';
import { formatMoneyMinor } from '../../lib/format';
import { statusLabel } from '../../lib/labels';
import { printHtml } from '../../lib/print';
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
    if (!summary) return;
    const esc = (v: unknown) => String(v ?? '')
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;');
    const paper = printSettings?.invoice.paper ?? 'A4';
    const margin = printSettings?.invoice.marginMm ?? '12';
    const clinicName = summary.clinicName || translate(locale, 'app.name');
    const generated = new Date(summary.generatedAt).toLocaleString();
    const range = esc(summary.range.from) + ' - ' + esc(summary.range.to);
    const kindLabel = kinds.find(k => k.key === kind)?.label ?? kind;

    const kpi = (label: string, value: string, note?: string) =>
      '<div class="kpi"><div class="kpi-label">' + esc(label) + '</div><div class="kpi-value">' + esc(value) + '</div>' + (note ? '<div class="kpi-note">' + esc(note) + '</div>' : '') + '</div>';

    const ops = [
      kpi(t('reports.kpi.appointments'), String(summary.ops.appointments)),
      kpi(t('reports.kpi.completed'), String(summary.ops.completed)),
      kpi(t('reports.kpi.cancelledNoShow'), String(summary.ops.cancelled + summary.ops.noShow)),
      kpi(t('reports.kpi.newPatients'), String(summary.ops.newPatients)),
      kpi(t('reports.kpi.followupsDue'), String(summary.ops.followupsDue)),
      kpi(t('reports.kpi.remindersPending'), String(summary.ops.remindersPending)),
    ].join('');

    const finance = summary.finance;
    const financeBlock = finance
      ? '<section><h2>' + esc(t('reports.finance')) + '</h2><p class="muted">' + esc(summary.financeBasis) + '</p><div class="kpis">'
        + kpi(t('reports.kpi.invoiced'), formatMoneyMinor(finance.invoicedMinor), finance.postedInvoiceCount + ' ' + t('reports.postedInvoices'))
        + kpi(t('reports.kpi.collected'), formatMoneyMinor(finance.collectedMinor))
        + kpi(t('reports.kpi.expenses'), formatMoneyMinor(finance.expensesMinor), finance.expenseCount + ' ' + t('reports.postedExpenses'))
        + kpi(t('reports.kpi.net'), formatMoneyMinor(finance.operationalNetMinor))
        + kpi(t('reports.kpi.outstanding'), formatMoneyMinor(finance.outstandingDueMinor), t('reports.outstandingNote'))
        + '</div></section>'
      : '';

    const detailRows = rows.length === 0
      ? '<tr><td colspan="6" class="empty">' + esc(t('reports.noRows')) + '</td></tr>'
      : rows.map(r => '<tr>'
          + '<td>' + esc(r.date ? new Date(r.date).toLocaleString() : '-') + '</td>'
          + '<td>' + esc(r.reference || '-') + '</td>'
          + '<td>' + esc(r.patient || '-') + '</td>'
          + '<td>' + esc(r.description || '-') + '</td>'
          + '<td>' + esc(r.kind === 'appointment' ? '-' : formatMoneyMinor(r.amountMinor)) + '</td>'
          + '<td>' + esc(statusLabel(locale, r.status)) + '</td>'
        + '</tr>').join('');

    const html = '<!doctype html><html><head><meta charset="utf-8"><title>' + esc(t('reports.title')) + '</title>'
      + '<style>body{font-family:Arial,sans-serif;margin:' + margin + 'mm;color:#1f2937;line-height:1.4;} .doc{max-width:1100px;margin:0 auto;} .head{display:flex;justify-content:space-between;gap:16px;align-items:flex-start;border-bottom:2px solid #2e6b57;padding-bottom:12px;margin-bottom:16px;} .brand{margin:0;font-size:26px;color:#1f4f40;} .muted{color:#5b6773;font-size:12px;} .meta{margin-top:6px;font-size:12px;color:#374151;} h2{margin:18px 0 8px;font-size:15px;color:#1f4f40;} .kpis{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:10px;margin:10px 0 4px;} .kpi{border:1px solid #e5e7eb;border-radius:10px;padding:10px 12px;background:#fafcfb;} .kpi-label{font-size:11px;color:#5b6773;margin-bottom:4px;} .kpi-value{font-size:20px;font-weight:700;color:#111827;} .kpi-note{font-size:11px;color:#5b6773;margin-top:4px;} table{width:100%;border-collapse:collapse;margin-top:10px;font-size:12px;} th,td{border-bottom:1px solid #e5e7eb;padding:8px 6px;text-align:left;vertical-align:top;} th{background:#f7faf9;color:#374151;font-weight:600;} .empty{text-align:center;color:#5b6773;padding:14px;} .footer{margin-top:18px;padding-top:10px;border-top:1px solid #e5e7eb;font-size:11px;color:#5b6773;} @media print{@page{size:' + paper + ';margin:' + margin + 'mm;} body{-webkit-print-color-adjust:exact;print-color-adjust:exact;} .kpis{grid-template-columns:repeat(3,minmax(0,1fr));}}</style></head><body><div class="doc">'
      + '<div class="head"><div><h1 class="brand">' + esc(clinicName) + '</h1><div class="muted">' + esc(t('reports.title')) + '</div><div class="meta">' + esc(t('reports.range')) + ': ' + range + ' | ' + esc(t('reports.timezone')) + ': ' + esc(summary.range.timezone) + '</div></div><div style="text-align:right"><div class="muted">' + esc(t('reports.generatedAt')) + '</div><div style="font-size:13px;color:#111827;">' + esc(generated) + '</div></div></div>'
      + '<section><h2>' + esc(t('reports.summary')) + '</h2><div class="kpis">' + ops + '</div></section>'
      + financeBlock
      + '<section><h2>' + esc(t('reports.details')) + ': ' + esc(kindLabel) + '</h2>'
      + '<table><thead><tr><th>' + esc(t('reports.col.date')) + '</th><th>' + esc(t('reports.col.reference')) + '</th><th>' + esc(t('reports.col.patient')) + '</th><th>' + esc(t('reports.col.description')) + '</th><th>' + esc(t('reports.col.amount')) + '</th><th>' + esc(t('reports.col.status')) + '</th></tr></thead><tbody>' + detailRows + '</tbody></table></section>'
      + '<div class="footer">' + esc(t('billing.print.printedFromLocal')) + ' ' + esc(new Date().toLocaleString()) + '</div></div></body></html>';
    printHtml(html);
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
