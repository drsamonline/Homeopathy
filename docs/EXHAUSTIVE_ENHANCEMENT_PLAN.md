# Exhaustive Enhancement Plan (`Homeopathy Clinical Knowledge Studio`)

**Author:** Dr. Sohil Momin (`www.drsamonline.github.com`)  
**Content Policy:** Strictly **public-domain (pre-1929 / open-domain)** homeopathic classics and original clinical/software guides only. **Zero copyrighted repertories or proprietary materia medicas.**

---

## Phase 1 — Clean-Room Rust Rebuild & Unified GUI (**Shipped in v3.0.0**)
1. **Zero-Crate Rust CLI (`homeopathy.exe`) & Win32 Launcher (`Homeopathy_GUI.exe`):** Implemented pure-std Rust CLI + `#![windows_subsystem = "windows"]` launcher with `HOMEOPATHY_TEST_MODE` support.
2. **Data Hygiene & Defect Fixes:** Removed 609 asterisk placeholders, 33 non-remedy slots, 1990s promo strings, spelling typos, hardcoded `"2026-11-24"` date bugs, duplicate note IDs, and UTF-8 char-boundary slice risks.
3. **Win10 Colourful Box Flask + SQLite GUI:** 5 deduplicated action tiles, 7 workspace tabs, 5-step Hahnemannian Case-Taking Wizard, multi-symptom Repertorizer, JSON/CSV backup & restore, `@media print` dossiers, 5 visual themes, and a **hidable Developer/Activity Log** (collapsed by default).
4. **In-App Guides & Worked Case Examples:** Added `ART-008`–`ART-012` (User Guide, Acute & Chronic worked case-taking examples, public-domain polychrest comparisons, time/thermal/relationship reference) plus `docs/USER_AND_CLI_GUIDE.md`.

---

## Phase 2 — Public-Domain Classical Corpus Expansion
5. **Full Verbatim Organon of Medicine (6th Ed., Boericke 1922 Public-Domain Translation):**
   - Expand `organon.json` from the 22-section summary digest to include **all 291 individual aphorisms verbatim** (§ 1–291) alongside Dr. Momin's clinical summaries, with aphorism-number jump (`homeopathy organon §153`) and bookmarking in SQLite.
6. **William Boericke's *Pocket Manual of Homoeopathic Materia Medica & Repertory* (1927 Public Domain):**
   - Import the full open-domain Boericke Materia Medica (~680 remedies) and Boericke Repertory (~6,100 rubrics) into a dedicated public-domain corpus module (`boericke_mm.json`, `boericke_rep.json`) so every Bedside Repertory remedy links to a complete classical monograph without gaps.
7. **H.C. Allen's *Keynotes* (1898) & J.T. Kent's *Lectures* (1905) Cross-Links:**
   - Attach strictly public-domain keynote pearls and constitutional miasm notes per remedy, preserving exact historical citation and publication year.

---

## Phase 3 — Grade-Weighted Repertorisation & Remedy Relationships
8. **Boenninghausen / Kent Grade-Weighted Repertory Grid (`1 / 2 / 3` Grades):**
   - Replace simple keyword scoring with a true multi-rubric repertorisation matrix table: rubrics as rows, top candidate remedies as columns, showing printed grade (`1` plain, `2` italic, `3` bold), coverage count (`X/N` rubrics), total weighted score, and **Must-Have** / **Exclude** / **Thermal** filters.
9. **Interactive Remedy Relationship Explorer (Public-Domain Links):**
   - Show structured **Follows Well**, **Complementary**, **Antidotes**, and **Inimical** relationships directly inside every Remedy Monograph card using public-domain Boericke/Allen/Miller relationship tables.
10. **Thermal & Miasmatic Polarity Matrix:**
    - Filter repertorization candidates by **Chilly / Warm-Blooded / Ambithermal** polarity and **Psoric / Sycotic / Syphilitic** miasmatic affinity, quoting the classical source behind each classification.

---

## Phase 4 — Longitudinal Patient Follow-Up & Clinical Practice Tools
11. **Multi-Visit Follow-Up Timeline & Hering's Law Evaluator:**
    - Extend SQLite `patient_cases` with a linked `case_followups` table (`visit_date`, `remedy_given`, `potency`, `response_type` [Amelioration / Homeopathic Aggravation / New Symptoms / No Change], `hering_direction`, `next_plan`) rendered as a chronological timeline inside the Case Dossier.
12. **Side-by-Side Remedy Differential Comparator:**
    - Select any 2 or 3 remedies (e.g. `Aconitum` vs `Belladonna` vs `Bryonia`) to display a synchronized comparison table across **Mind**, **Modalities (Worse/Better)**, **Thermals**, **Thirst**, and **Characteristic Keynotes**.
13. **Case-to-Repertorizer One-Click Sync:**
    - Add a **"Send Case Symptoms to Repertorizer"** button on every Case Dossier that extracts `aggravations`, `ameliorations`, `thermal_state`, and `location_sensation` straight into the Repertorizer rubric basket.

---

## Phase 5 — Desktop Polish, Export & Verification Automation
14. **Printable Prescription (Rx) Sheet & Patient Care Card:**
    - Dedicated `@media print` prescription template showing Clinic Header, Patient Name/Age, Prescribed Remedy & Potency, Dosage Schedule, Dietary/Antidote Instructions (`ART-004`), and Follow-up Date — excluding confidential internal notes.
15. **Native `WebView2` Optional Host & Automated Browser E2E Suite:**
    - Optional `WebView2` wrapper for native titlebar/icon without browser dependency, plus headless Playwright tests validating all 7 tabs, collapsible log drawer, 5-step wizard, repertorizer grid, and `1366x768` responsive layout, plus SHA-256 `CHECKSUMS.txt` release packaging.
