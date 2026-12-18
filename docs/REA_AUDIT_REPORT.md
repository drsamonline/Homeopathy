# Binary Inspection & Defect Remediation Report

## 1. Inspected Artifacts
- Legacy CLI binary: `_legacy_original/homeopathy.exe` (`1,097,216` bytes, PE32+ x86_64, `rustc` commit `0ef1bc386059596dada8fb65b50425aab2ea637a`)
- Legacy GUI binary: `_legacy_original/homeopathy-gui.exe` (`994,304` bytes, PE32+ x86_64, `SysListView32` / `common_ui` Win32 interface)
- Legacy JSON/TXT data: `_legacy_original/data/` (`remedies.json`, `afflictions.json`, `organon.json`, `articles.json`, `principles.txt`, `bibliography.txt`, `disclaimer.txt`)

## 2. Recovered Components & Capabilities
- **Data Schemas:**
  - `Remedy` (104 entries, 25 fields including `HomeoName`, `English`, `Potency`, `Affliction`, and 21 symptom spheres)
  - `RawAffliction` (145 entries, `Affliction`, `Dosage`, 7 differential remedy slots)
  - `OrganonSection` (22 sections covering § 1–291 of Hahnemann's *Organon of Medicine*, 6th Edition)
  - `ClinicalArticle` (7 monographs `ART-001`..`ART-007` by Dr. Sohil Momin)
  - `ClinicalNote` (`%APPDATA%\HomeopathyStudio\clinical_notes.json`)
  - `PatientCase` (30 fields across 5 Hahnemannian Case-Taking Wizard steps: Demographics, L-S-M-C Chief Complaints, Physical Generals, Mental/Emotional Disposition, Miasmatic Assessment & Prescription)
- **Legacy GUI Features:** 5 visual themes (`Aero Teal & Glass`, `Royal Navy Classic`, `Emerald Healing Sanctuary`, `Dark Modern Studio`, `Antique Parchment Heritage`), 4 font sizes, JSON backup/restore, `HOMEOPATHY_TEST_MODE` / `GUI_TEST_MODE`.

## 3. Defects Identified & Fixed in v3.0.0
| Defect | Evidence in Legacy Build / Data | Fix in v3.0.0 |
|---|---|---|
| Hardcoded fake date `2026-11-24` | Embedded string literal in `notes add` & Case Wizard | Replaced with Win32 `GetLocalTime` & `date.today()` |
| 609 asterisk fields in `remedies.json` | `remedy "Acetic acid"` printed `************` | Cleaned all fields; empty spheres omitted cleanly |
| 33 placeholder/non-remedy slots in `afflictions.json` | `"This space for rent."`, `"Caution"`, `****` | Stripped placeholder text; moved cautions to `ClinicalNote` |
| Duplicate notes in `clinical_notes.json` | Duplicate `note-003`/`note-004` & `note-1795540897`/`904` | Added `notes dedupe` & SQLite import deduplication |
| Missing CLI subcommands | `organon.json`, `articles.json`, `cases`, `doctor` absent in CLI | Implemented `organon`, `articles`, `cases`, `repertorize`, `doctor` |
| Multi-byte UTF-8 slice panic risk | `is not a char boundary` panic path on `§` / `—` | Char-index-based `make_snippet` verified by unit test |
| Legacy raw `SysListView32` GUI | Clunky row-click theme cycling, no print/CSV/SQLite | Rebuilt using Win10 Colourful Box Flask + SQLite GUI |
