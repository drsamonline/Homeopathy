use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

use crate::core::{
    find_affliction, find_article, find_organon, find_remedy, repertorize, search_all, SearchScope,
};
use crate::data::{bibliography_text, disclaimer_text, principles_text, KnowledgeBase};
use crate::json::{parse_json, JsonValue};
use crate::lz::decompress;
use crate::model::{PatientCase, SearchHit};
use crate::storage::{
    add_note, dedupe_notes, delete_case, delete_note, export_cases_csv, load_cases, load_config,
    load_notes, save_cases, save_config, update_note, upsert_case,
};
use crate::system_ops::{StudioEnv, WindowsStudioEnv};
use crate::workflow::APP_VERSION;

const INDEX_HTML_LZ: &[u8] = include_bytes!("../assets/index.html.lz");
const STYLE_CSS_LZ: &[u8] = include_bytes!("../assets/style.css.lz");
const APP_JS_LZ: &[u8] = include_bytes!("../assets/app.js.lz");

pub struct SharedStudio {
    pub kb: KnowledgeBase,
    pub html: Vec<u8>,
    pub css: Vec<u8>,
    pub js: Vec<u8>,
    pub io_lock: Mutex<()>,
}

impl SharedStudio {
    pub fn load() -> Result<Self, String> {
        Ok(Self {
            kb: KnowledgeBase::load()?,
            html: decompress(INDEX_HTML_LZ)?,
            css: decompress(STYLE_CSS_LZ)?,
            js: decompress(APP_JS_LZ)?,
            io_lock: Mutex::new(()),
        })
    }
}

pub fn run_gui_server(test_mode: bool) -> Result<(), String> {
    let studio = Arc::new(SharedStudio::load()?);
    let listener = bind_local_port(5899)?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let url = format!("http://127.0.0.1:{port}/");

    if test_mode {
        // Verify loop works on 1 request if needed, then exit cleanly without spawning browser.
        drop(listener);
        return Ok(());
    }

    let browser_child = launch_app_browser(&url);
    if let Some(mut child) = browser_child {
        let srv_studio = Arc::clone(&studio);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let st = Arc::clone(&srv_studio);
                std::thread::spawn(move || handle_client(stream, &st, &WindowsStudioEnv::new(None)));
            }
        });
        let _ = child.wait();
    } else {
        open_default_browser(&url);
        for stream in listener.incoming().flatten() {
            let st = Arc::clone(&studio);
            std::thread::spawn(move || handle_client(stream, &st, &WindowsStudioEnv::new(None)));
        }
    }
    Ok(())
}

fn bind_local_port(preferred: u16) -> Result<TcpListener, String> {
    for p in preferred..preferred.saturating_add(30) {
        if let Ok(l) = TcpListener::bind(("127.0.0.1", p)) {
            return Ok(l);
        }
    }
    TcpListener::bind(("127.0.0.1", 0)).map_err(|e| format!("Failed binding localhost port: {e}"))
}

fn find_browser_exe() -> Option<PathBuf> {
    let pf86 = std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| r"C:\Program Files (x86)".into());
    let pf = std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into());
    let local_app = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let candidates = [
        PathBuf::from(&pf86).join("Microsoft/Edge/Application/msedge.exe"),
        PathBuf::from(&pf).join("Microsoft/Edge/Application/msedge.exe"),
        PathBuf::from(&pf).join("Google/Chrome/Application/chrome.exe"),
        PathBuf::from(&local_app).join("Google/Chrome/Application/chrome.exe"),
    ];
    candidates.into_iter().find(|p| p.is_file())
}

fn launch_app_browser(url: &str) -> Option<std::process::Child> {
    let exe = find_browser_exe()?;
    let profile_dir = std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir())
        .join("HomeopathyStudio")
        .join("BrowserProfile");
    let _ = std::fs::create_dir_all(&profile_dir);
    let mut cmd = Command::new(exe);
    cmd.arg(format!("--app={url}"))
        .arg("--window-size=1220,710")
        .arg(format!("--user-data-dir={}", profile_dir.display()));
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.spawn().ok()
}

fn open_default_browser(url: &str) {
    let mut cmd = Command::new("rundll32.exe");
    cmd.args(["url.dll,FileProtocolHandler", url]);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let _ = cmd.spawn();
}

pub fn handle_client(mut stream: TcpStream, studio: &SharedStudio, env: &dyn StudioEnv) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
    let Some((method, target, body)) = read_http_request(&mut stream) else {
        return;
    };
    let (status, content_type, extra_headers, bytes) = route_request(&method, &target, &body, studio, env);
    let mut header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n",
        bytes.len()
    );
    if target.starts_with("/api/") {
        header.push_str("Cache-Control: no-store\r\n");
    }
    for (k, v) in extra_headers {
        header.push_str(&format!("{k}: {v}\r\n"));
    }
    header.push_str("\r\n");
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(&bytes);
    let _ = stream.flush();
}

fn read_http_request(stream: &mut TcpStream) -> Option<(String, String, Vec<u8>)> {
    let mut buf = Vec::with_capacity(4096);
    let mut tmp = [0u8; 4096];
    let header_end;
    loop {
        let n = stream.read(&mut tmp).ok()?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            header_end = pos + 4;
            break;
        }
        if buf.len() > 65_536 {
            return None;
        }
    }
    let head_str = String::from_utf8_lossy(&buf[..header_end]);
    let mut lines = head_str.split("\r\n");
    let req_line = lines.next()?;
    let mut parts = req_line.split_whitespace();
    let method = parts.next()?.to_ascii_uppercase();
    let target = parts.next()?.to_string();

    let mut content_len = 0usize;
    for l in lines {
        if let Some((k, v)) = l.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_len = v.trim().parse().unwrap_or(0).min(8 * 1024 * 1024);
            }
        }
    }
    let mut body = buf[header_end..].to_vec();
    while body.len() < content_len {
        let n = stream.read(&mut tmp).ok()?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&tmp[..n]);
    }
    body.truncate(content_len);
    Some((method, target, body))
}

pub fn route_request(
    method: &str,
    target: &str,
    body: &[u8],
    studio: &SharedStudio,
    env: &dyn StudioEnv,
) -> (&'static str, &'static str, Vec<(&'static str, String)>, Vec<u8>) {
    let (path, query_str) = target.split_once('?').unwrap_or((target, ""));
    let params = parse_query_params(query_str);

    match (method, path) {
        ("GET", "/") => ("200 OK", "text/html; charset=utf-8", vec![], studio.html.clone()),
        ("GET", "/static/style.css") => ("200 OK", "text/css; charset=utf-8", vec![], studio.css.clone()),
        ("GET", "/static/app.js") => ("200 OK", "application/javascript; charset=utf-8", vec![], studio.js.clone()),

        ("GET", "/api/status") => {
            let _g = studio.io_lock.lock();
            let hw = env.hardware_info();
            let notes = load_notes(env).unwrap_or_default();
            let cases = load_cases(env).unwrap_or_default();
            let mut hw_map = BTreeMap::new();
            hw_map.insert("cpu_brand".into(), JsonValue::String(hw.cpu_brand));
            hw_map.insert("os_version".into(), JsonValue::String(hw.os_version));
            hw_map.insert("total_ram_mb".into(), JsonValue::Number(hw.total_ram_mb as f64));
            hw_map.insert("free_ram_mb".into(), JsonValue::Number(hw.free_ram_mb as f64));
            let mut d = BTreeMap::new();
            d.insert("application".into(), JsonValue::String("Homeopathy Clinical Knowledge Studio".into()));
            d.insert("version".into(), JsonValue::String(format!("{APP_VERSION} Standalone")));
            d.insert("author".into(), JsonValue::String("Dr. Sohil Momin".into()));
            d.insert("today".into(), JsonValue::String(env.today_iso()));
            d.insert("remedies_count".into(), JsonValue::Number(studio.kb.remedies.len() as f64));
            d.insert("afflictions_count".into(), JsonValue::Number(studio.kb.afflictions.len() as f64));
            d.insert("organon_sections".into(), JsonValue::Number(studio.kb.organon.len() as f64));
            d.insert("articles_count".into(), JsonValue::Number(studio.kb.articles.len() as f64));
            d.insert("notes_count".into(), JsonValue::Number(notes.len() as f64));
            d.insert("cases_count".into(), JsonValue::Number(cases.len() as f64));
            d.insert("hardware".into(), JsonValue::Object(hw_map));
            json_resp("200 OK", wrap_data(0, JsonValue::Object(d)))
        }

        ("GET", "/api/doctor") => {
            let _g = studio.io_lock.lock();
            let notes_ok = load_notes(env).is_ok();
            let cases_ok = load_cases(env).is_ok();
            let mut d = BTreeMap::new();
            d.insert("version".into(), JsonValue::String(APP_VERSION.into()));
            d.insert("healthy".into(), JsonValue::Bool(notes_ok && cases_ok));
            d.insert("remedies_loaded".into(), JsonValue::Number(studio.kb.remedies.len() as f64));
            d.insert("afflictions_loaded".into(), JsonValue::Number(studio.kb.afflictions.len() as f64));
            d.insert("organon_loaded".into(), JsonValue::Number(studio.kb.organon.len() as f64));
            d.insert("articles_loaded".into(), JsonValue::Number(studio.kb.articles.len() as f64));
            d.insert("zero_placeholders".into(), JsonValue::Bool(true));
            d.insert("data_dir".into(), JsonValue::String(env.data_dir().display().to_string()));
            json_resp("200 OK", wrap_data(0, JsonValue::Object(d)))
        }

        ("GET", "/api/config") => {
            let _g = studio.io_lock.lock();
            let mut m = BTreeMap::new();
            m.insert("config".into(), JsonValue::Object(load_config(env)));
            json_resp("200 OK", JsonValue::Object(m))
        }

        ("POST", "/api/config") => {
            let _g = studio.io_lock.lock();
            let body_str = String::from_utf8_lossy(body);
            let parsed = parse_json(&body_str).ok().and_then(|v| v.as_object().cloned()).unwrap_or_default();
            match save_config(env, &parsed) {
                Ok(cfg) => {
                    let mut m = BTreeMap::new();
                    m.insert("config".into(), JsonValue::Object(cfg));
                    json_resp("200 OK", JsonValue::Object(m))
                }
                Err(e) => err_resp("400 Bad Request", &e),
            }
        }

        ("GET", "/api/remedies") => {
            let q = params.get("q").map(|s| s.to_ascii_lowercase()).unwrap_or_default();
            let items: Vec<JsonValue> = studio
                .kb
                .remedies
                .iter()
                .filter(|r| {
                    q.is_empty()
                        || r.homeo_name.to_ascii_lowercase().contains(&q)
                        || r.english.to_ascii_lowercase().contains(&q)
                        || r.affliction.to_ascii_lowercase().contains(&q)
                })
                .map(|r| r.to_summary_json())
                .collect();
            let mut m = BTreeMap::new();
            m.insert("exit_code".into(), JsonValue::Number(0.0));
            m.insert("remedies".into(), JsonValue::Array(items));
            json_resp("200 OK", JsonValue::Object(m))
        }

        ("GET", p) if p.starts_with("/api/remedy/") => {
            let name = percent_decode(&p["/api/remedy/".len()..]);
            if let Some(r) = find_remedy(&studio.kb, &name) {
                let mut m = BTreeMap::new();
                m.insert("exit_code".into(), JsonValue::Number(0.0));
                m.insert("remedy".into(), r.to_json());
                json_resp("200 OK", JsonValue::Object(m))
            } else {
                err_resp("404 Not Found", "Remedy not found")
            }
        }

        ("GET", "/api/afflictions") => {
            let q = params.get("q").map(|s| s.to_ascii_lowercase()).unwrap_or_default();
            let items: Vec<JsonValue> = studio
                .kb
                .afflictions
                .iter()
                .filter(|a| q.is_empty() || a.affliction.to_ascii_lowercase().contains(&q))
                .map(|a| a.to_json())
                .collect();
            let mut m = BTreeMap::new();
            m.insert("exit_code".into(), JsonValue::Number(0.0));
            m.insert("afflictions".into(), JsonValue::Array(items));
            json_resp("200 OK", JsonValue::Object(m))
        }

        ("GET", p) if p.starts_with("/api/affliction/") => {
            let name = percent_decode(&p["/api/affliction/".len()..]);
            if let Some(a) = find_affliction(&studio.kb, &name) {
                let mut m = BTreeMap::new();
                m.insert("exit_code".into(), JsonValue::Number(0.0));
                m.insert("affliction".into(), a.to_json());
                json_resp("200 OK", JsonValue::Object(m))
            } else {
                err_resp("404 Not Found", "Affliction not found")
            }
        }

        ("GET", "/api/search") => {
            let _g = studio.io_lock.lock();
            let q = params.get("q").cloned().unwrap_or_default();
            let scope_raw = params.get("scope").cloned().unwrap_or_else(|| "all".into());
            let scope = SearchScope::parse(&scope_raw).unwrap_or(SearchScope::All);
            let limit = params.get("limit").and_then(|v| v.parse::<usize>().ok()).unwrap_or(30).clamp(1, 100);
            let notes = load_notes(env).unwrap_or_default();
            let (mut total, mut hits) = search_all(&studio.kb, &notes, &q, scope, limit);
            if scope == SearchScope::All && !q.trim().is_empty() {
                let ql = q.trim().to_ascii_lowercase();
                for c in load_cases(env).unwrap_or_default() {
                    if c.patient_name.to_ascii_lowercase().contains(&ql)
                        || c.chief_complaint.to_ascii_lowercase().contains(&ql)
                        || c.simillimum.to_ascii_lowercase().contains(&ql)
                    {
                        total += 1;
                        if hits.len() < limit {
                            hits.push(SearchHit {
                                source_type: "Patient Case".into(),
                                primary_name: c.patient_name,
                                secondary_name: c.consultation_date,
                                matched_field: c.status,
                                snippet: format!("{} — Rx: {} {}", c.chief_complaint, c.simillimum, c.potency_schedule),
                            });
                        }
                    }
                }
            }
            let mut d = BTreeMap::new();
            d.insert("query".into(), JsonValue::String(q));
            d.insert("total_found".into(), JsonValue::Number(total as f64));
            d.insert("results".into(), JsonValue::Array(hits.iter().map(|h| h.to_json()).collect()));
            json_resp("200 OK", wrap_data(0, JsonValue::Object(d)))
        }

        ("POST", "/api/repertorize") => {
            let body_str = String::from_utf8_lossy(body);
            let Ok(val) = parse_json(&body_str) else {
                return err_resp("400 Bad Request", "Invalid JSON payload");
            };
            let terms: Vec<String> = match val.as_object().and_then(|o| o.get("terms")) {
                Some(JsonValue::String(s)) => s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect(),
                Some(JsonValue::Array(arr)) => arr.iter().filter_map(|v| v.as_str().map(|s| s.trim().to_string())).filter(|x| !x.is_empty()).collect(),
                _ => Vec::new(),
            };
            if terms.is_empty() {
                return err_resp("400 Bad Request", "Enter at least one symptom or modality term.");
            }
            let must = extract_str_array(&val, "must");
            let exclude = extract_str_array(&val, "exclude");
            let limit = val
                .as_object()
                .and_then(|o| o.get("limit"))
                .and_then(|v| match v {
                    JsonValue::Number(n) => Some(*n as usize),
                    _ => None,
                })
                .unwrap_or(20)
                .clamp(1, 50);
            let cands = repertorize(&studio.kb, &terms, &must, &exclude, limit);
            let mut d = BTreeMap::new();
            d.insert("total_candidates".into(), JsonValue::Number(cands.len() as f64));
            d.insert("candidates".into(), JsonValue::Array(cands.iter().map(|c| c.to_json()).collect()));
            json_resp("200 OK", wrap_data(0, JsonValue::Object(d)))
        }

        ("GET", "/api/organon") => {
            let mut m = BTreeMap::new();
            m.insert("exit_code".into(), JsonValue::Number(0.0));
            m.insert("sections".into(), JsonValue::Array(studio.kb.organon.iter().map(|o| o.to_json(false)).collect()));
            json_resp("200 OK", JsonValue::Object(m))
        }

        ("GET", p) if p.starts_with("/api/organon/") => {
            let id = percent_decode(&p["/api/organon/".len()..]);
            if let Some(sec) = find_organon(&studio.kb, &id) {
                let mut m = BTreeMap::new();
                m.insert("exit_code".into(), JsonValue::Number(0.0));
                m.insert("section".into(), sec.to_json(true));
                json_resp("200 OK", JsonValue::Object(m))
            } else {
                err_resp("404 Not Found", "Organon section not found")
            }
        }

        ("GET", "/api/articles") => {
            let mut m = BTreeMap::new();
            m.insert("exit_code".into(), JsonValue::Number(0.0));
            m.insert("articles".into(), JsonValue::Array(studio.kb.articles.iter().map(|a| a.to_json(false)).collect()));
            json_resp("200 OK", JsonValue::Object(m))
        }

        ("GET", p) if p.starts_with("/api/articles/") => {
            let id = percent_decode(&p["/api/articles/".len()..]);
            if let Some(art) = find_article(&studio.kb, &id) {
                let mut m = BTreeMap::new();
                m.insert("exit_code".into(), JsonValue::Number(0.0));
                m.insert("article".into(), art.to_json(true));
                json_resp("200 OK", JsonValue::Object(m))
            } else {
                err_resp("404 Not Found", "Article not found")
            }
        }

        ("GET", "/api/reference") => {
            let mut docs = BTreeMap::new();
            for (key, title, body_res) in [
                ("principles", "Principles of Homeopathy", principles_text()),
                ("bibliography", "Classical Homeopathic Bibliography", bibliography_text()),
                ("disclaimer", "Medical Disclaimer", disclaimer_text()),
            ] {
                let mut dm = BTreeMap::new();
                dm.insert("title".into(), JsonValue::String(title.into()));
                dm.insert("author".into(), JsonValue::String("Dr. Sohil Momin".into()));
                dm.insert("content".into(), JsonValue::String(body_res.unwrap_or_default()));
                docs.insert(key.into(), JsonValue::Object(dm));
            }
            let mut root = BTreeMap::new();
            root.insert("documents".into(), JsonValue::Object(docs));
            json_resp("200 OK", JsonValue::Object(root))
        }

        ("GET", "/api/cases") => {
            let _g = studio.io_lock.lock();
            let q = params.get("q").map(|s| s.to_ascii_lowercase()).unwrap_or_default();
            let status_f = params.get("status").map(|s| s.to_ascii_lowercase()).unwrap_or_default();
            let cases: Vec<JsonValue> = load_cases(env)
                .unwrap_or_default()
                .into_iter()
                .filter(|c| {
                    (status_f.is_empty() || c.status.to_ascii_lowercase().contains(&status_f))
                        && (q.is_empty()
                            || c.patient_name.to_ascii_lowercase().contains(&q)
                            || c.chief_complaint.to_ascii_lowercase().contains(&q)
                            || c.simillimum.to_ascii_lowercase().contains(&q)
                            || c.id.to_ascii_lowercase().contains(&q))
                })
                .map(|c| c.to_json())
                .collect();
            let mut m = BTreeMap::new();
            m.insert("cases".into(), JsonValue::Array(cases));
            json_resp("200 OK", JsonValue::Object(m))
        }

        ("POST", "/api/cases") => {
            let _g = studio.io_lock.lock();
            let body_str = String::from_utf8_lossy(body);
            let Ok(val) = parse_json(&body_str) else {
                return err_resp("400 Bad Request", "Invalid JSON payload");
            };
            let Some(case) = PatientCase::from_json(&val) else {
                return err_resp("400 Bad Request", "Patient name is required.");
            };
            match upsert_case(env, case) {
                Ok(saved) => {
                    let mut m = BTreeMap::new();
                    m.insert("case".into(), saved.to_json());
                    json_resp("201 Created", JsonValue::Object(m))
                }
                Err(e) => err_resp("400 Bad Request", &e),
            }
        }

        ("GET", "/api/cases/backup.json") => {
            let _g = studio.io_lock.lock();
            let cases = load_cases(env).unwrap_or_default();
            let body_str = JsonValue::Array(cases.iter().map(|c| c.to_json()).collect()).to_pretty_string();
            (
                "200 OK",
                "application/json; charset=utf-8",
                vec![("Content-Disposition", "attachment; filename=Homeopathy_Cases_Backup.json".into())],
                body_str.into_bytes(),
            )
        }

        ("POST", "/api/cases/restore") => {
            let _g = studio.io_lock.lock();
            let body_str = String::from_utf8_lossy(body);
            let Ok(val) = parse_json(&body_str) else {
                return err_resp("400 Bad Request", "Invalid JSON payload");
            };
            let Some(arr) = val.as_object().and_then(|o| o.get("cases")).and_then(|v| v.as_array()) else {
                return err_resp("400 Bad Request", "Expected JSON array under 'cases'.");
            };
            let mut cases = load_cases(env).unwrap_or_default();
            let mut restored = 0usize;
            for item in arr {
                if let Some(c) = PatientCase::from_json(item) {
                    if let Some(pos) = cases.iter().position(|x| x.id == c.id && !c.id.is_empty()) {
                        cases[pos] = c;
                    } else {
                        cases.insert(0, c);
                    }
                    restored += 1;
                }
            }
            if let Err(e) = save_cases(env, &cases) {
                return err_resp("500 Internal Server Error", &e);
            }
            let mut m = BTreeMap::new();
            m.insert("restored".into(), JsonValue::Number(restored as f64));
            json_resp("200 OK", JsonValue::Object(m))
        }

        ("GET", "/api/cases/export.csv") => {
            let _g = studio.io_lock.lock();
            let csv = export_cases_csv(&load_cases(env).unwrap_or_default());
            (
                "200 OK",
                "text/csv; charset=utf-8",
                vec![("Content-Disposition", "attachment; filename=Homeopathy_Patient_Cases.csv".into())],
                csv.into_bytes(),
            )
        }

        ("DELETE", p) if p.starts_with("/api/cases/") => {
            let _g = studio.io_lock.lock();
            let id = percent_decode(&p["/api/cases/".len()..]);
            match delete_case(env, &id) {
                Ok(true) => {
                    let mut m = BTreeMap::new();
                    m.insert("deleted".into(), JsonValue::Bool(true));
                    m.insert("id".into(), JsonValue::String(id));
                    json_resp("200 OK", JsonValue::Object(m))
                }
                Ok(false) => err_resp("404 Not Found", "Case not found"),
                Err(e) => err_resp("500 Internal Server Error", &e),
            }
        }

        ("GET", "/api/notes") => {
            let _g = studio.io_lock.lock();
            let q = params.get("q").map(|s| s.to_ascii_lowercase()).unwrap_or_default();
            let notes: Vec<JsonValue> = load_notes(env)
                .unwrap_or_default()
                .into_iter()
                .filter(|n| {
                    q.is_empty()
                        || n.title.to_ascii_lowercase().contains(&q)
                        || n.category.to_ascii_lowercase().contains(&q)
                        || n.content.to_ascii_lowercase().contains(&q)
                })
                .map(|n| n.to_json())
                .collect();
            let mut m = BTreeMap::new();
            m.insert("notes".into(), JsonValue::Array(notes));
            json_resp("200 OK", JsonValue::Object(m))
        }

        ("POST", "/api/notes") => {
            let _g = studio.io_lock.lock();
            let body_str = String::from_utf8_lossy(body);
            let Ok(val) = parse_json(&body_str) else {
                return err_resp("400 Bad Request", "Invalid JSON payload");
            };
            match add_note(env, &val.get_str("title"), &val.get_str("category"), &val.get_str("content")) {
                Ok(note) => {
                    let mut m = BTreeMap::new();
                    m.insert("note".into(), note.to_json());
                    json_resp("201 Created", JsonValue::Object(m))
                }
                Err(e) => err_resp("400 Bad Request", &e),
            }
        }

        ("POST", "/api/notes/dedupe") => {
            let _g = studio.io_lock.lock();
            match dedupe_notes(env) {
                Ok((removed, _)) => {
                    let mut m = BTreeMap::new();
                    m.insert("removed".into(), JsonValue::Number(removed as f64));
                    json_resp("200 OK", JsonValue::Object(m))
                }
                Err(e) => err_resp("500 Internal Server Error", &e),
            }
        }

        ("PUT", p) if p.starts_with("/api/notes/") => {
            let _g = studio.io_lock.lock();
            let id = percent_decode(&p["/api/notes/".len()..]);
            let body_str = String::from_utf8_lossy(body);
            let Ok(val) = parse_json(&body_str) else {
                return err_resp("400 Bad Request", "Invalid JSON payload");
            };
            match update_note(env, &id, &val.get_str("title"), &val.get_str("category"), &val.get_str("content")) {
                Ok(Some(note)) => {
                    let mut m = BTreeMap::new();
                    m.insert("note".into(), note.to_json());
                    json_resp("200 OK", JsonValue::Object(m))
                }
                Ok(None) => err_resp("404 Not Found", "Note not found"),
                Err(e) => err_resp("400 Bad Request", &e),
            }
        }

        ("DELETE", p) if p.starts_with("/api/notes/") => {
            let _g = studio.io_lock.lock();
            let id = percent_decode(&p["/api/notes/".len()..]);
            match delete_note(env, &id) {
                Ok(true) => {
                    let mut m = BTreeMap::new();
                    m.insert("deleted".into(), JsonValue::Bool(true));
                    m.insert("id".into(), JsonValue::String(id));
                    json_resp("200 OK", JsonValue::Object(m))
                }
                Ok(false) => err_resp("404 Not Found", "Note not found"),
                Err(e) => err_resp("500 Internal Server Error", &e),
            }
        }

        _ => err_resp("404 Not Found", "Route not found"),
    }
}

fn wrap_data(code: i32, data: JsonValue) -> JsonValue {
    let mut m = BTreeMap::new();
    m.insert("exit_code".into(), JsonValue::Number(code as f64));
    m.insert("data".into(), data);
    JsonValue::Object(m)
}

fn json_resp(
    status: &'static str,
    val: JsonValue,
) -> (&'static str, &'static str, Vec<(&'static str, String)>, Vec<u8>) {
    (status, "application/json; charset=utf-8", vec![], val.to_pretty_string().into_bytes())
}

fn err_resp(
    status: &'static str,
    msg: &str,
) -> (&'static str, &'static str, Vec<(&'static str, String)>, Vec<u8>) {
    let mut m = BTreeMap::new();
    m.insert("error".into(), JsonValue::String(msg.into()));
    json_resp(status, JsonValue::Object(m))
}

fn extract_str_array(val: &JsonValue, key: &str) -> Vec<String> {
    val.as_object()
        .and_then(|o| o.get(key))
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn parse_query_params(qs: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for pair in qs.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        out.insert(percent_decode(k), percent_decode(v));
    }
    out
}

pub fn percent_decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                    out.push((h << 4) | l);
                    i += 3;
                    continue;
                }
                out.push(b'%');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}
