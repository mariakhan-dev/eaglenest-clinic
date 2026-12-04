# Investigations, Documents, and Referrals

## Investigation catalog

Dynamic categories include laboratory, imaging, procedure, and other. Each item can define name, aliases, code, default instruction, specimen/preparation text, price/service link, active status, and sort order. Do not hard-code test names.

## Order workflow

Create from encounter or patient; select catalog/custom items; add clinical indication and instructions; finalize and print/export. Status is ordered, result received, reviewed, closed, or cancelled. A result can include structured summary, observed date, external facility, notes, and attachments.

The system records organization and review; it does not interpret results automatically. Abnormal markers entered manually must be clearly labeled and not inferred unless a future validated module exists.

## Result handling

- Validate file type/size and store checksum.
- Link result to exact order/item and patient.
- Record received/reviewed actor and time.
- Preserve replaced/amended result history.
- Show unreviewed results on the responsible doctor’s dashboard.

## Clinical documents

Support dynamic templates for referral letters, medical/fitness/sick-leave certificates, visit summaries, instructions, and custom letters. Template fields use a strict placeholder allowlist; missing required data blocks finalization with a helpful error.

## Referral

Store referring/referred clinician/facility, specialty, reason, urgency, relevant summary, attachments, and follow-up status. Recipients are free text plus optional local directory entries. No external communication occurs automatically.

## Snapshot and amendment

Finalized orders/documents snapshot patient, doctor, clinic, template, content, numbering, and branding. Corrections create an amendment or void with reason. Reprinting reproduces the historical snapshot unless explicitly printing a marked current copy.

## Privacy

WhatsApp messages default to “Your document/report is ready” without diagnosis, medication, or result content. Attaching clinical PDFs to WhatsApp is outside version 1 unless the user deliberately exports and shares it through the operating system.
