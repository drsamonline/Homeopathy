# Security Policy

1. **Localhost Binding Only:** The Flask server binds strictly to `127.0.0.1` and sends `Cache-Control: no-store` on `/api/*`.
2. **CSV Formula-Injection Neutralization:** Case exports (`export.csv`) prefix cells beginning with `=`, `+`, `-`, `@`, `\t`, or `\r` with `'` before serialization.
3. **Command & UTF-8 Hygiene:** The Rust CLI validates arguments against control characters (`\0`, `\r`, `\n`), spawns subprocesses without `cmd /c`, and performs Unicode char-boundary-safe snippet extraction without panics.
4. **No Arbitrary File Overwrite:** Backup and restore endpoints parse and validate structured JSON schemas before persisting to SQLite.
