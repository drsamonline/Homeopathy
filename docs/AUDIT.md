# Audit — Homeopathy Clinical Knowledge Studio

**Repository:** https://github.com/drsamonline/Homeopathy
**Audit date:** 2026-12-18
**Version audited:** 3.0.0
**Auditor:** static analysis + test execution where the toolchain allowed

## How this audit was run

| Check | Tool | Result |
| --- | --- | --- |
| Repository cloned from GitHub and compared with the delivered archive | `git clone` | matches |
| All JSON config and data files parsed | `python json.load` | all files parsed, 0 invalid |
| Python byte-compiled | `python -m py_compile` | no syntax errors |
| Python linted | `ruff check` (default rules) | clean after autofix |
| Python test suite | `pytest gui/tests` | 4 skipped on Linux (needs the compiled CLI); expected to pass on Windows |
| Workflow YAML parsed | `yaml.safe_load` | all workflows valid |
| Repository's own doc guard | `docs/check_docs.py` | passes |
| Rust compiled / tested | `cargo test` | **not run** |
| .NET compiled / tested | `dotnet build` / `dotnet test` | **not run** |

### What could not be verified here, and why

The audit ran on Linux with no Rust toolchain, no .NET SDK and no C compiler, and the
sandbox cannot reach `static.rust-lang.org` or `dot.net`. So:

- **No `cargo build`, `cargo test`, `cargo clippy` or `dotnet build` was executed.** Any statement
  below about Rust or C# behaviour comes from reading the code, not from running it.
- **No Windows behaviour was observed.** WPF windows, `winpeshl.ini`, registry writes, WMI
  queries and `winget`/`officec2rclient` interactions are all outside what this environment can run.
- The first GitHub Actions run on `windows-latest` is the real proof for anything compiled.

Where a claim rests on reading code rather than running it, the finding says so.

## Verified findings

- **A real CI defect, now fixed.** The `flask-gui-and-docs` job ran `pytest gui/tests` on a
  fresh runner, but the fixture in `gui/tests/test_homeopathy_gui.py` drives
  `cli/homeopathy.exe`. That binary is built in the *other* job, on a different runner, and was
  never handed over. Every GUI test therefore failed with `assert 1 == 0` on `/api/status`.
  Reproduced here by running the suite without the binary: 4 failed.
  Two changes: the Rust job now uploads `homeopathy.exe` as an artifact and the GUI job downloads
  it into `cli/`; and the fixture skips with a clear reason when the binary is absent, so a Linux
  contributor gets a skip rather than a false failure. Re-run: 4 skipped locally, and the CI path
  now supplies the binary.
- **No release workflow existed** while all five sibling projects had one. Added
  `.github/workflows/release.yml` matching the family: build, test, stage, checksum, publish.
- `python docs/check_docs.py` — 21 required files, all links resolve.
- `ruff check` — 4 findings, all mechanical. Autofixed.
- All 7 data files (`remedies.json`, `afflictions.json`, `organon.json`, `articles.json`, …) parse
  cleanly.
- `scripts/build_release.ps1` had the same hardcoded developer paths; replaced with portable
  detection. It also calls `scripts/pack_assets.py` before `cargo build`, which is correct — the
  `.lz` assets must be regenerated or the embedded UI is stale.

## Observations from reading the code

- The Rust CLI is the real product: **8 test functions**, an embedded compressed asset bundle,
  and a `server.rs` that serves the same UI the Flask app serves. That dual-serving arrangement is
  a maintenance liability — two code paths for one interface.
- The licence is **PolyForm Noncommercial 1.0.0**, unlike the MIT used by the rest of the fleet.
  That is a deliberate choice for clinical content, but it means the code cannot be reused by a
  commercial project and must be stated plainly in the README (it is in the badge, which helps).
- 104 remedies, 145 afflictions, 22 Organon sections, 12 articles — all asserted in the test suite
  against `/api/status`, so the counts are enforced rather than merely documented.

## Risks worth tracking

1. **Clinical safety language.** A repertoriser that ranks remedies must not read as a
   prescribing tool. `DISCLAIMER.md` exists; make sure the ranked output itself carries the
   qualifier, not just the footer of the README.
2. **Two servers, one UI.** `server.rs` and the Flask app serve the same interface. A change in
   one will drift from the other. Pick one as canonical and make the other a thin wrapper.
3. **Data provenance.** The materia medica content needs a stated source and edition per entry if
   this is ever shared publicly. Currently the JSON is the source of truth with no citation field.

## Changed in this pass

- Fixed the CI artifact handoff and added a skip guard so the suite is honest on non-Windows.
- Added `.github/workflows/release.yml`.
- `scripts/build_release.ps1`: hardcoded toolchain paths replaced with portable detection.
- Import order modernised (ruff autofix); removed two stale `noqa` directives.
- Added `docs/AUDIT.md` and `docs/PLAN.md`.

## Not verified — test these on Windows

1. `cargo test` on Windows — 8 tests.
2. `pytest gui/tests -v` **with** `cli/homeopathy.exe` present, which is the real assertion set
   (status counts, doctor health, repertoriser scoring, case CRUD, CSV safety).
3. `scripts/pack_assets.py` then a release build, to confirm the embedded UI matches `gui/`.
4. The repertoriser output against a known case, checked by a clinician for plausibility.

