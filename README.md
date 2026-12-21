
<!-- visual:start -->
<p align="center">
  <img src="assets/readme/card.svg" alt="Homeopathy: 100% Offline Hahnemannian Materia Medica, Differential Repertorizer, Organon of Medicine &amp; Case Journal Standalone zero-dependency Rust binaries (homeopathy.exe &amp; Homeopathy_GUI.exe) with all datasets and UI assets compressed inside - requiring zero external Python, Flask, or data folders at runtime." width="100%">
</p>
<!-- visual:end -->
<div align="center">

<h1>Homeopathy Clinical Knowledge Studio</h1>

<p><strong>100% Offline Hahnemannian Materia Medica, Differential Repertorizer, Organon of Medicine &amp; Case Journal</strong><br />
Standalone zero-dependency Rust binaries (<code>homeopathy.exe</code> &amp; <code>Homeopathy_GUI.exe</code>) with all datasets and UI assets compressed inside — requiring zero external Python, Flask, or data folders at runtime.</p>

<p>
  <img src="https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011-0078D7?style=for-the-badge&logo=windows&logoColor=white" alt="Windows 10/11" />
  <img src="https://img.shields.io/badge/Rust-CLI%20(0%20Crates)-CE422B?style=for-the-badge&logo=rust&logoColor=white" alt="Rust Zero Dependencies" />
  <img src="https://img.shields.io/badge/Python-Flask%20%2B%20SQLite-107C10?style=for-the-badge&logo=flask&logoColor=white" alt="Flask SQLite" />
  <img src="https://img.shields.io/badge/Network-100%25%20Offline-744DA9?style=for-the-badge" alt="100% Offline" />
  <img src="assets/readme/badge-licence.svg" alt="Licence: PolyForm Noncommercial 1.0.0" />
</p>

</div>

---

**Licence:** PolyForm Noncommercial 1.0.0. See `LICENSE`.

## Core Capabilities

- **Bedside Materia Medica (`homeopathy remedy`):** 104 classical remedies with up to 21 organ/symptom spheres, modalities, potencies, and associated conditions — cleaned of all legacy placeholder artifacts.
- **Clinical Afflictions Repertory (`homeopathy affliction`):** 145 clinical conditions with up to 7 differential remedy slots per condition, dosage guidelines, and clinical safety notes.
- **Grade-Weighted Multi-Symptom Repertorizer (`homeopathy repertorize`):** Scores and ranks candidate remedies across multiple symptoms/modalities with `--must` and `--exclude` filters.
- **Organon of Medicine & Clinical Advisories (`organon`, `articles`):** Embedded 22-section study digest of Samuel Hahnemann's *Organon of Medicine (6th Ed., summarizing § 1–291)* and 12 clinical, software-workflow, and worked case-taking monographs (`ART-001`–`ART-012`) by Dr. Sohil Momin.
- **Cross-Library Smart Search (`search`):** Unicode-safe keyword search across Materia Medica, Bedside Repertory, Organon, Clinical Advisories, and Study Notes.
- **5-Step Hahnemannian Case-Taking Wizard & SQLite Journal:** Records 30-field patient dossiers and study notes locally (`%LOCALAPPDATA%\HomeopathyStudio\homeopathy_studio.db`), with JSON backup/restore, formula-safe CSV export, `@media print` monograph/dossier printing, 5 visual themes, and a hidable developer Studio Log.

---

## CLI Quick Reference

```powershell
homeopathy status --json
homeopathy doctor --json
homeopathy remedy "Aconitum" --json
homeopathy affliction "Acidosis" --json
homeopathy repertorize "stinging,edema,heat" --exclude sulphur --json
homeopathy search "Hering" --scope article --json
homeopathy organon SEC-13
homeopathy articles ART-001
homeopathy notes list
homeopathy notes add -t "Acute Case" -c "Fever" "Sudden onset after cold wind."
homeopathy notes dedupe
homeopathy cases list
```

---

## Policies & Docs
- [User & CLI Reference Guide](docs/USER_AND_CLI_GUIDE.md)
- [Exhaustive Enhancement Plan (Public-Domain Roadmap)](docs/EXHAUSTIVE_ENHANCEMENT_PLAN.md)
- [Enhancement & Reconstruction Summary](docs/ENHANCEMENT_PLAN.md)
- [REA Audit & Defect Remediation Report](docs/REA_AUDIT_REPORT.md)
- [Medical & Educational Disclaimer](DISCLAIMER.md)
- [Privacy Policy](PRIVACY.md)
- [Security Policy](SECURITY.md)
- [Changelog](CHANGELOG.md)
- [License](LICENSE)