# Changelog

## v3.0.0 (2026-12-14)
- Reconstructed and modernized `homeopathy.exe` and `Homeopathy_GUI.exe` in zero-dependency Rust (`0` external crates) + Win10 Colourful Box Flask/SQLite GUI.
- Fixed hardcoded fake date bug (`2026-11-24`) in both CLI `notes add` and GUI New Case Wizard using native Windows `GetLocalTime` and local ISO dates.
- Cleaned 609+ asterisk placeholder fields (`************`) in `remedies.json`, 33+ placeholder/non-remedy strings (`"This space for rent."`, `"Caution"`) in `afflictions.json`, CRLF artifacts, and spelling typos.
- Added Unicode char-boundary-safe snippet extraction in `search`.
- Added CLI subcommands `doctor`, `repertorize`, `organon`, `articles`, `notes show/delete/dedupe`, and `cases list/show/add/delete/backup/restore`.
- Replaced legacy raw Win32 `SysListView32` GUI with the unified Win10 Colourful Box Flask + SQLite GUI matching the portfolio suite (`WinForge`, `DriveVault`, `ClinicDesk`, `WinGetPro`).
