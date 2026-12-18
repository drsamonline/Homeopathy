# Homeopathy Clinical Knowledge Studio — Enhancement & Reconstruction Plan

## 1. Architecture Alignment with Portfolio Suite
Aligned `homoeopathy/` with the universal Windows utility architecture used across `WinForge_Control_Center`, `DriveVault_Smart_Rescue`, `ClinicDesk_Local_Companion`, and `WinGetPro_Suite`:
- **Zero-Crate Rust CLI (`cli/homeopathy.exe`):** Pure Rust `std` + Win32 kernel FFI (`GetLocalTime`, `GlobalMemoryStatusEx`), zero external crates, embedded cleaned datasets, full `--json` support.
- **Zero-Console Win32 Launcher (`gui/Homeopathy_GUI.exe`):** `#![windows_subsystem = "windows"]` launcher spawning the localhost Flask + SQLite GUI via `launch_gui.py` in Chromium/Edge `--app` mode (`CREATE_NO_WINDOW`).
- **Win10 Colourful Box Dashboard (`gui/`):** Topbar telemetry chips, 7 colorful action tiles, 7 workspace tabs (`Materia Medica`, `Bedside Repertory`, `Repertorizer`, `Organon & Articles`, `Patient Cases`, `Study Journal`, `Reference`), split monograph/dossier reader + live activity log, and modal workflows (5-step Hahnemannian Case-Taking Wizard, Backup/Restore, 5 Themes & Typography, System Doctor).

## 2. Error Fixes Implemented
1. **Hardcoded Date Bug (`2026-11-24`):** Replaced with live Windows `GetLocalTime` / epoch civil calendar date in CLI `notes add` & `cases add` and `date.today().isoformat()` / browser local ISO date in GUI.
2. **Dataset Hygiene:** Removed 609 asterisk placeholder strings (`************`) in `remedies.json`, 33 placeholder/non-remedy strings (`"This space for rent."`, `"Caution"`) in `afflictions.json`, normalized CRLF to LF, separated clinical cautions into `ClinicalNote`, and fixed spelling errors.
3. **Duplicate Note Prevention:** Added `notes dedupe` in CLI and `/api/notes/dedupe` in GUI, plus automatic deduplication when importing legacy `%APPDATA%\HomeopathyStudio\clinical_notes.json` into SQLite.
4. **Unicode-Safe Snippet Slicing:** Replaced byte-index slicing with char-boundary-safe slicing in `core::make_snippet` to eliminate multi-byte UTF-8 panics on `§`, `◆`, and `—`.
5. **CLI Feature Parity:** Added `doctor`, `repertorize`, `organon`, `articles`, `notes show/delete/dedupe`, and `cases list/show/add/delete/backup/restore`.
