from __future__ import annotations

import json
import sys
from pathlib import Path

import pytest

GUI_DIR = Path(__file__).resolve().parents[1]
if str(GUI_DIR) not in sys.path:
    sys.path.insert(0, str(GUI_DIR))

from app import create_app
from homeopathy_store import HomeopathyRunner, LocalClinicalStore, csv_safe_cell


@pytest.fixture()
def client(tmp_path: Path):
    db_path = tmp_path / "test_studio.db"
    exe = Path(__file__).resolve().parents[2] / "cli" / "homeopathy.exe"
    if not exe.is_file():
        pytest.skip(
            f"GUI tests drive the compiled CLI, which is missing at {exe}; "
            "run `cargo build --release` in cli/ first (CI uploads it as an artifact)"
        )
    app = create_app(
        runner=HomeopathyRunner(str(exe)),
        db_path=db_path,
        import_legacy=False,
    )
    app.config["TESTING"] = True
    with app.test_client() as test_client:
        yield test_client


def test_index_and_status_routes(client):
    resp = client.get("/")
    assert resp.status_code == 200
    assert b"Homeopathy Clinical Knowledge Studio" in resp.data
    assert b'id="log-panel" hidden' in resp.data
    assert b'id="btn-toggle-log"' in resp.data

    st = client.get("/api/status").get_json()
    assert st["exit_code"] == 0
    assert st["data"]["remedies_count"] == 104
    assert st["data"]["afflictions_count"] == 145
    assert st["data"]["organon_sections"] == 22
    assert st["data"]["articles_count"] == 12

    doc = client.get("/api/doctor").get_json()
    assert doc["exit_code"] == 0
    assert doc["data"]["healthy"] is True
    assert doc["data"]["zero_placeholders"] is True


def test_knowledge_base_search_and_repertorizer(client):
    rems = client.get("/api/remedies?q=aconit").get_json()
    assert any(r["homeo_name"] == "Aconitum napellus" for r in rems["remedies"])

    detail = client.get("/api/remedy/Acetic%20acid").get_json()
    assert detail["remedy"]["HomeoName"] == "Acetic acid"
    assert "***" not in json.dumps(detail)

    aff = client.get("/api/affliction/Acidosis").get_json()
    assert aff["affliction"]["affliction"] == "Acidosis"
    assert len(aff["affliction"]["remedies"]) >= 5

    rep = client.post("/api/repertorize", json={"terms": ["stinging", "edema"]}).get_json()
    assert rep["exit_code"] == 0
    candidates = rep["data"]["candidates"]
    assert len(candidates) >= 1
    assert any("Apis" in c["homeo_name"] for c in candidates[:3])

    org = client.get("/api/organon/SEC-01").get_json()
    assert org["section"]["section_id"] == "SEC-01"

    art = client.get("/api/articles/ART-001").get_json()
    assert art["article"]["id"] == "ART-001"
    guide = client.get("/api/articles/ART-009").get_json()
    assert guide["article"]["author"] == "Dr. Sohil Momin"
    assert "Aconitum" in guide["article"]["content"]


def test_cases_crud_backup_restore_and_csv_safety(client):
    bad = client.post("/api/cases", json={"age": "30"})
    assert bad.status_code == 400

    created = client.post(
        "/api/cases",
        json={
            "patient_name": "=FormulaPatient",
            "age": "29",
            "gender": "Female",
            "chief_complaint": "Migraine",
            "simillimum": "Belladonna",
            "potency_schedule": "30C",
        },
    )
    assert created.status_code == 201
    cid = created.get_json()["case"]["id"]

    listed = client.get("/api/cases").get_json()["cases"]
    assert len(listed) == 1
    assert listed[0]["id"] == cid

    csv_resp = client.get("/api/cases/export.csv")
    assert csv_resp.status_code == 200
    assert "'=FormulaPatient" in csv_resp.get_data(as_text=True)
    assert csv_safe_cell("+cmd") == "'+cmd"

    backup_resp = client.get("/api/cases/backup.json")
    backup_data = json.loads(backup_resp.get_data(as_text=True))
    assert len(backup_data) == 1

    assert client.delete(f"/api/cases/{cid}").status_code == 200
    assert client.get("/api/cases").get_json()["cases"] == []

    restored = client.post("/api/cases/restore", json={"cases": backup_data}).get_json()
    assert restored["restored"] == 1
    assert len(client.get("/api/cases").get_json()["cases"]) == 1

    # Verify SQLite Patient Cases are included in unified /api/search
    case_search = client.get("/api/search?q=Migraine").get_json()
    assert any(h["source_type"] == "Patient Case" for h in case_search["data"]["results"])


def test_notes_and_config_persistence(client, tmp_path: Path):
    client.post("/api/notes", json={"title": "Dup", "category": "Acute", "content": "Same content"})
    client.post("/api/notes", json={"title": "Dup", "category": "Acute", "content": "Same content"})
    assert len(client.get("/api/notes").get_json()["notes"]) == 2

    deduped = client.post("/api/notes/dedupe").get_json()
    assert deduped["removed"] == 1
    notes = client.get("/api/notes").get_json()["notes"]
    assert len(notes) == 1

    # Verify note editing
    nid = notes[0]["id"]
    upd = client.put(f"/api/notes/{nid}", json={"title": "Updated Note", "category": "Acute", "content": "Updated body"}).get_json()["note"]
    assert upd["title"] == "Updated Note"

    # Verify SQLite Study Notes are included in unified /api/search
    note_search = client.get("/api/search?q=Updated%20body&scope=note").get_json()
    assert any(h["source_type"] == "Clinical Note" and h["primary_name"] == "Updated Note" for h in note_search["data"]["results"])

    cfg = client.post("/api/config", json={"theme": "royal-navy", "font_size": "15px"}).get_json()["config"]
    assert cfg["theme"] == "royal-navy"
    assert cfg["font_size"] == "15px"

    store = LocalClinicalStore(tmp_path / "direct.db", import_legacy=False)
    assert store.get_config()["theme"] == "aero-teal"
