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

  return (
    <div className="page-grid">
      <div className="page-header">
        <div>
          <h1 className="page-title">{translate(locale, "followups.title")}</h1>
          <p className="page-subtitle">{translate(locale, "followups.subtitle")}</p>
        </div>
      </div>

      {error ? <ErrorNotice error={error} locale={locale} onRetry={() => void load()} /> : null}
      {notice ? <div className="notice notice--success">{notice}</div> : null}

      <section className="card">
        <h2 className="card__title">{translate(locale, "followups.create")}</h2>
        <form className="form-grid" onSubmit={createFollowUp}>
          <label className="field"><span>{translate(locale, "appointments.patient")}</span>
            <select className="input" value={form.patientId} onChange={(e) => setForm({ ...form, patientId: e.target.value })}>
              <option value="">{translate(locale, "appointments.selectPatient")}</option>
              {patients.map((p) => <option key={p.id} value={p.id}>{p.fullName} ({p.patientNumber})</option>)}
            </select>
          </label>
          <label className="field"><span>{translate(locale, "appointments.doctor")}</span>
            <select className="input" value={form.doctorId} onChange={(e) => setForm({ ...form, doctorId: e.target.value })}>
              <option value="">{translate(locale, "common.none")}</option>
              {staff.map((s) => <option key={s.id} value={s.id}>{s.displayName}</option>)}
            </select>
          </label>
          <label className="field"><span>{translate(locale, "followups.dueDate")}</span>
            <input className="input" type="date" value={form.dueDate} onChange={(e) => setForm({ ...form, dueDate: e.target.value })} required />
          </label>
          <label className="field"><span>{translate(locale, "followups.priority")}</span>
            <select className="input" value={form.priority} onChange={(e) => setForm({ ...form, priority: e.target.value })}>
              <option value="normal">{translate(locale, "followups.normal")}</option>
              <option value="high">{translate(locale, "followups.high")}</option>
              <option value="urgent">{translate(locale, "followups.urgent")}</option>
            </select>
          </label>
          <label className="field field--full"><span>{translate(locale, "followups.reason")}</span>
            <input className="input" value={form.reason} onChange={(e) => setForm({ ...form, reason: e.target.value })} />
          </label>
          <label className="field field--full"><span>{translate(locale, "followups.notes")}</span>
            <input className="input" value={form.notes} onChange={(e) => setForm({ ...form, notes: e.target.value })} />
          </label>
          <div className="form-actions"><button className="button" disabled={busy} type="submit">{busy ? translate(locale, "common.saving") : translate(locale, "followups.create")}</button></div>
        </form>
      </section>

      <section className="card">
        <h2 className="card__title">{translate(locale, "followups.title")}</h2>
        {items.length === 0 ? <p className="muted">{translate(locale, "followups.empty")}</p> : (
          <div className="table-wrap"><table className="table"><thead><tr>
            <th>{translate(locale, "followups.dueDate")}</th><th>{translate(locale, "appointments.patient")}</th><th>{translate(locale, "followups.priority")}</th><th>{translate(locale, "followups.status")}</th><th>{translate(locale, "followups.reason")}</th><th>{translate(locale, "common.actions")}</th>
          </tr></thead><tbody>
            {items.map((f) => (
              <tr key={f.id}>
                <td>{f.dueDate}</td><td>{f.patientName} <span className="muted">({f.patientNumber})</span></td><td>{priorityLabel(locale, f.priority)}</td><td>{statusLabel(locale, f.status)}</td><td>{f.reason || translate(locale, "common.none")}</td>
                <td className="table__actions">
                  {f.status === "due" || f.status === "missed" ? <button className="button button--small button--secondary" onClick={() => void setStatus(f.id, "scheduled")}>{translate(locale, "followups.markScheduled")}</button> : null}
                  {f.status === "due" || f.status === "scheduled" ? <button className="button button--small" onClick={() => void setStatus(f.id, "completed")}>{translate(locale, "followups.markCompleted")}</button> : null}
                  {f.status === "due" || f.status === "scheduled" ? <button className="button button--small button--secondary" onClick={() => void setStatus(f.id, "missed")}>{translate(locale, "followups.markMissed")}</button> : null}
                  {f.status !== "completed" && f.status !== "cancelled" ? <button className="button button--small button--danger" onClick={() => void setStatus(f.id, "cancelled")}>{translate(locale, "followups.cancel")}</button> : null}
                </td>
              </tr>
            ))}
          </tbody></table></div>
        )}
      </section>

      <section className="card">
        <h2 className="card__title">{translate(locale, "followups.reminders")}</h2>
        {reminders.length === 0 ? <p className="muted">{translate(locale, "followups.remindersEmpty")}</p> : (
          <div className="table-wrap"><table className="table"><thead><tr>
            <th>{translate(locale, "followups.dueDate")}</th><th>{translate(locale, "appointments.patient")}</th><th>{translate(locale, "followups.status")}</th><th>{translate(locale, "followups.reason")}</th>
          </tr></thead><tbody>
            {reminders.map((r) => (<tr key={r.id}><td>{r.dueAt}</td><td>{r.patientName} <span className="muted">({r.patientNumber})</span></td><td>{statusLabel(locale, r.status)}</td><td>{r.messageHint}</td></tr>))}
          </tbody></table></div>
        )}
      </section>

      <section className="card">
        <h2 className="card__title">{translate(locale, "followups.closures")}</h2>
        <form className="form-grid" onSubmit={addClosure}>
          <label className="field"><span>{translate(locale, "followups.closureDate")}</span><input className="input" type="date" value={closureDate} onChange={(e)=>setClosureDate(e.target.value)} required /></label>
          <label className="field"><span>{translate(locale, "followups.closureReason")}</span><input className="input" value={closureReason} onChange={(e)=>setClosureReason(e.target.value)} /></label>
          <div className="form-actions"><button className="button" type="submit">{translate(locale, "followups.addClosure")}</button></div>
        </form>
        {closures.length > 0 && <ul className="list">{closures.map(c => <li key={c.id}>{c.closureDate} - {c.reason || "-"}</li>)}</ul>}
      </section>

      <section className="card">
        <h2 className="card__title">{translate(locale, "followups.leave")}</h2>
        <form className="form-grid" onSubmit={addLeave}>
          <label className="field"><span>{translate(locale, "appointments.doctor")}</span>
            <select className="input" value={leaveDoctorId} onChange={(e)=>setLeaveDoctorId(e.target.value)} required>
              <option value="">{translate(locale, "appointments.selectDoctor")}</option>
              {staff.map((s) => <option key={s.id} value={s.id}>{s.displayName}</option>)}
            </select>
          </label>
          <label className="field"><span>{translate(locale, "followups.leaveDate")}</span><input className="input" type="date" value={leaveDate} onChange={(e)=>setLeaveDate(e.target.value)} required /></label>
          <label className="field field--full"><span>{translate(locale, "followups.closureReason")}</span><input className="input" value={leaveReason} onChange={(e)=>setLeaveReason(e.target.value)} /></label>
          <div className="form-actions"><button className="button" type="submit">{translate(locale, "followups.addLeave")}</button></div>
        </form>
        {leave.length > 0 && <ul className="list">{leave.map(l => <li key={l.id}>{l.leaveDate} - {l.doctorName}{l.reason ? " (" + l.reason + ")" : ""}</li>)}</ul>}
      </section>
    </div>
  );
}


