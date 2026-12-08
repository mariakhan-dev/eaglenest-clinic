# EagleNest Clinic - Simple User Test Guide

This guide is for a non-developer. It tells you what to click and what should happen.
Use it on a test computer or test data first.

## Before you start
- Open the app with: 
pm run tauri dev (from the project folder). Keep the black terminal window open.
- The app works offline (no internet needed for normal clinic work).
- Money is shown in PKR.
- WhatsApp reminders are **manual only**. The app does **not** send messages by itself.

## 1) First-time setup (only once)
**When you see this:** Setup screen (first run on a new computer/database).

**What to click / type:**
1. Type Clinic name (example: EagleNest Clinic).
2. Type Clinic phone, address, registration (optional but helpful).
3. Type Owner full name.
4. Type Username (you will use this to sign in).
5. Type Password and Confirm password.
6. Click **Create clinic**.

**What should happen:**
- The clinic is created.
- You go to the Dashboard.
- Your name and role show at the top right.

## 2) Sign in
**When you see this:** Sign-in screen.

**What to click / type:**
1. Type your username.
2. Type your password.
3. Click **Sign in**.

**What should happen:**
- You go to the Dashboard.
- If password is wrong, you see an error message.

## 3) Lock and unlock
**What to click:**
1. Click **Lock now** (top right).
2. On the lock screen, type your password.
3. Click **Unlock**.

**What should happen:**
- The screen locks and hides the clinic pages.
- Correct password unlocks it.
- Wrong password shows an error.
- **Sign out instead** takes you to sign-in.

## 4) Dashboard
**What to click:**
- Click **Dashboard** in the left menu.

**What should happen:**
- You see clinic overview cards (patients, appointments today, queue, follow-ups, unpaid bills etc.).
- You see recent activity (audit).

## 5) Patients
**What to click / type:**
1. Click **Patients**.
2. Click **Register patient**.
3. Fill name, phone, gender, date of birth (and optional fields).
4. Click **Save patient**.

**What should happen:**
- Patient appears in the list.
- You can search by name/phone/number.
- Click a patient to open details.
- You can edit details and save.
- You can Archive / Restore a patient.

## 6) Appointments (for clinic staff)
**Purpose:** Clinic staff uses this to book and manage patient visits. Patients do not use this app.

**What to click / type:**
1. Click **Appointments**.
2. Choose a patient.
3. Choose doctor/staff.
4. Pick date and time.
5. Type reason (optional).
6. Click **Book appointment**.

**What should happen:**
- Appointment shows in Day/Week view.
- You can **Check in** (sends patient to queue/visit flow).
- You can **Reschedule** (pick new time, give reason).
- You can **Cancel** (give reason).

## 7) Queue
**What to click:**
1. Click **Queue**.
2. Select doctor/staff and date if needed.

**What should happen:**
- Checked-in/waiting patients appear.
- You can move status: Waiting, In progress, Completed, No show (as available).
- Queue updates for the selected day.

## 8) Follow-ups
**What to click / type:**
1. Click **Follow-ups**.
2. Select patient.
3. Select doctor/staff (optional, if shown).
4. Pick due date, priority, reason.
5. Click **Create follow-up**.

**What should happen:**
- Follow-up appears in the list.
- A local reminder job is created (no message sent automatically).
- You can mark/update follow-up status when needed.

## 9) Encounters (visit notes)
**What to click / type:**
1. Click **Encounters**.
2. Start/open an encounter for a patient visit.
3. Fill visit notes (complaint, diagnosis, notes etc. as shown).
4. Save draft.
5. When finished, Finalize/sign (if you have permission).

**What should happen:**
- Draft can be saved and edited.
- Finalized encounter becomes locked (cannot be edited like a draft).
- Finalized encounter can be used for prescription/printing flow.

## 10) Prescriptions
**What to click / type:**
1. Click **Prescriptions**.
2. Select encounter/patient.
3. Add medicine/items and instructions.
4. Save draft.
5. Issue/finalize prescription (if you have permission).

**What should happen:**
- Draft saves.
- Issued prescription is locked for clinical record safety.
- You can open/print the issued prescription.

## 11) Print prescription
**What to click:**
1. From Prescriptions/Print screen, open an issued prescription.
2. Click **Print**.

**What should happen:**
- Print preview/page opens.
- You can print using the normal Windows print dialog.
- Printed layout shows clinic/patient/prescription details.

## 12) Billing
**What to click / type:**
1. Click **Billing**.
2. (Optional, Admin/Owner) Add a service name and price, click **Save service**.
3. Select patient.
4. Add item description, quantity, unit price (or pick a service).
5. Click **Save draft invoice**.
6. Click **Post** to post the invoice.
7. For a posted invoice, enter payment amount and click **Receive payment**.

**What should happen:**
- Draft invoice can be edited before posting.
- Posted invoice shows total/paid/due in PKR.
- Payment reduces due amount.
- Posted/void actions are recorded (no silent overwrite).

## 13) Expenses / Cash
**What to click / type:**
1. Click **Expenses / Cash**.
2. Add a category (example: Rent) and click **Save category**.
3. Select category, enter amount (PKR minor units as shown), method, note.
4. Click **Save expense**.
5. For cash drawer: enter opening cash and click **Open cash session**.
6. Enter closing counted cash and click **Close cash session**.

**What should happen:**
- Expense appears in list.
- You can void an expense with a reason.
- Cash summary shows cash in / cash expenses / expected cash.
- Open/close cash session is recorded.

## 14) Reminders / WhatsApp (manual only)
**Important:** This screen does **not** send WhatsApp messages automatically.

**What to click / type:**
1. Click **Reminders / WhatsApp**.
2. Check the reminder queue (from follow-ups/appointments).
3. Save/select a template (message text can use variables like {{patientName}}, {{clinicName}}, {{followUpDate}}).
4. Click **Prepare message** for a reminder.
5. Check the preview and WhatsApp link.
6. Click **Copy message** or **Open WhatsApp (manual)**.
7. After you send it yourself in WhatsApp, come back and click **Mark manually sent** (or Skipped/Failed).

**What should happen:**
- Preview shows the filled message.
- A WhatsApp link (wa.me/...) is created for the patient's phone number.
- The app opens WhatsApp link only when you click the button.
- The app records the manual outcome in Communication log.
- The app does not say ?delivered? automatically.

## 15) Users & roles
**What to click / type (Owner/Administrator):**
1. Click **Users & roles**.
2. Fill display name, username, role, password.
3. Click **Create user**.

**What should happen:**
- New user appears in the list.
- You can activate/deactivate/reset password (based on permissions).
- Role cards show what each role can do.

## 16) Audit log
**What to click:**
1. Click **Audit log**.
2. Use filters (date, action, result) if needed.

**What should happen:**
- Important actions are listed (who did what, when, result).
- Use this to review changes and issues.

## 17) Clinic settings
**What to click / type (Owner/Admin):**
1. Click **Clinic settings**.
2. Update clinic details or inactivity lock minutes.
3. Click Save.

**What should happen:**
- Settings are saved.
- Inactivity lock uses the saved minutes.

## 18) Backup
**What to click (Owner/Admin):**
1. Click **Backup**.
2. Choose destination/folder as shown.
3. Click Create backup.
4. For restore, select a backup and confirm.

**What should happen:**
- Backup file is created.
- Restore requires confirmation and uses the backup/restore rules shown by the app.

## If something goes wrong
- Read the error message on screen.
- Note the **Correlation** code (if shown) and share it with support/developer.
- Take a screenshot.
- Do not delete database files unless you are doing a test reset.
