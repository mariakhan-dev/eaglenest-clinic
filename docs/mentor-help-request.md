# EagleNest Clinic — what we still need to finish release

Hi, the app is built and the local tests are passing (including performance on my PC, backup/restore, tamper rejection, crash-recovery simulation, and schema upgrade). The remaining items need clinic hardware, real users, or account access. Could you help with / advise on these?

1. **Clinic PC performance check** — Run the same full-data performance check on an ordinary clinic Windows PC (not my development laptop) and confirm the numbers still pass. *Need: access to that PC or someone to run it there.*

2. **Real printer test** — Test printing on the actual A4, A5, and 80mm thermal printers: prescription, invoice, receipt, and reports. *Need: printer models + photos/PDFs of printed pages, noting any cut-off text, margins, or Urdu shaping issues. (So far only "Microsoft Print to PDF" was tested.)*

3. **Real crash / disk-full drills** — On a test copy on clinic hardware, force-close the app during a backup, restore, and save; also test a full disk and no-write-permission folder. *Need: confirmation the database still opens and errors are clear.*

4. **Oldest installed version + restore drill** — Take the oldest installed clinic build with real old data, back it up, restore it, and confirm rollback steps work. *Need: that old installer/PC and a day to run the drill.*

5. **Clean Windows 10/11 install** — Install the installer on a fresh Windows 10 and Windows 11 PC/VM, do first-time setup, backup/restore, and one print. *Need: clean VM or PC + screenshots.*

6. **User Acceptance Testing (UAT)** — Owner, receptionist, doctor, and accountant use the app for real work and sign the UAT checklist. *Need: signed checklist and list of any Critical/High issues (must be zero before release).*

7. **GitHub CI green** — Code is not pushed yet (no remote on this machine). *Need: repo access/permission or someone to push, then confirm GitHub Actions passes including `cargo audit`, and fix any dependency findings.*

8. **UI feedback + licensing decision**
   - *UI:* specific screenshots/notes on the sidebar and main pages that still need fixing.
   - *Licensing:* current 14-day trial + manual signed-license import stays unchanged. For real commercial licensing, **Maria generates and keeps the private key herself** and gives us only the public key to embed, then we rebuild and test the request-code → signed-license → import flow. No private key goes in the app, repo, or chat. Manual updates only (no update hosting) stays as agreed.

**Not needed / not changing:** no cloud database, no network/OneDrive backup folder, no auto-update hosting, no change to WhatsApp manual sending or the test printer setup.
