# Privacy Policy (`Homeopathy Clinical Knowledge Studio`)

Homeopathy Clinical Knowledge Studio runs strictly offline on the local Windows workstation (`127.0.0.1`).

## Data Handling
- **Zero outbound telemetry or cloud sync:** Neither `homeopathy.exe` nor `Homeopathy_GUI.exe` opens outbound network connections or transmits patient dossiers, notes, or repertory queries.
- **Local storage only:** Patient case dossiers, study journal notes, and studio preferences are stored locally in `%LOCALAPPDATA%\HomeopathyStudio\homeopathy_studio.db` (and CLI JSON stores under `%APPDATA%\HomeopathyStudio\`).

## Retention & Erasure
- Users control all JSON/CSV backups exported from the Backup & Restore panel or CLI `cases backup`.
- Deleting `%LOCALAPPDATA%\HomeopathyStudio\` and `%APPDATA%\HomeopathyStudio\` permanently removes local case records and settings.
