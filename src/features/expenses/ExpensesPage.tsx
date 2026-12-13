import { useEffect, useState } from 'react';
import { translate, type Locale } from '../../lib/i18n';
import { hasPermission, PERMISSIONS, type CashSummaryDto, type ExpenseCategoryDto, type ExpenseDto, type SessionUser } from '../../lib/contracts';
import { invokeCommand } from '../../lib/invoke';
import { AppCommandError } from '../../lib/errors';
import { ErrorNotice } from '../../components/ErrorNotice';
import { formatMoneyMinor } from '../../lib/format';
import { methodLabel, statusLabel } from '../../lib/labels';

type Props = { sessionUser: SessionUser; locale: Locale };
export function ExpensesPage({ sessionUser, locale }: Props) {
  const t = (k: any) => translate(locale, k);
  const canManage = hasPermission(sessionUser, PERMISSIONS.expensesManage);
  const canCash = hasPermission(sessionUser, PERMISSIONS.cashManage);
  const [categories, setCategories] = useState<ExpenseCategoryDto[]>([]);
  const [expenses, setExpenses] = useState<ExpenseDto[]>([]);
  const [summary, setSummary] = useState<CashSummaryDto | null>(null);
  const [catName, setCatName] = useState('');
  const [categoryId, setCategoryId] = useState('');
  const [amountMinor, setAmountMinor] = useState(0);
  const [method, setMethod] = useState('cash');
  const [payee, setPayee] = useState(''); const [reference, setReference] = useState(''); const [notes, setNotes] = useState('');
  const [openingMinor, setOpeningMinor] = useState(0); const [openingNotes, setOpeningNotes] = useState('');
  const [countedMinor, setCountedMinor] = useState(0); const [closeReason, setCloseReason] = useState('');
  const [voidReason, setVoidReason] = useState('');
  const [error, setError] = useState<AppCommandError | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  async function load() {
    setError(null);
    const [cats, exps, cash] = await Promise.all([
      canManage ? invokeCommand<ExpenseCategoryDto[]>('list_expense_categories', { includeInactive: true }) : Promise.resolve([]),
      canManage ? invokeCommand<ExpenseDto[]>('list_expenses', undefined) : Promise.resolve([]),
      canCash ? invokeCommand<CashSummaryDto>('get_cash_summary', undefined) : Promise.resolve(null),
    ]);
    setCategories(cats); setExpenses(exps); setSummary(cash);
    if (!categoryId && cats[0]) setCategoryId(cats[0].id);
  }
  useEffect(() => { void load().catch((e) => setError(AppCommandError.from(e))); }, []);

  async function saveCategory() {
    try { await invokeCommand('upsert_expense_category', { input: { name: catName, isActive: true } }); setCatName(''); setNotice(t('expenses.categorySaved')); await load(); }
    catch (e) { setError(AppCommandError.from(e)); }
  }
  async function postExpense() {
    try { await invokeCommand('create_expense', { request: { categoryId, amountMinor, paidAt: '', method, payee, reference, notes } }); setAmountMinor(0); setPayee(''); setReference(''); setNotes(''); setNotice(t('expenses.expenseSaved')); await load(); }
    catch (e) { setError(AppCommandError.from(e)); }
  }
  async function voidExpense(id: string) {
    try { await invokeCommand('void_expense', { request: { expenseId: id, reason: voidReason || t('billing.voidDefaultReason') } }); setVoidReason(''); setNotice(t('expenses.expenseVoided')); await load(); }
    catch (e) { setError(AppCommandError.from(e)); }
  }
  async function openSession() {
    try { await invokeCommand('open_cash_session', { request: { openingMinor, notes: openingNotes } }); setOpeningMinor(0); setOpeningNotes(''); setNotice(t('expenses.sessionOpen')); await load(); }
    catch (e) { setError(AppCommandError.from(e)); }
  }
  async function closeSession() {
    if (!summary?.openSession) return;
    try { await invokeCommand('close_cash_session', { request: { sessionId: summary.openSession.id, countedMinor, closeReason } }); setCountedMinor(0); setCloseReason(''); setNotice(t('expenses.sessionClosed')); await load(); }
    catch (e) { setError(AppCommandError.from(e)); }
  }

  return <div className="page page--wide">
    <header className="page__header">
      <div>
        <p className="eyebrow">{translate(locale, 'app.name')}</p>
        <h1>{t('expenses.title')}</h1>
        <p className="page__lede">{t('expenses.subtitle')}</p>
      </div>
    </header>
    {error && <ErrorNotice error={error} locale={locale} onRetry={() => void load()} />}
    {notice && <div className="notice notice--success">{notice}</div>}

    {canManage && <section className="card">
      <div className="card__header"><div><h3>{t('expenses.categories')}</h3><p className="section-note">{t('expenses.categoryHint')}</p></div></div>
      <div className="form-grid">
        <label>{t('expenses.categoryName')}<input value={catName} onChange={e=>setCatName(e.target.value)} placeholder={t('expenses.categoryName')} /></label>
      </div>
      <div className="actions"><button className="button button--primary" onClick={() => void saveCategory()} disabled={!catName.trim()}>{t('expenses.saveCategory')}</button></div>
      {categories.length === 0 ? <div className="empty-state">{t('expenses.noCategories')}</div> : <ul className="compact-list">{categories.map(c => <li key={c.id}><div className="list-row"><div className="list-row__main"><strong>{c.name}</strong></div><span className={c.isActive ? 'badge' : 'badge badge--muted'}>{c.isActive ? t('billing.active') : t('common.inactive')}</span></div></li>)}</ul>}
    </section>}

    {canManage && <section className="card">
      <div className="card__header"><div><h3>{t('expenses.addExpense')}</h3><p className="section-note">{t('expenses.addExpenseHint')}</p></div></div>
      <div className="form-grid">
        <label>{t('expenses.category')}<select value={categoryId} onChange={e=>setCategoryId(e.target.value)}><option value="">{t('common.none')}</option>{categories.filter(c=>c.isActive).map(c=><option key={c.id} value={c.id}>{c.name}</option>)}</select></label>
        <label>{t('expenses.amountMinor')}<input type="number" min={1} value={amountMinor} onChange={e=>setAmountMinor(Number(e.target.value))} placeholder={t('billing.pricePh')} /></label>
        <label>{t('expenses.method')}<select value={method} onChange={e=>setMethod(e.target.value)}><option value="cash">{t('billing.method.cash')}</option><option value="bank">{t('billing.method.bank')}</option><option value="card">{t('billing.method.card')}</option><option value="other">{t('billing.method.other')}</option></select></label>
        <label>{t('expenses.payee')}<input value={payee} onChange={e=>setPayee(e.target.value)} placeholder={t('expenses.payee')} /></label>
        <label>{t('expenses.reference')}<input value={reference} onChange={e=>setReference(e.target.value)} placeholder={t('expenses.reference')} /></label>
        <label className="full-width">{t('expenses.notes')}<input value={notes} onChange={e=>setNotes(e.target.value)} placeholder={t('expenses.notes')} /></label>
      </div>
      <div className="actions"><button className="button button--primary" onClick={() => void postExpense()} disabled={!categoryId || amountMinor <= 0}>{t('expenses.postExpense')}</button></div>
      <div className="card__header"><div><h4>{t('expenses.list')}</h4><p className="section-note">{t('expenses.listHint')}</p></div></div>
      {expenses.length === 0 ? <div className="empty-state">{t('expenses.noExpenses')}</div> : <ul className="compact-list">{expenses.map(ex => <li key={ex.id}>
        <div className="list-row">
          <div className="list-row__main">
            <strong>{ex.categoryName}</strong>
            <div className="list-row__meta">{formatMoneyMinor(ex.amountMinor)} | {methodLabel(locale, ex.method)}{ex.payee ? (' | ' + ex.payee) : ''}{ex.reference ? (' | Ref: ' + ex.reference) : ''}</div>
            {ex.notes ? <div className="list-row__meta">{ex.notes}</div> : null}
          </div>
          <div className="list-row__actions"><span className={ex.status === 'posted' ? 'badge' : 'badge badge--muted'}>{statusLabel(locale, ex.status)}</span></div>
        </div>
        {ex.status === 'posted' && <div className="actions" style={{marginTop:'8px'}}><input className="input--narrow" placeholder={t('expenses.voidReason')} value={voidReason} onChange={e=>setVoidReason(e.target.value)} /><button className="button button--danger" onClick={()=>void voidExpense(ex.id)}>{t('expenses.void')}</button></div>}
      </li>)}</ul>}
    </section>}

    {canCash && <section className="card">
      <div className="card__header"><div><h3>{t('expenses.cash')}</h3><p className="section-note">{t('expenses.cashHint')}</p></div></div>
      {summary?.openSession ? <div className="stack">
        <div className="notice"><strong>{t('expenses.expected')}:</strong> {formatMoneyMinor(summary.expectedCashMinor)} <span className="muted">({t('expenses.paymentsIn')}: {formatMoneyMinor(summary.postedPaymentsMinor)}, {t('expenses.expensesOut')}: {formatMoneyMinor(summary.postedExpensesMinor)}, opening: {formatMoneyMinor(summary.openSession.openingMinor)})</span></div>
        <div className="form-grid">
          <label>{t('expenses.countedMinor')}<input type="number" min={0} value={countedMinor} onChange={e=>setCountedMinor(Number(e.target.value))} /></label>
          <label className="full-width">{t('expenses.closeReason')}<input value={closeReason} onChange={e=>setCloseReason(e.target.value)} placeholder={t('expenses.closeReasonPh')} /></label>
        </div>
        <div className="actions"><button className="button button--primary" onClick={() => void closeSession()} disabled={!closeReason.trim()}>{t('expenses.closeSession')}</button></div>
      </div> : <div className="stack">
        <div className="empty-state">{t('expenses.noOpenSession')}</div>
        <div className="form-grid">
          <label>{t('expenses.openingMinor')}<input type="number" min={0} value={openingMinor} onChange={e=>setOpeningMinor(Number(e.target.value))} /></label>
          <label className="full-width">{t('expenses.notes')}<input value={openingNotes} onChange={e=>setOpeningNotes(e.target.value)} placeholder={t('expenses.openingNotesPh')} /></label>
        </div>
        <div className="actions"><button className="button button--primary" onClick={() => void openSession()}>{t('expenses.openSession')}</button></div>
      </div>}
    </section>}
  </div>;
}
