from __future__ import annotations

import csv
import io
import json
import os
import sqlite3
import subprocess
import sys
import time
from collections.abc import Iterator
from contextlib import contextmanager
from datetime import date
from pathlib import Path
from typing import Any

_CREATE_NO_WINDOW = 0x08000000 if sys.platform == "win32" else 0

CASE_FIELDS = [
    "id",
    "patient_name",
    "age",
    "gender",
    "contact",
    "occupation",
    "consultation_date",
    "chief_complaint",
    "location_sensation",
    "aggravations",
    "ameliorations",
    "concomitants",
    "exciting_cause",
    "thermal_state",
    "thirst_appetite",
    "cravings_aversions",
    "sleep_dreams",
    "perspiration_discharges",
    "bowel_bladder",
    "temperament",
    "fears_anxieties",
    "consolation_reaction",
    "emotional_stress",
    "memory_concentration",
    "mood_fluctuations",
    "miasm_history",
    "simillimum",
    "potency_schedule",
    "follow_up_notes",
    "status",
    "dietary_guidance",
]


def default_db_path() -> Path:
    local_app = os.environ.get("LOCALAPPDATA") or str(Path.home() / "AppData" / "Local")
    return Path(local_app) / "HomeopathyStudio" / "homeopathy_studio.db"


def legacy_appdata_dir() -> Path:
    appdata = os.environ.get("APPDATA") or str(Path.home() / "AppData" / "Roaming")
    return Path(appdata) / "HomeopathyStudio"


def resolve_homeopathy_binary(explicit: str | None = None) -> str:
    if explicit:
        return explicit
    here = Path(__file__).resolve().parent
    candidates = [
        here / "homeopathy.exe",
        here.parent / "cli" / "homeopathy.exe",
        here.parent / "cli" / "target" / "x86_64-pc-windows-gnullvm" / "release" / "homeopathy.exe",
        here.parent / "cli" / "target" / "release" / "homeopathy.exe",
    ]
    for path in candidates:
        if path.is_file():
            return str(path)
    return "homeopathy.exe"


def is_safe_arg(value: str) -> bool:
    cleaned = value.strip()
    return bool(cleaned) and "\0" not in cleaned and "\n" not in cleaned and "\r" not in cleaned


def csv_safe_cell(raw: Any) -> str:
    text = "" if raw is None else str(raw)
    if text.startswith(("=", "+", "-", "@", "\t", "\r")):
        return f"'{text}"
    return text


class HomeopathyRunner:
    def __init__(self, exe_path: str | None = None) -> None:
        self.exe_path = resolve_homeopathy_binary(exe_path)

    def _run_raw(self, args: list[str]) -> tuple[int, str, str]:
        try:
            proc = subprocess.run(
                [self.exe_path, *args],
                capture_output=True,
                text=True,
                encoding="utf-8",
                errors="replace",
                timeout=30,
                check=False,
                creationflags=_CREATE_NO_WINDOW,
            )
            return proc.returncode, proc.stdout, proc.stderr
        except OSError as exc:
            return 1, "", f"Failed launching {self.exe_path}: {exc}"
        except subprocess.TimeoutExpired:
            return 1, "", "Command timed out after 30s"

    def run_json(self, args: list[str]) -> tuple[int, Any]:
        code, stdout, stderr = self._run_raw([*args, "--json"])
        if not stdout.strip():
            return code, {"error": stderr.strip() or "Empty CLI JSON output"}
        try:
            return code, json.loads(stdout)
        except json.JSONDecodeError as exc:
            return 1, {"error": f"Invalid JSON from CLI: {exc}"}


class LocalClinicalStore:
    def __init__(self, db_path: Path | None = None, import_legacy: bool = True) -> None:
        self.db_path = db_path or default_db_path()
        self.db_path.parent.mkdir(parents=True, exist_ok=True)
        self._init_schema()
        if import_legacy:
            self._import_legacy_if_empty()

    @contextmanager
    def _tx(self) -> Iterator[sqlite3.Connection]:
        conn = sqlite3.connect(str(self.db_path), timeout=10)
        conn.row_factory = sqlite3.Row
        try:
            with conn:
                yield conn
        finally:
            conn.close()

    def _init_schema(self) -> None:
        with self._tx() as conn:
            conn.execute(
                """
                CREATE TABLE IF NOT EXISTS settings (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                )
                """
            )
            conn.execute(
                """
                CREATE TABLE IF NOT EXISTS patient_cases (
                    id TEXT PRIMARY KEY,
                    patient_name TEXT NOT NULL,
                    age TEXT NOT NULL DEFAULT '',
                    gender TEXT NOT NULL DEFAULT '',
                    contact TEXT NOT NULL DEFAULT '',
                    occupation TEXT NOT NULL DEFAULT '',
                    consultation_date TEXT NOT NULL,
                    chief_complaint TEXT NOT NULL DEFAULT '',
                    location_sensation TEXT NOT NULL DEFAULT '',
                    aggravations TEXT NOT NULL DEFAULT '',
                    ameliorations TEXT NOT NULL DEFAULT '',
                    concomitants TEXT NOT NULL DEFAULT '',
                    exciting_cause TEXT NOT NULL DEFAULT '',
                    thermal_state TEXT NOT NULL DEFAULT '',
                    thirst_appetite TEXT NOT NULL DEFAULT '',
                    cravings_aversions TEXT NOT NULL DEFAULT '',
                    sleep_dreams TEXT NOT NULL DEFAULT '',
                    perspiration_discharges TEXT NOT NULL DEFAULT '',
                    bowel_bladder TEXT NOT NULL DEFAULT '',
                    temperament TEXT NOT NULL DEFAULT '',
                    fears_anxieties TEXT NOT NULL DEFAULT '',
                    consolation_reaction TEXT NOT NULL DEFAULT '',
                    emotional_stress TEXT NOT NULL DEFAULT '',
                    memory_concentration TEXT NOT NULL DEFAULT '',
                    mood_fluctuations TEXT NOT NULL DEFAULT '',
                    miasm_history TEXT NOT NULL DEFAULT '',
                    simillimum TEXT NOT NULL DEFAULT '',
                    potency_schedule TEXT NOT NULL DEFAULT '',
                    follow_up_notes TEXT NOT NULL DEFAULT '',
                    status TEXT NOT NULL DEFAULT 'Active - Evaluation',
                    dietary_guidance TEXT NOT NULL DEFAULT '',
                    updated_at INTEGER NOT NULL DEFAULT 0
                )
                """
            )
            conn.execute(
                """
                CREATE TABLE IF NOT EXISTS clinical_notes (
                    id TEXT PRIMARY KEY,
                    title TEXT NOT NULL,
                    note_date TEXT NOT NULL,
                    category TEXT NOT NULL DEFAULT 'General',
                    content TEXT NOT NULL,
                    created_at INTEGER NOT NULL DEFAULT 0
                )
                """
            )

    def _import_legacy_if_empty(self) -> None:
        legacy_dir = legacy_appdata_dir()
        if not legacy_dir.is_dir():
            return
        with self._tx() as conn:
            note_count = conn.execute("SELECT COUNT(*) FROM clinical_notes").fetchone()[0]
            notes_file = legacy_dir / "clinical_notes.json"
            if note_count == 0 and notes_file.is_file():
                try:
                    raw = json.loads(notes_file.read_text(encoding="utf-8"))
                    seen: set[tuple[str, str, str]] = set()
                    if isinstance(raw, list):
                        for idx, item in enumerate(raw):
                            if not isinstance(item, dict):
                                continue
                            title = str(item.get("title") or "Clinical Consultation").strip()
                            cat = str(item.get("category") or "General").strip()
                            content = str(item.get("content") or "").replace("\r\n", "\n").strip()
                            if not content:
                                continue
                            sig = (title.lower(), cat.lower(), content)
                            if sig in seen:
                                continue
                            seen.add(sig)
                            nid = str(item.get("id") or f"note-imp-{idx}")
                            ndate = str(item.get("date") or date.today().isoformat())
                            conn.execute(
                                """
                                INSERT OR IGNORE INTO clinical_notes (id, title, note_date, category, content, created_at)
                                VALUES (?, ?, ?, ?, ?, ?)
                                """,
                                (nid, title, ndate, cat, content, int(time.time() * 1000) - idx),
                            )
                except (OSError, json.JSONDecodeError):
                    pass

            case_count = conn.execute("SELECT COUNT(*) FROM patient_cases").fetchone()[0]
            cases_file = legacy_dir / "patient_cases.json"
            if case_count == 0 and cases_file.is_file():
                try:
                    raw_cases = json.loads(cases_file.read_text(encoding="utf-8"))
                    if isinstance(raw_cases, list):
                        for item in raw_cases:
                            if isinstance(item, dict) and str(item.get("patient_name", "")).strip():
                                self._upsert_case_conn(conn, item)
                except (OSError, json.JSONDecodeError):
                    pass

    def get_config(self) -> dict[str, Any]:
        defaults: dict[str, Any] = {
            "theme": "aero-teal",
            "font_size": "13px",
            "practitioner": "Dr. Sohil Momin",
            "clinic_name": "Homeopathy Clinical Knowledge Studio",
            "default_potency": "30C",
        }
        with self._tx() as conn:
            for row in conn.execute("SELECT key, value FROM settings"):
                try:
                    defaults[row["key"]] = json.loads(row["value"])
                except json.JSONDecodeError:
                    defaults[row["key"]] = row["value"]
        return defaults

    def save_config(self, payload: dict[str, Any]) -> dict[str, Any]:
        allowed = {"theme", "font_size", "practitioner", "clinic_name", "default_potency"}
        with self._tx() as conn:
            for key, val in payload.items():
                if key not in allowed:
                    continue
                conn.execute(
                    "INSERT INTO settings (key, value) VALUES (?, ?) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
                    (key, json.dumps(val)),
                )
        return self.get_config()

    def list_cases(self, query: str = "", status_filter: str = "") -> list[dict[str, Any]]:
        sql = "SELECT * FROM patient_cases WHERE 1=1"
        params: list[Any] = []
        if status_filter and status_filter.lower() != "all":
            sql += " AND LOWER(status) LIKE ?"
            params.append(f"%{status_filter.strip().lower()}%")
        if query:
            like = f"%{query.strip().lower()}%"
            sql += " AND (LOWER(patient_name) LIKE ? OR LOWER(chief_complaint) LIKE ? OR LOWER(simillimum) LIKE ? OR LOWER(id) LIKE ?)"
            params.extend([like, like, like, like])
        sql += " ORDER BY updated_at DESC, consultation_date DESC"
        with self._tx() as conn:
            rows = conn.execute(sql, params).fetchall()
            return [dict(r) for r in rows]

    def get_case(self, case_id: str) -> dict[str, Any] | None:
        with self._tx() as conn:
            row = conn.execute("SELECT * FROM patient_cases WHERE id = ?", (case_id,)).fetchone()
            return dict(row) if row else None

    def _upsert_case_conn(self, conn: sqlite3.Connection, payload: dict[str, Any]) -> dict[str, Any]:
        case_id = str(payload.get("id") or "").strip()
        if not case_id:
            case_id = f"CASE-{int(time.time() * 1000)}"
        cdate = str(payload.get("consultation_date") or "").strip() or date.today().isoformat()
        status = str(payload.get("status") or "").strip() or "Active - Evaluation"
        record = {f: str(payload.get(f) or "").strip() for f in CASE_FIELDS}
        record["id"] = case_id
        record["consultation_date"] = cdate
        record["status"] = status
        now_ms = int(time.time() * 1000)

        cols = ", ".join(CASE_FIELDS) + ", updated_at"
        placeholders = ", ".join(["?"] * (len(CASE_FIELDS) + 1))
        updates = ", ".join(f"{f}=excluded.{f}" for f in CASE_FIELDS if f != "id") + ", updated_at=excluded.updated_at"
        values = [record[f] for f in CASE_FIELDS] + [now_ms]
        conn.execute(
            f"INSERT INTO patient_cases ({cols}) VALUES ({placeholders}) ON CONFLICT(id) DO UPDATE SET {updates}",
            values,
        )
        row = conn.execute("SELECT * FROM patient_cases WHERE id = ?", (case_id,)).fetchone()
        return dict(row)

    def save_case(self, payload: dict[str, Any]) -> dict[str, Any]:
        if not str(payload.get("patient_name") or "").strip():
            raise ValueError("Patient name is required.")
        with self._tx() as conn:
            return self._upsert_case_conn(conn, payload)

    def delete_case(self, case_id: str) -> bool:
        with self._tx() as conn:
            cur = conn.execute("DELETE FROM patient_cases WHERE id = ?", (case_id,))
            return cur.rowcount > 0

    def import_cases_json(self, items: list[dict[str, Any]]) -> int:
        imported = 0
        with self._tx() as conn:
            for item in items:
                if isinstance(item, dict) and str(item.get("patient_name") or "").strip():
                    self._upsert_case_conn(conn, item)
                    imported += 1
        return imported

    def export_cases_csv(self) -> str:
        cases = self.list_cases()
        buf = io.StringIO()
        writer = csv.writer(buf)
        writer.writerow([
            "Case ID", "Date", "Patient Name", "Age", "Gender",
            "Chief Complaint", "Aggravations", "Ameliorations",
            "Thermal State", "Miasm History", "Simillimum", "Potency", "Status",
        ])
        for c in cases:
            writer.writerow([
                csv_safe_cell(c.get("id")),
                csv_safe_cell(c.get("consultation_date")),
                csv_safe_cell(c.get("patient_name")),
                csv_safe_cell(c.get("age")),
                csv_safe_cell(c.get("gender")),
                csv_safe_cell(c.get("chief_complaint")),
                csv_safe_cell(c.get("aggravations")),
                csv_safe_cell(c.get("ameliorations")),
                csv_safe_cell(c.get("thermal_state")),
                csv_safe_cell(c.get("miasm_history")),
                csv_safe_cell(c.get("simillimum")),
                csv_safe_cell(c.get("potency_schedule")),
                csv_safe_cell(c.get("status")),
            ])
        return buf.getvalue()

    def list_notes(self, query: str = "") -> list[dict[str, Any]]:
        sql = "SELECT id, title, note_date AS date, category, content FROM clinical_notes"
        params: list[Any] = []
        if query:
            like = f"%{query.strip().lower()}%"
            sql += " WHERE LOWER(title) LIKE ? OR LOWER(category) LIKE ? OR LOWER(content) LIKE ?"
            params.extend([like, like, like])
        sql += " ORDER BY created_at DESC, note_date DESC"
        with self._tx() as conn:
            rows = conn.execute(sql, params).fetchall()
            return [dict(r) for r in rows]

    def add_note(self, title: str, category: str, content: str) -> dict[str, Any]:
        clean_content = content.replace("\r\n", "\n").strip()
        if not clean_content:
            raise ValueError("Note content is required.")
        clean_title = title.strip() or "Clinical Consultation"
        clean_cat = category.strip() or "General"
        now_ms = int(time.time() * 1000)
        nid = f"note-{now_ms}"
        today = date.today().isoformat()
        with self._tx() as conn:
            conn.execute(
                "INSERT INTO clinical_notes (id, title, note_date, category, content, created_at) VALUES (?, ?, ?, ?, ?, ?)",
                (nid, clean_title, today, clean_cat, clean_content, now_ms),
            )
        return {"id": nid, "title": clean_title, "date": today, "category": clean_cat, "content": clean_content}

    def delete_note(self, note_id: str) -> bool:
        with self._tx() as conn:
            cur = conn.execute("DELETE FROM clinical_notes WHERE id = ?", (note_id,))
            return cur.rowcount > 0

    def update_note(self, note_id: str, title: str, category: str, content: str) -> dict[str, Any] | None:
        clean_content = content.replace("\r\n", "\n").strip()
        if not clean_content:
            raise ValueError("Note content is required.")
        clean_title = title.strip() or "Clinical Consultation"
        clean_cat = category.strip() or "General"
        with self._tx() as conn:
            cur = conn.execute(
                "UPDATE clinical_notes SET title = ?, category = ?, content = ? WHERE id = ?",
                (clean_title, clean_cat, clean_content, note_id),
            )
            if cur.rowcount == 0:
                return None
            row = conn.execute(
                "SELECT id, title, note_date AS date, category, content FROM clinical_notes WHERE id = ?",
                (note_id,),
            ).fetchone()
            return dict(row) if row else None

    def dedupe_notes(self) -> int:
        with self._tx() as conn:
            rows = conn.execute(
                "SELECT id, title, category, content FROM clinical_notes ORDER BY created_at DESC"
            ).fetchall()
            seen: set[tuple[str, str, str]] = set()
            to_delete: list[str] = []
            for r in rows:
                sig = (
                    str(r["title"]).strip().lower(),
                    str(r["category"]).strip().lower(),
                    str(r["content"]).replace("\r\n", "\n").strip(),
                )
                if sig in seen:
                    to_delete.append(r["id"])
                else:
                    seen.add(sig)
            for nid in to_delete:
                conn.execute("DELETE FROM clinical_notes WHERE id = ?", (nid,))
            return len(to_delete)
