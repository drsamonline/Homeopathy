from __future__ import annotations

import json
from pathlib import Path
from typing import Any

from flask import Flask, Response, jsonify, render_template, request

from homeopathy_store import (
    HomeopathyRunner,
    LocalClinicalStore,
    is_safe_arg,
)


def create_app(
    runner: Any | None = None,
    db_path: Path | None = None,
    exe_path: str | None = None,
    import_legacy: bool = True,
) -> Flask:
    app = Flask(__name__, template_folder="templates", static_folder="static")
    svc = runner or HomeopathyRunner(exe_path)
    store = LocalClinicalStore(db_path, import_legacy=import_legacy)

    @app.after_request
    def _no_cache(resp: Response) -> Response:
        if request.path.startswith("/api/"):
            resp.headers["Cache-Control"] = "no-store"
        return resp

    @app.get("/")
    def index():
        return render_template("index.html")

    @app.get("/api/status")
    def api_status():
        code, data = svc.run_json(["status"])
        return jsonify({"exit_code": code, "data": data}), (200 if code == 0 else 500)

    @app.get("/api/doctor")
    def api_doctor():
        code, data = svc.run_json(["doctor"])
        return jsonify({"exit_code": code, "data": data}), (200 if code == 0 else 500)

    @app.get("/api/config")
    def api_get_config():
        return jsonify({"config": store.get_config()})

    @app.post("/api/config")
    def api_save_config():
        payload = request.get_json(silent=True) or {}
        return jsonify({"config": store.save_config(payload)})

    @app.get("/api/remedies")
    def api_remedies():
        q = str(request.args.get("q") or "").strip().lower()
        code, data = svc.run_json(["remedy"])
        items = data if isinstance(data, list) else []
        if q:
            items = [
                r for r in items
                if q in str(r.get("homeo_name", "")).lower()
                or q in str(r.get("english", "")).lower()
                or q in str(r.get("affliction", "")).lower()
            ]
        return jsonify({"exit_code": code, "remedies": items})

    @app.get("/api/remedy/<path:name>")
    def api_remedy_detail(name: str):
        if not is_safe_arg(name):
            return jsonify({"error": "Invalid remedy name"}), 400
        code, data = svc.run_json(["remedy", name])
        return jsonify({"exit_code": code, "remedy": data}), (200 if code == 0 else 404)

    @app.get("/api/afflictions")
    def api_afflictions():
        q = str(request.args.get("q") or "").strip().lower()
        code, data = svc.run_json(["affliction"])
        items = data if isinstance(data, list) else []
        if q:
            items = [
                a for a in items
                if q in str(a.get("affliction", "")).lower()
                or any(
                    q in str(r.get("homeo_name", "")).lower() or q in str(r.get("symptom", "")).lower()
                    for r in (a.get("remedies") or [])
                )
            ]
        return jsonify({"exit_code": code, "afflictions": items})

    @app.get("/api/affliction/<path:name>")
    def api_affliction_detail(name: str):
        if not is_safe_arg(name):
            return jsonify({"error": "Invalid affliction name"}), 400
        code, data = svc.run_json(["affliction", name])
        return jsonify({"exit_code": code, "affliction": data}), (200 if code == 0 else 404)

    @app.get("/api/search")
    def api_search():
        q = str(request.args.get("q") or "").strip()
        scope = str(request.args.get("scope") or "all").strip().lower()
        try:
            limit = max(1, min(int(request.args.get("limit") or 30), 100))
        except ValueError:
            limit = 30
        if not is_safe_arg(q):
            return jsonify({"exit_code": 0, "data": {"query": "", "total_found": 0, "results": []}})
        if scope not in {"all", "remedy", "affliction", "organon", "article", "note"}:
            scope = "all"
        code, data = svc.run_json(["search", q, "--scope", scope, "--limit", str(limit)])
        if code != 0 or not isinstance(data, dict):
            return jsonify({"exit_code": code, "data": data}), 400

        results = list(data.get("results") or [])
        seen = {(r.get("source_type"), r.get("primary_name"), r.get("snippet")) for r in results}
        if scope in {"all", "note"}:
            for note in store.list_notes(query=q):
                snippet = " ".join(str(note.get("content") or "").split())[:140]
                key = ("Clinical Note", note.get("title"), snippet)
                if key not in seen:
                    seen.add(key)
                    results.append({
                        "source_type": "Clinical Note",
                        "primary_name": note.get("title", ""),
                        "secondary_name": note.get("date", ""),
                        "matched_field": note.get("category", "Journal"),
                        "snippet": snippet,
                    })
        if scope == "all":
            for case in store.list_cases(query=q):
                snippet = f"{case.get('chief_complaint', '')} — Rx: {case.get('simillimum', '')} {case.get('potency_schedule', '')}".strip()
                results.append({
                    "source_type": "Patient Case",
                    "primary_name": case.get("patient_name", ""),
                    "secondary_name": case.get("consultation_date", ""),
                    "matched_field": case.get("status", "Case Dossier"),
                    "snippet": snippet,
                })
        data["total_found"] = max(int(data.get("total_found") or 0), len(results))
        data["results"] = results[:limit]
        return jsonify({"exit_code": 0, "data": data})

    @app.post("/api/repertorize")
    def api_repertorize():
        payload = request.get_json(silent=True) or {}
        raw_terms = payload.get("terms") or []
        if isinstance(raw_terms, str):
            terms = [t.strip() for t in raw_terms.split(",") if t.strip()]
        else:
            terms = [str(t).strip() for t in raw_terms if is_safe_arg(str(t))]
        if not terms:
            return jsonify({"error": "Enter at least one symptom or modality term."}), 400
        must = [str(m).strip() for m in (payload.get("must") or []) if is_safe_arg(str(m))]
        exclude = [str(e).strip() for e in (payload.get("exclude") or []) if is_safe_arg(str(e))]
        try:
            limit = max(1, min(int(payload.get("limit") or 15), 50))
        except (TypeError, ValueError):
            limit = 15
        args = ["repertorize", ",".join(terms), "--limit", str(limit)]
        if must:
            args.extend(["--must", ",".join(must)])
        if exclude:
            args.extend(["--exclude", ",".join(exclude)])
        code, data = svc.run_json(args)
        return jsonify({"exit_code": code, "data": data}), (200 if code == 0 else 400)

    @app.get("/api/organon")
    def api_organon():
        code, data = svc.run_json(["organon"])
        items = data if isinstance(data, list) else []
        return jsonify({"exit_code": code, "sections": items})

    @app.get("/api/organon/<section_id>")
    def api_organon_detail(section_id: str):
        if not is_safe_arg(section_id):
            return jsonify({"error": "Invalid section"}), 400
        code, data = svc.run_json(["organon", section_id])
        return jsonify({"exit_code": code, "section": data}), (200 if code == 0 else 404)

    @app.get("/api/articles")
    def api_articles():
        code, data = svc.run_json(["articles"])
        items = data if isinstance(data, list) else []
        return jsonify({"exit_code": code, "articles": items})

    @app.get("/api/articles/<article_id>")
    def api_article_detail(article_id: str):
        if not is_safe_arg(article_id):
            return jsonify({"error": "Invalid article ID"}), 400
        code, data = svc.run_json(["articles", article_id])
        return jsonify({"exit_code": code, "article": data}), (200 if code == 0 else 404)

    @app.get("/api/reference")
    def api_reference():
        docs: dict[str, Any] = {}
        for kind in ("principles", "bibliography", "disclaimer"):
            _, data = svc.run_json([kind])
            docs[kind] = data
        return jsonify({"documents": docs})

    @app.get("/api/cases")
    def api_list_cases():
        q = str(request.args.get("q") or "").strip()
        status = str(request.args.get("status") or "").strip()
        return jsonify({"cases": store.list_cases(query=q, status_filter=status)})

    @app.post("/api/cases")
    def api_save_case():
        payload = request.get_json(silent=True) or {}
        try:
            saved = store.save_case(payload)
            return jsonify({"case": saved}), 201
        except ValueError as exc:
            return jsonify({"error": str(exc)}), 400

    @app.get("/api/cases/<case_id>")
    def api_get_case(case_id: str):
        case = store.get_case(case_id)
        if not case:
            return jsonify({"error": "Case not found"}), 404
        return jsonify({"case": case})

    @app.delete("/api/cases/<case_id>")
    def api_delete_case(case_id: str):
        deleted = store.delete_case(case_id)
        return jsonify({"deleted": deleted, "id": case_id}), (200 if deleted else 404)

    @app.get("/api/cases/backup.json")
    def api_backup_cases():
        cases = store.list_cases()
        body = json.dumps(cases, indent=2, ensure_ascii=False)
        return Response(
            body,
            mimetype="application/json; charset=utf-8",
            headers={"Content-Disposition": "attachment; filename=Homeopathy_Cases_Backup.json"},
        )

    @app.post("/api/cases/restore")
    def api_restore_cases():
        payload = request.get_json(silent=True) or {}
        cases = payload.get("cases")
        if not isinstance(cases, list):
            return jsonify({"error": "Expected JSON array under 'cases'."}), 400
        count = store.import_cases_json(cases)
        return jsonify({"restored": count})

    @app.get("/api/cases/export.csv")
    def api_export_cases_csv():
        csv_body = store.export_cases_csv()
        return Response(
            csv_body,
            mimetype="text/csv; charset=utf-8",
            headers={"Content-Disposition": "attachment; filename=Homeopathy_Patient_Cases.csv"},
        )

    @app.get("/api/notes")
    def api_list_notes():
        q = str(request.args.get("q") or "").strip()
        return jsonify({"notes": store.list_notes(query=q)})

    @app.post("/api/notes")
    def api_add_note():
        payload = request.get_json(silent=True) or {}
        try:
            note = store.add_note(
                title=str(payload.get("title") or ""),
                category=str(payload.get("category") or ""),
                content=str(payload.get("content") or ""),
            )
            return jsonify({"note": note}), 201
        except ValueError as exc:
            return jsonify({"error": str(exc)}), 400

    @app.delete("/api/notes/<note_id>")
    def api_delete_note(note_id: str):
        deleted = store.delete_note(note_id)
        return jsonify({"deleted": deleted, "id": note_id}), (200 if deleted else 404)

    @app.put("/api/notes/<note_id>")
    def api_update_note(note_id: str):
        payload = request.get_json(silent=True) or {}
        try:
            updated = store.update_note(
                note_id=note_id,
                title=str(payload.get("title") or ""),
                category=str(payload.get("category") or ""),
                content=str(payload.get("content") or ""),
            )
        except ValueError as exc:
            return jsonify({"error": str(exc)}), 400
        if not updated:
            return jsonify({"error": "Note not found"}), 404
        return jsonify({"note": updated})

    @app.post("/api/notes/dedupe")
    def api_dedupe_notes():
        removed = store.dedupe_notes()
        return jsonify({"removed": removed})

    return app
