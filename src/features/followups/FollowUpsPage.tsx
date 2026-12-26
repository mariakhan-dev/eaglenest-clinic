import { useEffect, useState } from "react";
import { ErrorNotice } from "../../components/ErrorNotice";
import type { AddClosureRequest, AddLeaveRequest, ClosureDto, CreateFollowUpRequest, FollowUpDto, LeaveDto, PatientDto, ReminderDto, StaffDto } from "../../lib/contracts";
import { AppCommandError } from "../../lib/errors";
import { translate, type Locale } from "../../lib/i18n";
import { priorityLabel, statusLabel } from "../../lib/labels";
import { invokeCommand } from "../../lib/invoke";

type Props = { locale: Locale };
const emptyForm = { patientId: "", doctorId: "", dueDate: "", reason: "", priority: "normal", notes: "" };

export function FollowUpsPage({ locale }: Props) {
  const [items, setItems] = useState<FollowUpDto[]>([]);
  const [reminders, setReminders] = useState<ReminderDto[]>([]);
  const [closures, setClosures] = useState<ClosureDto[]>([]);
  const [leave, setLeave] = useState<LeaveDto[]>([]);
  const [patients, setPatients] = useState<PatientDto[]>([]);
  const [staff, setStaff] = useState<StaffDto[]>([]);
  const [form, setForm] = useState(emptyForm);
  const [closureDate, setClosureDate] = useState("");
  const [closureReason, setClosureReason] = useState("");
  const [leaveDoctorId, setLeaveDoctorId] = useState("");
  const [leaveDate, setLeaveDate] = useState("");
  const [leaveReason, setLeaveReason] = useState("");
  const [error, setError] = useState<AppCommandError | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function load() {
    setError(null);
    try {
      const from = new Date().toISOString().slice(0, 10);
      const toDate = new Date(); toDate.setDate(toDate.getDate() + 60);
      const to = toDate.toISOString().slice(0, 10);
      const [f, r, c, l, p, s] = await Promise.all([
        invokeCommand<FollowUpDto[]>("list_follow_ups", { status: null }),
        invokeCommand<ReminderDto[]>("list_reminders", { status: null }),
        invokeCommand<ClosureDto[]>("list_closures", { from, to }),
        invokeCommand<LeaveDto[]>("list_leave", { from, to }),
        invokeCommand<PatientDto[]>("list_patients", { search: null, includeArchived: false }),
        invokeCommand<StaffDto[]>("list_appointment_staff"),
      ]);
      setItems(f); setReminders(r); setClosures(c); setLeave(l); setPatients(p); setStaff(s);
      if (!form.patientId && p[0]) setForm((v) => ({ ...v, patientId: p[0].id }));
    } catch (e) { setError(AppCommandError.from(e)); }
  }
  useEffect(() => { void load(); }, []);

  async function createFollowUp(e: React.FormEvent) {
    e.preventDefault(); setBusy(true); setError(null); setNotice(null);
    try {
      const request: CreateFollowUpRequest = {
        patientId: form.patientId,
        doctorId: form.doctorId || null,
        dueDate: form.dueDate,
        reason: form.reason,
        priority: form.priority,
        notes: form.notes,
      };
      await invokeCommand<FollowUpDto>("create_follow_up", { request });
      setForm((v) => ({ ...emptyForm, patientId: v.patientId }));
      setNotice(translate(locale, "followups.saved"));
      await load();
    } catch (e) { setError(AppCommandError.from(e)); } finally { setBusy(false); }
  }

  async function setStatus(id: string, status: string) {
    setError(null); setNotice(null);
    try {
      await invokeCommand<FollowUpDto>("set_follow_up_status", { followUpId: id, status });
      setNotice(translate(locale, "followups.updated"));
      await load();
    } catch (e) { setError(AppCommandError.from(e)); }
  }

  async function addClosure(e: React.FormEvent) {
    e.preventDefault(); setError(null); setNotice(null);
    try {
      const request: AddClosureRequest = { closureDate, reason: closureReason };
      await invokeCommand<ClosureDto>("add_closure", { request });
      setClosureDate(""); setClosureReason("");
      setNotice(translate(locale, "followups.savedClosure"));
      await load();
    } catch (e) { setError(AppCommandError.from(e)); }
  }

  async function addLeave(e: React.FormEvent) {
    e.preventDefault(); setError(null); setNotice(null);
    try {
      const request: AddLeaveRequest = { doctorId: leaveDoctorId, leaveDate, reason: leaveReason };
      await invokeCommand<LeaveDto>("add_leave", { request });
      setLeaveDate(""); setLeaveReason("");
      setNotice(translate(locale, "followups.savedLeave"));
      await load();
    } catch (e) { setError(AppCommandError.from(e)); }
  }

  const dueCount = items.filter((f) => f.status === "due" || f.status === "scheduled").length;
  const missedCount = items.filter((f) => f.status === "missed").length;

  return (
    <div className="page-grid">
      <div className="page-header">
        <div>
          <h1 className="page-title">{translate(locale, "followups.title")}</h1>
          <p className="page-subtitle">{translate(locale, "followups.subtitle")}</p>
        </div>
        <div className="actions">
          <span className="badge badge--warn">{statusLabel(locale, "due")}: {dueCount}</span>
          <span className="badge badge--danger">{statusLabel(locale, "missed")}: {missedCount}</span>
        </div>
      </div>

      {error ? <ErrorNotice error={error} locale={locale} onRetry={() => void load()} /> : null}
      {notice ? <div className="notice notice--success">{notice}</div> : null}

      <section className="card">
        <div className="card__header">
          <div>
            <h2 className="card__title">{translate(locale, "followups.create")}</h2>
            <p className="section-note">{translate(locale, "followups.subtitle")}</p>
          </div>
        </div>
        <form className="form-grid" onSubmit={createFollowUp}>
          <label className="field"><span className="field__label">{translate(locale, "appointments.patient")}</span>
            <select className="input" value={form.patientId} onChange={(e) => setForm({ ...form, patientId: e.target.value })} required>
              <option value="">{translate(locale, "appointments.selectPatient")}</option>
              {patients.map((p) => <option key={p.id} value={p.id}>{p.fullName} ({p.patientNumber})</option>)}
            </select>
          </label>
          <label className="field"><span className="field__label">{translate(locale, "appointments.doctor")}</span>
            <select className="input" value={form.doctorId} onChange={(e) => setForm({ ...form, doctorId: e.target.value })}>
              <option value="">{translate(locale, "common.none")}</option>
              {staff.map((s) => <option key={s.id} value={s.id}>{s.displayName}</option>)}
            </select>
          </label>
          <label className="field"><span className="field__label">{translate(locale, "followups.dueDate")}</span>
            <input className="input" type="date" value={form.dueDate} onChange={(e) => setForm({ ...form, dueDate: e.target.value })} required />
          </label>
          <label className="field"><span className="field__label">{translate(locale, "followups.priority")}</span>
            <select className="input" value={form.priority} onChange={(e) => setForm({ ...form, priority: e.target.value })}>
              <option value="normal">{translate(locale, "followups.normal")}</option>
              <option value="high">{translate(locale, "followups.high")}</option>
              <option value="urgent">{translate(locale, "followups.urgent")}</option>
            </select>
          </label>
          <label className="field field--full"><span className="field__label">{translate(locale, "followups.reason")}</span>
            <input className="input" value={form.reason} onChange={(e) => setForm({ ...form, reason: e.target.value })} />
          </label>
          <label className="field field--full"><span className="field__label">{translate(locale, "followups.notes")}</span>
            <input className="input" value={form.notes} onChange={(e) => setForm({ ...form, notes: e.target.value })} />
          </label>
          <div className="form-actions field--full"><button className="button" disabled={busy} type="submit">{busy ? translate(locale, "common.saving") : translate(locale, "followups.create")}</button></div>
        </form>
      </section>

      <section className="card">
        <div className="card__header">
          <div>
            <h2 className="card__title">{translate(locale, "followups.title")}</h2>
          </div>
        </div>
        {items.length === 0 ? <div className="empty-state">{translate(locale, "followups.empty")}</div> : (
          <div className="table-wrap"><table className="data-table"><thead><tr>
            <th>{translate(locale, "followups.dueDate")}</th><th>{translate(locale, "appointments.patient")}</th><th>{translate(locale, "followups.priority")}</th><th>{translate(locale, "followups.status")}</th><th>{translate(locale, "followups.reason")}</th><th>{translate(locale, "common.actions")}</th>
          </tr></thead><tbody>
            {items.map((f) => (
              <tr key={f.id}>
                <td>{f.dueDate}</td>
                <td>{f.patientName} <div className="muted">{f.patientNumber}</div></td>
                <td><span className={"badge " + (f.priority === "urgent" ? "badge--danger" : f.priority === "high" ? "badge--warn" : "badge--muted")}>{priorityLabel(locale, f.priority)}</span></td>
                <td><span className={"badge " + (f.status === "missed" ? "badge--danger" : f.status === "completed" ? "badge--ok" : f.status === "scheduled" ? "badge--warn" : "badge--muted")}>{statusLabel(locale, f.status)}</span></td>
                <td style={{maxWidth: 260}}>{f.reason || translate(locale, "common.none")}</td>
                <td>
                  <div className="table__actions">
                    {f.status === "due" || f.status === "missed" ? <button className="button button--small button--secondary" onClick={() => void setStatus(f.id, "scheduled")}>{translate(locale, "followups.markScheduled")}</button> : null}
                    {f.status === "due" || f.status === "scheduled" ? <button className="button button--small" onClick={() => void setStatus(f.id, "completed")}>{translate(locale, "followups.markCompleted")}</button> : null}
                    {f.status === "due" || f.status === "scheduled" ? <button className="button button--small button--secondary" onClick={() => void setStatus(f.id, "missed")}>{translate(locale, "followups.markMissed")}</button> : null}
                    {f.status !== "completed" && f.status !== "cancelled" ? <button className="button button--small button--danger" onClick={() => void setStatus(f.id, "cancelled")}>{translate(locale, "followups.cancel")}</button> : null}
                  </div>
                </td>
              </tr>
            ))}
          </tbody></table></div>
        )}
      </section>

      <section className="card">
        <div className="card__header">
          <div>
            <h2 className="card__title">{translate(locale, "followups.reminders")}</h2>
            <p className="section-note">{translate(locale, "reminders.subtitle")}</p>
          </div>
          <span className="badge">{reminders.length}</span>
        </div>
        {reminders.length === 0 ? <div className="empty-state">{translate(locale, "followups.remindersEmpty")}</div> : (
          <div className="table-wrap"><table className="data-table"><thead><tr>
            <th>{translate(locale, "followups.dueDate")}</th><th>{translate(locale, "appointments.patient")}</th><th>{translate(locale, "followups.status")}</th><th>{translate(locale, "followups.reason")}</th>
          </tr></thead><tbody>
            {reminders.map((r) => (
              <tr key={r.id}>
                <td className="mono" style={{whiteSpace:'nowrap'}}>{new Date(r.dueAt).toLocaleString()}</td>
                <td>{r.patientName} <div className="muted">{r.patientNumber}</div></td>
                <td><span className={"badge " + (r.status === "pending" ? "badge--warn" : r.status === "sent" || r.status === "completed" ? "badge--ok" : "badge--muted")}>{statusLabel(locale, r.status)}</span></td>
                <td style={{maxWidth: 420}}>{r.messageHint || translate(locale, "common.none")}</td>
              </tr>
            ))}
          </tbody></table></div>
        )}
      </section>

      <section className="card">
        <div className="card__header"><div><h2 className="card__title">{translate(locale, "followups.closures")}</h2></div></div>
        <form className="form-grid" onSubmit={addClosure}>
          <label className="field"><span className="field__label">{translate(locale, "followups.closureDate")}</span><input className="input" type="date" value={closureDate} onChange={(e)=>setClosureDate(e.target.value)} required /></label>
          <label className="field"><span className="field__label">{translate(locale, "followups.closureReason")}</span><input className="input" value={closureReason} onChange={(e)=>setClosureReason(e.target.value)} /></label>
          <div className="form-actions"><button className="button" type="submit">{translate(locale, "followups.addClosure")}</button></div>
        </form>
        {closures.length > 0 && <ul className="list" style={{marginTop:12}}>{closures.map(c => <li key={c.id}><strong>{c.closureDate}</strong><div className="muted">{c.reason || translate(locale, "common.none")}</div></li>)}</ul>}
      </section>

      <section className="card">
        <div className="card__header"><div><h2 className="card__title">{translate(locale, "followups.leave")}</h2></div></div>
        <form className="form-grid" onSubmit={addLeave}>
          <label className="field"><span className="field__label">{translate(locale, "appointments.doctor")}</span>
            <select className="input" value={leaveDoctorId} onChange={(e)=>setLeaveDoctorId(e.target.value)} required>
              <option value="">{translate(locale, "appointments.selectDoctor")}</option>
              {staff.map((s) => <option key={s.id} value={s.id}>{s.displayName}</option>)}
            </select>
          </label>
          <label className="field"><span className="field__label">{translate(locale, "followups.leaveDate")}</span><input className="input" type="date" value={leaveDate} onChange={(e)=>setLeaveDate(e.target.value)} required /></label>
          <label className="field field--full"><span className="field__label">{translate(locale, "followups.closureReason")}</span><input className="input" value={leaveReason} onChange={(e)=>setLeaveReason(e.target.value)} /></label>
          <div className="form-actions field--full"><button className="button" type="submit">{translate(locale, "followups.addLeave")}</button></div>
        </form>
        {leave.length > 0 && <ul className="list" style={{marginTop:12}}>{leave.map(l => <li key={l.id}><strong>{l.leaveDate}</strong> — {l.doctorName}<div className="muted">{l.reason || translate(locale, "common.none")}</div></li>)}</ul>}
      </section>
    </div>
  );
}
