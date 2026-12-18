# User & CLI Reference Guide (`Homeopathy Clinical Knowledge Studio`)

**Author:** Dr. Sohil Momin (`www.drsamonline.github.com`)  
**Version:** `3.0.0` (Zero-Crate Rust CLI + Offline Flask/SQLite GUI)

---

## 1. Standalone Single-File Desktop GUI (`Homeopathy_GUI.exe` or `homeopathy gui`)

- **`Homeopathy_GUI.exe` is 100% self-contained**: you can copy it alone to any Windows 10/11 PC or folder with **nothing outside** (`gui/`, `data/`, `.venv/`, and Python are not needed at runtime).
- Double-clicking `Homeopathy_GUI.exe` (or running `homeopathy gui`) starts the embedded Rust localhost server (`127.0.0.1:<free_port>`) with zero CMD window and opens Edge/Chrome in standalone `--app` window mode.
- Closing the window exits cleanly (`0 MB` idle background footprint). All patient cases, study notes, and preferences persist under `%APPDATA%\HomeopathyStudio\`.
- **Hidden Developer Log:** The diagnostic **Studio Log** panel is hidden by default so 100% of the workspace width goes to your catalog and clinical reader. Click **Log** in the toolbar whenever you need to view or clear technical logs.

### Global Action Tiles (5-Tile Deduplicated Strip)
1. **New Case Wizard (Blue):** Launches the 5-step, 30-field Hahnemannian Case-Taking Wizard.
2. **Backup & Export (Teal):** Exports local SQLite cases as JSON or CSV, or restores cases via file picker or drag-and-drop.
3. **Print Active View (Crimson):** Prints the currently active Monograph, Case Dossier, Organon section, or Article (`@media print`).
4. **Themes & Settings (Purple):** Switches among 5 themes (`Aero Teal`, `Royal Navy`, `Emerald Healing`, `Dark Studio`, `Antique Parchment`) and 4 typography sizes (`11px`–`17px`).
5. **System Doctor (Slate):** Verifies embedded datasets, local storage integrity, and data hygiene.

*(All 7 domain workspaces — **Materia Medica**, **Bedside Repertory**, **Repertorizer**, **Organon & Guides**, **Patient Cases**, **Study Journal**, and **Reference** — live in the main tab bar without duplicate tiles.)*

---

## 2. Worked Example Case-Taking Walkthrough

### Example A — Acute Cold-Wind Fever (5-Step Wizard)
1. **Step 1 (Demographics):** `Master R.K.`, Age `8`, `Male`, Consultation Date auto-filled from system clock.
2. **Step 2 (L-S-M-C):** Chief Complaint: `Sudden fever 102.8°F with dry barking croup`; Aggravations: `Midnight, warm room, cold dry wind`; Ameliorations: `Cool fresh air`; Concomitants: `Tossing restlessness, unquenchable thirst`; Exciting Cause: `Exposure to cold dry wind`.
3. **Step 3 (Physical Generals):** `Hot dry skin alternating with chill, large cold-water gulps`.
4. **Step 4 (Mental Disposition):** `Acute panic, fear of suffocation/death, anxious tossing`.
5. **Step 5 (Miasm & Rx):** Repertorize `restlessness, dry cough, fear, cold wind` → verify **Aconitum napellus** vs Belladonna/Spongia → Prescribe `Aconitum napellus 30C` every 2h for 3 doses; counsel against camphor/mint antidotes.

### Example B — Chronic Gastric Acidosis (5-Step Wizard)
- **Modalities:** Worse `morning, coffee, spicy meals, 3 AM waking`; Better `short nap, warmth`.
- **Mental:** `Driven, irritable when interrupted, noise/light sensitive`.
- **Repertorize:** `heartburn, morning, stimulants, irritable` → confirm **Nux vomica** (`30C` or `LM 0/1`) → evaluate Day 14 follow-up via **Hering's Law** (`ART-003` & `ART-010`).

*(See `ART-008`, `ART-009`, and `ART-010` inside the app under **Organon & Articles → Clinical Advisories** for full worked templates.)*

---

## 3. CLI Reference (`cli\homeopathy.exe`)

| Command | Syntax | Description |
|---|---|---|
| **Status / Doctor** | `homeopathy status [--json]` / `homeopathy doctor [--json]` | System telemetry, dataset counts, and storage integrity checks. |
| **Materia Medica** | `homeopathy remedy [NAME] [--full] [--json]` | List all 104 remedies or inspect a monograph (supports Latin abbreviations). |
| **Bedside Repertory** | `homeopathy affliction [NAME] [--json]` | List all 145 conditions or view differential choices and dosage. |
| **Repertorizer** | `homeopathy repertorize "sym1,sym2" [--must X] [--exclude Y] [-l N] [--json]` | Score and rank candidate remedies across Materia Medica & Bedside Repertory. |
| **Smart Search** | `homeopathy search <QUERY> [--scope all\|remedy\|affliction\|organon\|article\|note] [-l N] [--json]` | Unicode-safe keyword search across all libraries. |
| **Organon & Articles** | `homeopathy organon [SEC-01] [--json]` / `homeopathy articles [ART-008] [--json]` | Read the 22 Organon digest sections or 12 monographs (`ART-001`–`ART-012`). |
| **Reference Docs** | `homeopathy principles\|bibliography\|disclaimer [--json]` | Display foundational principles, public-domain sources, and medical disclaimer. |
| **Study Notes** | `homeopathy notes [list\|show <ID>\|add <TEXT> -t TITLE -c CAT\|delete <ID>\|dedupe] [--json]` | Manage clinical study notes under `%APPDATA%\HomeopathyStudio\clinical_notes.json`. |
| **Patient Cases** | `homeopathy cases [list\|show <ID>\|add --name ...\|delete <ID>\|backup <FILE>\|restore <FILE>] [--json]` | Manage patient case dossiers from the CLI. |

---

## 4. Local Storage Paths & Backup
- **GUI Database (SQLite):** `%LOCALAPPDATA%\HomeopathyStudio\homeopathy_studio.db`
- **CLI JSON Store:** `%APPDATA%\HomeopathyStudio\clinical_notes.json` and `patient_cases.json`
- **Portable Backups:** Use `Backup & Restore` in the GUI or `homeopathy cases backup <path.json>` in the CLI.
