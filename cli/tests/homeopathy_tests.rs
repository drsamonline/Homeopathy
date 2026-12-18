use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use homeopathy::cli::{parse_args, Action, CasesCmd, NotesCmd};
use homeopathy::core::{find_affliction, find_article, find_organon, find_remedy, make_snippet, repertorize, search_all, SearchScope};
use homeopathy::data::KnowledgeBase;
use homeopathy::json::parse_json;
use homeopathy::lz::decompress;
use homeopathy::model::PatientCase;
use homeopathy::server::{handle_client, percent_decode, route_request, SharedStudio};
use homeopathy::storage::{add_case, add_note, backup_cases, dedupe_notes, delete_case, delete_note, load_cases, load_notes, restore_cases};
use homeopathy::system_ops::{civil_from_days, HardwareInfo, StudioEnv};
use homeopathy::workflow::execute_action;

static SEQ: AtomicU64 = AtomicU64::new(1);

struct TempEnv {
    dir: PathBuf,
    today: String,
    counter: AtomicU64,
}

impl TempEnv {
    fn new(today: &str) -> Self {
        let id = SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("homeopathy_test_{}_{}", std::process::id(), id));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self {
            dir,
            today: today.to_string(),
            counter: AtomicU64::new(1795541000000),
        }
    }
}

impl Drop for TempEnv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

impl StudioEnv for TempEnv {
    fn today_iso(&self) -> String {
        self.today.clone()
    }
    fn unix_millis(&self) -> u128 {
        self.counter.fetch_add(1, Ordering::Relaxed) as u128
    }
    fn data_dir(&self) -> PathBuf {
        self.dir.clone()
    }
    fn hardware_info(&self) -> HardwareInfo {
        HardwareInfo {
            cpu_brand: "Test CPU".into(),
            os_version: "Windows 11 Test".into(),
            total_ram_mb: 16384,
            free_ram_mb: 8192,
        }
    }
    fn check_command(&self, _program: &str, _args: &[&str]) -> bool {
        true
    }
}

#[test]
fn embedded_datasets_load_without_placeholders() {
    let kb = KnowledgeBase::load().expect("datasets must parse");
    assert_eq!(kb.remedies.len(), 104);
    assert_eq!(kb.afflictions.len(), 145);
    assert_eq!(kb.organon.len(), 22);
    assert_eq!(kb.articles.len(), 12);

    for r in &kb.remedies {
        for (field, val) in r.fields() {
            assert!(!val.contains("***"), "Remedy {} field {} still has asterisks", r.homeo_name, field);
            assert!(!val.contains('\r'), "Remedy {} field {} still has CR", r.homeo_name, field);
        }
    }
    for a in &kb.afflictions {
        for rem in &a.remedies {
            assert!(!rem.symptom.contains("***"), "Affliction {} slot {} has asterisks", a.affliction, rem.slot);
            assert!(!rem.symptom.to_ascii_lowercase().contains("this space for rent"));
        }
    }
}

#[test]
fn unicode_snippet_never_panics_on_multibyte_chars() {
    let text = "§ 153: \"In searching after a specific homeopathic remedy — the more striking, singular, uncommon and peculiar (§) signs and symptoms (§ 153) must correspond accurately across the totality of suffering and modalities.\"";
    let snip = make_snippet(text, "peculiar");
    assert!(snip.contains("peculiar"));
    let parsed = parse_json(r#"{"sym":"\u00a7 153 \u2014 Similia"}"#).unwrap();
    assert_eq!(parsed.get_str("sym"), "§ 153 — Similia");
}

#[test]
fn cli_parser_supports_legacy_and_extended_commands() {
    assert_eq!(
        parse_args(&["remedy".into(), "Aconitum".into(), "--json".into()]).unwrap(),
        Action::Remedy { name: Some("Aconitum".into()), full: false, json: true }
    );
    assert_eq!(
        parse_args(&["search".into(), "stinging".into(), "-l".into(), "5".into(), "--scope".into(), "organon".into()]).unwrap(),
        Action::Search { query: "stinging".into(), scope: SearchScope::Organon, limit: 5, json: false }
    );
    assert_eq!(
        parse_args(&["repertorize".into(), "stinging,edema".into(), "--exclude".into(), "sulphur".into(), "--json".into()]).unwrap(),
        Action::Repertorize {
            terms: vec!["stinging,edema".into()],
            must: vec![],
            exclude: vec!["sulphur".into()],
            limit: 15,
            json: true,
        }
    );
    assert_eq!(
        parse_args(&["notes".into(), "add".into(), "-t".into(), "T".into(), "-c".into(), "C".into(), "Body".into()]).unwrap(),
        Action::Notes {
            cmd: NotesCmd::Add { title: "T".into(), category: "C".into(), content: "Body".into() },
            json: false,
        }
    );
    assert_eq!(
        parse_args(&["cases".into(), "backup".into(), "out.json".into()]).unwrap(),
        Action::Cases { cmd: CasesCmd::Backup { dest: "out.json".into() }, json: false }
    );
}

#[test]
fn lookup_and_repertorize_rank_relevant_remedies() {
    let kb = KnowledgeBase::load().unwrap();
    let acon = find_remedy(&kb, "aconitum").expect("Aconitum found");
    assert_eq!(acon.homeo_name, "Aconitum napellus");
    assert_eq!(find_remedy(&kb, "Hepar Sulphuris Calc.").unwrap().homeo_name, "Hepar sulphuris calcareum");
    assert_eq!(find_remedy(&kb, "Cactus Grandiflorus").unwrap().homeo_name, "Cactus Grand.");
    assert!(find_affliction(&kb, "Acidosis").is_some());
    assert!(find_organon(&kb, "13").is_some());
    assert!(find_article(&kb, "ART-001").is_some());

    let ranked = repertorize(&kb, &["stinging".into(), "edema".into()], &[], &[], 10);
    assert!(!ranked.is_empty());
    assert!(ranked.iter().take(3).any(|c| c.homeo_name.to_ascii_lowercase().contains("apis")));

    let (total, hits) = search_all(&kb, &[], "Hering", SearchScope::Article, 10);
    assert!(total >= 1 && !hits.is_empty());
}

#[test]
fn notes_and_cases_use_real_date_and_dedupe_cleanly() {
    let env = TempEnv::new("2026-12-14");
    let n1 = add_note(&env, "Acute Fever", "Acute", "Sudden fear and restlessness").unwrap();
    let n2 = add_note(&env, "Acute Fever", "Acute", "Sudden fear and restlessness").unwrap();
    assert_ne!(n1.id, n2.id);
    assert_eq!(n1.date, "2026-12-14");

    let (removed, remaining) = dedupe_notes(&env).unwrap();
    assert_eq!(removed, 1);
    assert_eq!(remaining, 3);
    assert!(delete_note(&env, &n2.id).unwrap());
    assert_eq!(load_notes(&env).unwrap().len(), 2);

    let c1 = PatientCase {
        id: String::new(),
        patient_name: "Test Patient".into(),
        age: "34".into(),
        gender: "Female".into(),
        contact: String::new(),
        occupation: "Teacher".into(),
        consultation_date: String::new(),
        chief_complaint: "Migraine".into(),
        location_sensation: "Right temple throbbing".into(),
        aggravations: "Light, noise".into(),
        ameliorations: "Dark room".into(),
        concomitants: String::new(),
        exciting_cause: "Sun exposure".into(),
        thermal_state: "Hot".into(),
        thirst_appetite: "Moderate".into(),
        cravings_aversions: String::new(),
        sleep_dreams: String::new(),
        perspiration_discharges: String::new(),
        bowel_bladder: String::new(),
        temperament: String::new(),
        fears_anxieties: String::new(),
        consolation_reaction: String::new(),
        emotional_stress: String::new(),
        memory_concentration: String::new(),
        mood_fluctuations: String::new(),
        miasm_history: "Psoric".into(),
        simillimum: "Belladonna".into(),
        potency_schedule: "30C".into(),
        follow_up_notes: String::new(),
        status: String::new(),
        dietary_guidance: String::new(),
    };
    let saved = add_case(&env, c1).unwrap();
    assert_eq!(saved.consultation_date, "2026-12-14");

    let backup_file = env.dir.join("backup.json");
    let (exported, _) = backup_cases(&env, &backup_file).unwrap();
    assert_eq!(exported, 1);
    assert!(delete_case(&env, &saved.id).unwrap());
    assert!(load_cases(&env).unwrap().is_empty());
    assert_eq!(restore_cases(&env, &backup_file).unwrap(), 1);
    assert_eq!(load_cases(&env).unwrap().len(), 1);
}

#[test]
fn doctor_and_status_actions_succeed() {
    let env = TempEnv::new("2026-12-14");
    assert_eq!(execute_action(Action::Doctor { json: true }, &env).unwrap(), 0);
    assert_eq!(execute_action(Action::Status { json: true }, &env).unwrap(), 0);
    assert_eq!(civil_from_days(0), "1970-01-01");
}

#[test]
fn lz_codec_rejects_corrupt_streams_and_matches_source_json() {
    assert!(decompress(&[0x01, 0x01, 0x00, 0x04]).is_err());
    assert!(decompress(&[0x99]).is_err());

    let kb = KnowledgeBase::load().unwrap();
    let raw_rems = std::fs::read_to_string("../data/remedies.json").unwrap();
    let parsed_rems = parse_json(&raw_rems).unwrap();
    assert_eq!(kb.remedies.len(), parsed_rems.as_array().unwrap().len());
    assert_eq!(kb.remedies[0].homeo_name, parsed_rems.as_array().unwrap()[0].get_str("HomeoName"));
}

#[test]
fn embedded_http_server_routes_full_app_without_external_files() {
    let env = TempEnv::new("2026-12-14");
    let studio = SharedStudio::load().unwrap();

    let (st_html, ct_html, _, body_html) = route_request("GET", "/", &[], &studio, &env);
    assert_eq!(st_html, "200 OK");
    assert!(ct_html.starts_with("text/html"));
    assert!(String::from_utf8_lossy(&body_html).contains("Homeopathy Clinical Knowledge Studio"));

    let (st_css, _, _, body_css) = route_request("GET", "/static/style.css", &[], &studio, &env);
    assert_eq!(st_css, "200 OK");
    assert!(!body_css.is_empty());

    let (st_js, _, _, body_js) = route_request("GET", "/static/app.js", &[], &studio, &env);
    assert_eq!(st_js, "200 OK");
    assert!(!body_js.is_empty());

    let (st_rem, _, _, body_rem) = route_request("GET", "/api/remedy/Acetic%20acid", &[], &studio, &env);
    assert_eq!(st_rem, "200 OK");
    assert!(String::from_utf8_lossy(&body_rem).contains("Acetic acid"));

    let (st_post, _, _, _) = route_request(
        "POST",
        "/api/cases",
        br#"{"patient_name":"=FormulaTest","simillimum":"Belladonna"}"#,
        &studio,
        &env,
    );
    assert_eq!(st_post, "201 Created");

    let (st_csv, _, _, body_csv) = route_request("GET", "/api/cases/export.csv", &[], &studio, &env);
    assert_eq!(st_csv, "200 OK");
    assert!(String::from_utf8_lossy(&body_csv).contains("'=FormulaTest"));
    assert_eq!(percent_decode("Aconitum%20napellus"), "Aconitum napellus");

    // Live loopback TCP HTTP/1.1 roundtrip check
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let st_arc = std::sync::Arc::new(studio);
    let st_srv = std::sync::Arc::clone(&st_arc);
    let srv_handle = std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let temp_srv_env = TempEnv::new("2026-12-14");
        handle_client(stream, &st_srv, &temp_srv_env);
    });
    let mut client = std::net::TcpStream::connect(addr).unwrap();
    use std::io::{Read, Write};
    client.write_all(b"GET /api/status HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
    let mut raw_resp = String::new();
    client.read_to_string(&mut raw_resp).unwrap();
    srv_handle.join().unwrap();
    assert!(raw_resp.starts_with("HTTP/1.1 200 OK"));
    assert!(raw_resp.contains("\"remedies_count\": 104"));
}
